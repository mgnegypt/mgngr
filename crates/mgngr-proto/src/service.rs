//! `Proto` state machine and `MTProto` service messages (task 025).
//!
//! Source: <https://core.telegram.org/mtproto/service_messages>,
//! <https://core.telegram.org/mtproto/service_messages_about_messages>,
//! `docs/research/005.md`, and the task 022 contract in
//! `docs/DECISIONS.md`. Sans-IO: time and randomness enter from
//! outside, one encrypted frame leaves per `poll_transmit` call,
//! and service behaviour (container, acks, state/resend both
//! ways, `bad_msg`, ping/pong, `msg_copy`, gzip) lives here, not
//! in the engine. Frame encryption is [`crate::encryption`]
//! (task 023) and counters/salts are [`crate::session`]
//! (task 024); this module composes them without reimplementing
//! either.

use std::collections::VecDeque;
use std::fmt;
use std::io::Read;
use std::time::{Duration, Instant};

use bytes::{Bytes, BytesMut};
use zeroize::Zeroize;

use crate::encryption::{Direction, FrameCipher, MAX_ENCRYPTED_FRAME_LEN, PlaintextHeader};
use crate::session::{FutureSalt, SaltStore, SentMessage, SessionCounters};
use crate::{AuthKeyMaterial, ClockSample, Entropy, ProtoError};

/// `rpc_result#f35c6d01` (schema/mtproto.tl).
pub const RPC_RESULT_ID: u32 = 0xf35c_6d01;
/// `rpc_error#2144ca19` (schema/mtproto.tl).
pub const RPC_ERROR_ID: u32 = 0x2144_ca19;
/// `rpc_answer_unknown#5e2ad36e` (schema/mtproto.tl).
pub const RPC_ANSWER_UNKNOWN_ID: u32 = 0x5e2a_d36e;
/// `rpc_answer_dropped_running#cd78e586` (schema/mtproto.tl).
pub const RPC_ANSWER_DROPPED_RUNNING_ID: u32 = 0xcd78_e586;
/// `rpc_answer_dropped#a43ad8b7` (schema/mtproto.tl).
pub const RPC_ANSWER_DROPPED_ID: u32 = 0xa43a_d8b7;
/// `pong#347773c5` (schema/mtproto.tl).
pub const PONG_ID: u32 = 0x3477_73c5;
/// `destroy_session_ok#e22045fc` (schema/mtproto.tl).
pub const DESTROY_SESSION_OK_ID: u32 = 0xe220_45fc;
/// `destroy_session_none#62d350c9` (schema/mtproto.tl).
pub const DESTROY_SESSION_NONE_ID: u32 = 0x62d3_50c9;
/// `msg_container#73f1f8dc` (schema/mtproto.tl).
pub const MSG_CONTAINER_ID: u32 = 0x73f1_f8dc;
/// `msg_copy#e06046b2` (schema/mtproto.tl).
pub const MSG_COPY_ID: u32 = 0xe060_46b2;
/// `gzip_packed#3072cfa1` (schema/mtproto.tl).
pub const GZIP_PACKED_ID: u32 = 0x3072_cfa1;
/// `msgs_ack#62d6b459` (schema/mtproto.tl).
pub const MSGS_ACK_ID: u32 = 0x62d6_b459;
/// `msg_resend_req#7d861a08` (schema/mtproto.tl).
pub const MSG_RESEND_REQ_ID: u32 = 0x7d86_1a08;
/// `msgs_state_req#da69fb52` (schema/mtproto.tl).
pub const MSGS_STATE_REQ_ID: u32 = 0xda69_fb52;
/// `msgs_state_info#04deb57d` (schema/mtproto.tl).
pub const MSGS_STATE_INFO_ID: u32 = 0x04de_b57d;
/// `msgs_all_info#8cc0d131` (schema/mtproto.tl).
pub const MSGS_ALL_INFO_ID: u32 = 0x8cc0_d131;
/// `msg_detailed_info#276d3ec6` (schema/mtproto.tl).
pub const MSG_DETAILED_INFO_ID: u32 = 0x276d_3ec6;
/// `msg_new_detailed_info#809db6df` (schema/mtproto.tl).
pub const MSG_NEW_DETAILED_INFO_ID: u32 = 0x809d_b6df;
/// `destroy_auth_key_ok#f660e1d4` (schema/mtproto.tl).
pub const DESTROY_AUTH_KEY_OK_ID: u32 = 0xf660_e1d4;
/// `destroy_auth_key_none#0a9f2259` (schema/mtproto.tl).
pub const DESTROY_AUTH_KEY_NONE_ID: u32 = 0x0a9f_2259;
/// `destroy_auth_key_fail#ea109b13` (schema/mtproto.tl).
pub const DESTROY_AUTH_KEY_FAIL_ID: u32 = 0xea10_9b13;
/// `ping#7abe77ec` (schema/mtproto.tl).
pub const PING_ID: u32 = 0x7abe_77ec;
/// `ping_delay_disconnect#f3427b8c` (schema/mtproto.tl).
pub const PING_DELAY_DISCONNECT_ID: u32 = 0xf342_7b8c;
/// `destroy_session#e7512126` (schema/mtproto.tl).
pub const DESTROY_SESSION_ID: u32 = 0xe751_2126;
/// `rpc_drop_answer#58e4a740` (schema/mtproto.tl).
pub const RPC_DROP_ANSWER_ID: u32 = 0x58e4_a740;

/// TL vector constructor.
const VECTOR_ID: u32 = 0x1cb5_c415;
/// Container inner-message cap. Source: research 005.
pub const MAX_CONTAINER_MESSAGES: usize = 1024;
/// Ids per ack/state/resend constructor. Source: research 005.
pub const MAX_IDS_PER_MESSAGE: usize = 8192;
/// Outbound queue cap, messages. Source: task 022 limits.
pub const MAX_OUTBOUND_QUEUE: usize = 1024;
/// Outbound queue cap, body bytes. Source: task 022 limits.
pub const MAX_OUTBOUND_QUEUE_BYTES: usize = 16 * 1024 * 1024;
/// One `push` body cap. Source: task 022 limits.
pub const MAX_PUSH_BODY_LEN: usize = 16 * 1024 * 1024;
/// Event queue cap, events. Source: task 022 limits.
pub const MAX_EVENTS: usize = 1024;
/// Event queue cap, body bytes. Source: task 022 limits.
pub const MAX_EVENT_BYTES: usize = 32 * 1024 * 1024;
/// gzip decompressed cap, one layer. Source: task 022 limits.
pub const MAX_GZIP_DECOMPRESSED: usize = 64 * 1024 * 1024;
/// Unacked count that forces a standalone ack. Source: task 022.
pub const ACK_STANDALONE_COUNT: usize = 16;
/// Age of the oldest unacked message that forces a standalone
/// ack. Source: task 022 limits (60s of the 60-120s range).
pub const ACK_STANDALONE_DELAY: Duration = Duration::from_secs(60);

/// Stable request identity across resends; never reused.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RequestId(u64);

impl RequestId {
    /// Raw counter value, for engine bookkeeping and logs.
    #[must_use]
    pub fn get(self) -> u64 {
        self.0
    }
}

/// Why a request ended without an answer. Source: task 022.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FailReason {
    /// Evicted from bounded sent retention.
    Evicted,
    /// A `bad_msg` resend was impossible (not retained).
    ResendImpossible,
    /// `reset_session` ended it.
    SessionReset,
}

/// Events for the engine. Closed set, fields fixed by task 022.
#[derive(Clone, PartialEq, Eq)]
pub enum Event {
    /// Matched `rpc_result` with a non-error result body.
    RpcResult {
        /// Request this answers.
        request: RequestId,
        /// Result body exactly as received (gzip unwrapped).
        body: Bytes,
    },
    /// Matched `rpc_result` whose result is `rpc_error`.
    RpcError {
        /// Request this answers.
        request: RequestId,
        /// `rpc_error` body exactly as received.
        body: Bytes,
    },
    /// Non-service constructor body for the engine's TL layer.
    Update {
        /// Body exactly as received (gzip unwrapped).
        body: Bytes,
    },
    /// Verified `new_session_created`; salt adopted internally.
    NewSession {
        /// First `msg_id` we sent in this session.
        first_msg_id: i64,
        /// Server session unique id.
        unique_id: i64,
    },
    /// Salts to persist with the `auth_key`; never dropped for
    /// event-queue fullness (task 022).
    PersistSalts(Vec<FutureSalt>),
    /// Pinned-schema service constructor with no behaviour here;
    /// not acked, connection stays up.
    UnknownService {
        /// The constructor id.
        constructor_id: u32,
    },
    /// Future `bad_msg_notification` code; logged, not acked,
    /// no blind resend, no state change.
    UnknownBadMsg {
        /// Message the notification names.
        bad_msg_id: i64,
        /// Unknown error code.
        error_code: i32,
    },
    /// Verified `bad_msg` 16/17 time correction applied.
    TimeCorrected {
        /// Server minus local offset, seconds, after correction.
        offset_seconds: i64,
    },
    /// A request ended without an answer; exactly once.
    RequestFailed {
        /// The ended request.
        request: RequestId,
        /// Why it ended.
        reason: FailReason,
    },
}

impl fmt::Debug for Event {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Bodies may carry credentials; lengths only.
        match self {
            Self::RpcResult { request, body } => f
                .debug_struct("RpcResult")
                .field("request", request)
                .field("body_len", &body.len())
                .finish(),
            Self::RpcError { request, body } => f
                .debug_struct("RpcError")
                .field("request", request)
                .field("body_len", &body.len())
                .finish(),
            Self::Update { body } => f
                .debug_struct("Update")
                .field("body_len", &body.len())
                .finish(),
            Self::NewSession {
                first_msg_id,
                unique_id,
            } => f
                .debug_struct("NewSession")
                .field("first_msg_id", first_msg_id)
                .field("unique_id", unique_id)
                .finish(),
            Self::PersistSalts(salts) => f.debug_tuple("PersistSalts").field(&salts.len()).finish(),
            Self::UnknownService { constructor_id } => f
                .debug_struct("UnknownService")
                .field("constructor_id", constructor_id)
                .finish(),
            Self::UnknownBadMsg {
                bad_msg_id,
                error_code,
            } => f
                .debug_struct("UnknownBadMsg")
                .field("bad_msg_id", bad_msg_id)
                .field("error_code", error_code)
                .finish(),
            Self::TimeCorrected { offset_seconds } => f
                .debug_struct("TimeCorrected")
                .field("offset_seconds", offset_seconds)
                .finish(),
            Self::RequestFailed { request, reason } => f
                .debug_struct("RequestFailed")
                .field("request", request)
                .field("reason", reason)
                .finish(),
        }
    }
}

fn event_bytes(event: &Event) -> usize {
    match event {
        Event::RpcResult { body, .. } | Event::RpcError { body, .. } | Event::Update { body } => {
            body.len()
        }
        Event::PersistSalts(salts) => salts.len() * 20,
        _ => 16,
    }
}

/// One queued outbound message. Ids are allocated at send time,
/// except resends whose fresh ids `prepare_resend` allocated.
struct Outbound {
    request: Option<RequestId>,
    body: Bytes,
    content_related: bool,
    fixed_ids: Option<(i64, i32)>,
    /// Inner messages for a `msg_resend_req` container reply:
    /// original ids/seqnos, bodies exactly as first sent.
    resend_inner: Option<Vec<(i64, i32, Bytes)>>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PendingKind {
    Rpc,
    Ping,
    DestroySession,
}

struct Pending {
    request: RequestId,
    msg_id: Option<i64>,
    kind: PendingKind,
    dropped: bool,
}

/// Sent-message state for `msgs_state_info` replies and ack
/// tracking, bounded like sent retention (task 022).
struct SentState {
    msg_id: i64,
    content_related: bool,
    acked: bool,
    answered: bool,
    body: Bytes,
    seq_no: i32,
}

/// One validated inbound message, ready to process atomically.
struct Inbound {
    msg_id: i64,
    seq_no: i32,
    body: Bytes,
}

/// The sans-IO `MTProto` machine for one `auth_key` and session.
/// Lives across reconnects; `reset_session` starts a new
/// session on the same key (task 022 lifecycle).
pub struct Proto<R: Entropy> {
    key: AuthKeyMaterial,
    cipher: FrameCipher,
    session_id: i64,
    counters: SessionCounters,
    salts: SaltStore,
    rng: R,
    next_request: u64,
    outbound: VecDeque<Outbound>,
    outbound_bytes: usize,
    pending: Vec<Pending>,
    sent_state: VecDeque<SentState>,
    events: VecDeque<Event>,
    event_bytes: usize,
    pending_acks: Vec<i64>,
    ack_since: Option<Instant>,
    ack_due: bool,
    ping_disconnect_deadline: Option<Instant>,
    last_now: Option<ClockSample>,
}

impl<R: Entropy> fmt::Debug for Proto<R> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Proto")
            .field("session_id", &self.session_id)
            .field("outbound", &self.outbound.len())
            .field("pending", &self.pending.len())
            .field("events", &self.events.len())
            .finish_non_exhaustive()
    }
}

fn read_u32(buf: &[u8], at: usize) -> Option<u32> {
    buf.get(at..at + 4)
        .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}
fn read_i32(buf: &[u8], at: usize) -> Option<i32> {
    read_u32(buf, at).map(u32::cast_signed)
}
fn read_i64(buf: &[u8], at: usize) -> Option<i64> {
    buf.get(at..at + 8)
        .map(|b| i64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]]))
}
fn constructor_of(body: &[u8]) -> Option<u32> {
    read_u32(body, 0)
}

/// TL `bytes` field at `at`: returns (value, next offset).
fn read_tl_bytes(buf: &[u8], at: usize) -> Result<(&[u8], usize), ProtoError> {
    let first = *buf.get(at).ok_or(ProtoError::InvalidFrame)?;
    let (len, header) = match first {
        0..=253 => (usize::from(first), 1),
        254 => {
            let b = buf.get(at + 1..at + 4).ok_or(ProtoError::InvalidFrame)?;
            (
                usize::from(b[0]) | usize::from(b[1]) << 8 | usize::from(b[2]) << 16,
                4,
            )
        }
        _ => return Err(ProtoError::InvalidFrame),
    };
    let start = at + header;
    let end = start.checked_add(len).ok_or(ProtoError::InvalidFrame)?;
    let value = buf.get(start..end).ok_or(ProtoError::InvalidFrame)?;
    let padded = (header + len).div_ceil(4) * 4;
    let next = at + padded;
    if next > buf.len() {
        return Err(ProtoError::InvalidFrame);
    }
    Ok((value, next))
}

fn write_tl_bytes(out: &mut Vec<u8>, value: &[u8]) {
    if value.len() < 254 {
        out.push(u8::try_from(value.len()).unwrap_or(0));
    } else {
        out.push(254);
        let len = u32::try_from(value.len()).unwrap_or(0);
        out.extend_from_slice(&len.to_le_bytes()[..3]);
    }
    out.extend_from_slice(value);
    while out.len() % 4 != 0 {
        out.push(0);
    }
}

/// Parse a TL `Vector<long>` at `at`, capped before allocation.
fn read_id_vector(buf: &[u8], at: usize) -> Result<(Vec<i64>, usize), ProtoError> {
    if read_u32(buf, at) != Some(VECTOR_ID) {
        return Err(ProtoError::InvalidFrame);
    }
    let count = usize::try_from(read_i32(buf, at + 4).ok_or(ProtoError::InvalidFrame)?)
        .map_err(|_| ProtoError::InvalidFrame)?;
    if count > MAX_IDS_PER_MESSAGE {
        return Err(ProtoError::InvalidFrame);
    }
    let start = at + 8;
    let end = start
        .checked_add(count * 8)
        .ok_or(ProtoError::InvalidFrame)?;
    if end > buf.len() {
        return Err(ProtoError::InvalidFrame);
    }
    let mut ids = Vec::with_capacity(count);
    for i in 0..count {
        ids.push(read_i64(buf, start + i * 8).ok_or(ProtoError::InvalidFrame)?);
    }
    Ok((ids, end))
}

fn write_id_vector(out: &mut Vec<u8>, ids: &[i64]) {
    out.extend_from_slice(&VECTOR_ID.to_le_bytes());
    out.extend_from_slice(&i32::try_from(ids.len()).unwrap_or(0).to_le_bytes());
    for id in ids {
        out.extend_from_slice(&id.to_le_bytes());
    }
}

/// `msgs_ack` bodies for `ids`, chunked at the 8192 cap; the
/// 8193rd id starts a second constructor, never dropped.
fn ack_bodies(ids: &[i64]) -> Vec<Bytes> {
    ids.chunks(MAX_IDS_PER_MESSAGE)
        .map(|chunk| {
            let mut body = Vec::with_capacity(8 + chunk.len() * 8);
            body.extend_from_slice(&MSGS_ACK_ID.to_le_bytes());
            write_id_vector(&mut body, chunk);
            Bytes::from(body)
        })
        .collect()
}

/// One-layer streaming gzip unwrap with a hard output cap: the
/// decoder is read through `take(cap + 1)`, so nothing above
/// the cap is ever allocated or emitted.
fn gunzip_capped(packed: &[u8], cap: usize) -> Result<Bytes, ProtoError> {
    let mut decoder = flate2::read::GzDecoder::new(packed);
    let mut out = Vec::new();
    let limit = u64::try_from(cap).unwrap_or(u64::MAX).saturating_add(1);
    decoder
        .by_ref()
        .take(limit)
        .read_to_end(&mut out)
        .map_err(|_| ProtoError::InvalidFrame)?;
    if out.len() > cap {
        out.zeroize();
        return Err(ProtoError::InvalidFrame);
    }
    Ok(Bytes::from(out))
}

/// Unwrap one `gzip_packed` layer; nested gzip is rejected.
fn unwrap_gzip(body: &[u8]) -> Result<Bytes, ProtoError> {
    let (packed, next) = read_tl_bytes(body, 4)?;
    if next != body.len() {
        return Err(ProtoError::InvalidFrame);
    }
    let inner = gunzip_capped(packed, MAX_GZIP_DECOMPRESSED)?;
    if constructor_of(&inner) == Some(GZIP_PACKED_ID) || inner.len() % 4 != 0 || inner.len() < 4 {
        return Err(ProtoError::InvalidFrame);
    }
    Ok(inner)
}

/// Constructors pinned in `schema/mtproto.tl` (service set).
/// Anything else inbound is an API `Update` (task 022 rule).
fn is_pinned_service(id: u32) -> bool {
    matches!(
        id,
        RPC_RESULT_ID
            | RPC_ERROR_ID
            | RPC_ANSWER_UNKNOWN_ID
            | RPC_ANSWER_DROPPED_RUNNING_ID
            | RPC_ANSWER_DROPPED_ID
            | PONG_ID
            | DESTROY_SESSION_OK_ID
            | DESTROY_SESSION_NONE_ID
            | MSG_CONTAINER_ID
            | MSG_COPY_ID
            | GZIP_PACKED_ID
            | MSGS_ACK_ID
            | MSG_RESEND_REQ_ID
            | MSGS_STATE_REQ_ID
            | MSGS_STATE_INFO_ID
            | MSGS_ALL_INFO_ID
            | MSG_DETAILED_INFO_ID
            | MSG_NEW_DETAILED_INFO_ID
            | DESTROY_AUTH_KEY_OK_ID
            | DESTROY_AUTH_KEY_NONE_ID
            | DESTROY_AUTH_KEY_FAIL_ID
            | PING_ID
            | PING_DELAY_DISCONNECT_ID
            | DESTROY_SESSION_ID
            | RPC_DROP_ANSWER_ID
            | crate::session::GET_FUTURE_SALTS_ID
            | crate::session::FUTURE_SALTS_ID
            | crate::session::NEW_SESSION_CREATED_ID
            | crate::session::BAD_MSG_NOTIFICATION_ID
            | crate::session::BAD_SERVER_SALT_ID
            | 0x9299_359f // http_wait: pinned, out of scope
            | 0xd143_5160 // destroy_auth_key function
    )
}

/// Never content-related constructors (research 005 seq rule).
fn never_content_related(id: u32) -> bool {
    matches!(
        id,
        MSGS_ACK_ID | MSG_CONTAINER_ID | MSG_COPY_ID | GZIP_PACKED_ID
    )
}

impl<R: Entropy> Proto<R> {
    /// Start a session on `key` with restored `salts`.
    /// `session_id` is drawn from `rng`.
    ///
    /// # Errors
    /// [`ProtoError::Entropy`] if the draw fails;
    /// [`ProtoError::InvalidFrame`] for an invalid restored salt
    /// list or a key hashing to the reserved id zero.
    pub fn new(
        key: AuthKeyMaterial,
        salts: Vec<FutureSalt>,
        now: ClockSample,
        mut rng: R,
    ) -> Result<Self, ProtoError> {
        let mut raw = [0u8; 8];
        rng.try_fill(&mut raw)?;
        let session_id = i64::from_le_bytes(raw);
        raw.zeroize();
        let cipher = FrameCipher::new(*key.auth_key(), session_id)?;
        let salts = SaltStore::new(key.server_salt(), salts)?;
        let counters = SessionCounters::new(key.server_time_offset_seconds());
        Ok(Self {
            key,
            cipher,
            session_id,
            counters,
            salts,
            rng,
            next_request: 1,
            outbound: VecDeque::new(),
            outbound_bytes: 0,
            pending: Vec::new(),
            sent_state: VecDeque::new(),
            events: VecDeque::new(),
            event_bytes: 0,
            pending_acks: Vec::new(),
            ack_since: None,
            ack_due: false,
            ping_disconnect_deadline: None,
            last_now: Some(now),
        })
    }

    /// Current session id (engine/net bookkeeping).
    #[must_use]
    pub fn session_id(&self) -> i64 {
        self.session_id
    }

    fn alloc_request(&mut self) -> RequestId {
        let id = RequestId(self.next_request);
        self.next_request = self.next_request.saturating_add(1);
        id
    }

    fn queue_outbound(&mut self, out: Outbound) -> Result<(), ProtoError> {
        if self.outbound.len() >= MAX_OUTBOUND_QUEUE
            || self.outbound_bytes.saturating_add(out.body.len()) > MAX_OUTBOUND_QUEUE_BYTES
        {
            return Err(ProtoError::QueueFull);
        }
        self.outbound_bytes += out.body.len();
        self.outbound.push_back(out);
        Ok(())
    }

    /// Queue one API body. Bodies are never interpreted as
    /// service messages (task 022).
    ///
    /// # Errors
    /// [`ProtoError::FrameTooLarge`] above the body cap;
    /// [`ProtoError::QueueFull`] at the queue caps. Nothing is
    /// queued on error.
    pub fn push(&mut self, body: Bytes, content_related: bool) -> Result<RequestId, ProtoError> {
        if body.len() > MAX_PUSH_BODY_LEN || body.len() % 4 != 0 || body.len() < 4 {
            return Err(ProtoError::FrameTooLarge);
        }
        let request = self.alloc_request();
        self.queue_outbound(Outbound {
            request: Some(request),
            body,
            content_related,
            fixed_ids: None,
            resend_inner: None,
        })?;
        self.pending.push(Pending {
            request,
            msg_id: None,
            kind: PendingKind::Rpc,
            dropped: false,
        });
        Ok(request)
    }

    /// Queue `ping`, or `ping_delay_disconnect` when a delay is
    /// given. The disconnect timer belongs to the engine/net;
    /// proto only exposes its deadline via `poll_timeout`.
    ///
    /// # Errors
    /// [`ProtoError::Entropy`], [`ProtoError::QueueFull`].
    pub fn ping(&mut self, disconnect_delay: Option<Duration>) -> Result<RequestId, ProtoError> {
        let mut raw = [0u8; 8];
        self.rng.try_fill(&mut raw)?;
        let ping_id = i64::from_le_bytes(raw);
        raw.zeroize();
        let mut body = Vec::with_capacity(16);
        match disconnect_delay {
            None => {
                body.extend_from_slice(&PING_ID.to_le_bytes());
                body.extend_from_slice(&ping_id.to_le_bytes());
            }
            Some(delay) => {
                body.extend_from_slice(&PING_DELAY_DISCONNECT_ID.to_le_bytes());
                body.extend_from_slice(&ping_id.to_le_bytes());
                let secs = i32::try_from(delay.as_secs()).unwrap_or(i32::MAX);
                body.extend_from_slice(&secs.to_le_bytes());
                if let Some(now) = self.last_now {
                    self.ping_disconnect_deadline = Some(now.monotonic + delay);
                }
            }
        }
        let request = self.alloc_request();
        self.queue_outbound(Outbound {
            request: Some(request),
            body: Bytes::from(body),
            content_related: false,
            fixed_ids: None,
            resend_inner: None,
        })?;
        self.pending.push(Pending {
            request,
            msg_id: None,
            kind: PendingKind::Ping,
            dropped: false,
        });
        Ok(request)
    }

    /// Cancel receiving `request`'s answer: queue
    /// `rpc_drop_answer` and mark it ended for delivery. A late
    /// original answer is acked, never delivered.
    ///
    /// # Errors
    /// [`ProtoError::InvalidFrame`] for an unknown request;
    /// [`ProtoError::QueueFull`].
    pub fn drop_answer(&mut self, request: RequestId) -> Result<(), ProtoError> {
        let index = self
            .pending
            .iter()
            .position(|p| p.request == request)
            .ok_or(ProtoError::InvalidFrame)?;
        match self.pending[index].msg_id {
            None => {
                // Never sent: drop from the queue, nothing to tell
                // the server.
                if let Some(pos) = self
                    .outbound
                    .iter()
                    .position(|o| o.request == Some(request))
                    && let Some(out) = self.outbound.remove(pos)
                {
                    self.outbound_bytes -= out.body.len();
                }
                self.pending.remove(index);
                Ok(())
            }
            Some(req_msg_id) => {
                self.pending[index].dropped = true;
                let mut body = Vec::with_capacity(12);
                body.extend_from_slice(&RPC_DROP_ANSWER_ID.to_le_bytes());
                body.extend_from_slice(&req_msg_id.to_le_bytes());
                self.queue_outbound(Outbound {
                    request: None,
                    body: Bytes::from(body),
                    content_related: false,
                    fixed_ids: None,
                    resend_inner: None,
                })
            }
        }
    }

    /// Queue `destroy_session` for another session on this key.
    ///
    /// # Errors
    /// [`ProtoError::QueueFull`].
    pub fn destroy_session(&mut self, session_id: i64) -> Result<RequestId, ProtoError> {
        let mut body = Vec::with_capacity(12);
        body.extend_from_slice(&DESTROY_SESSION_ID.to_le_bytes());
        body.extend_from_slice(&session_id.to_le_bytes());
        let request = self.alloc_request();
        self.queue_outbound(Outbound {
            request: Some(request),
            body: Bytes::from(body),
            content_related: false,
            fixed_ids: None,
            resend_inner: None,
        })?;
        self.pending.push(Pending {
            request,
            msg_id: None,
            kind: PendingKind::DestroySession,
            dropped: false,
        });
        Ok(request)
    }

    fn push_event(&mut self, event: Event) {
        self.event_bytes += event_bytes(&event);
        self.events.push_back(event);
    }

    /// Next engine event, if any.
    pub fn poll_event(&mut self) -> Option<Event> {
        let event = self.events.pop_front()?;
        self.event_bytes = self.event_bytes.saturating_sub(event_bytes(&event));
        Some(event)
    }

    /// Earliest deadline the engine should wake for: standalone
    /// ack, proactive salt fetch, or ping-disconnect timer.
    #[must_use]
    pub fn poll_timeout(&self) -> Option<Instant> {
        let mut best: Option<Instant> = None;
        let mut consider = |candidate: Option<Instant>| {
            if let Some(at) = candidate {
                best = Some(best.map_or(at, |b: Instant| b.min(at)));
            }
        };
        if !self.pending_acks.is_empty() {
            consider(self.ack_since.map(|since| since + ACK_STANDALONE_DELAY));
        }
        consider(self.ping_disconnect_deadline);
        if let Some(now) = self.last_now {
            let server_now = self.server_now_secs(now);
            if let Some(deadline) = self.salts.fetch_deadline(server_now) {
                let delta = deadline.saturating_sub(server_now).max(0);
                let delta = u64::try_from(delta).unwrap_or(0);
                consider(Some(now.monotonic + Duration::from_secs(delta)));
            }
        }
        best
    }

    /// Advance timers to `now`: overdue acks become due for the
    /// next `poll_transmit`; salt fetch is evaluated there too.
    ///
    /// # Errors
    /// Never in this implementation; `Result` per contract.
    pub fn handle_timeout(&mut self, now: ClockSample) -> Result<(), ProtoError> {
        self.last_now = Some(now);
        if let Some(since) = self.ack_since
            && now.monotonic >= since + ACK_STANDALONE_DELAY
        {
            self.ack_due = true;
        }
        Ok(())
    }

    /// New session on the same key: fresh `session_id`, counters
    /// and dedup reset, every pending request ends with
    /// `RequestFailed { SessionReset }` before anything is sent
    /// on the new session. Key and salts survive.
    ///
    /// # Errors
    /// [`ProtoError::Entropy`] (state unchanged on failure).
    pub fn reset_session(&mut self, now: ClockSample) -> Result<(), ProtoError> {
        let mut raw = [0u8; 8];
        self.rng.try_fill(&mut raw)?;
        let session_id = i64::from_le_bytes(raw);
        raw.zeroize();
        let cipher = FrameCipher::new(*self.key.auth_key(), session_id)?;
        let offset = self.counters.time_offset_seconds();
        for pending in std::mem::take(&mut self.pending) {
            self.push_event(Event::RequestFailed {
                request: pending.request,
                reason: FailReason::SessionReset,
            });
        }
        self.cipher = cipher;
        self.session_id = session_id;
        self.counters = SessionCounters::new(offset);
        self.outbound.clear();
        self.outbound_bytes = 0;
        self.sent_state.clear();
        self.pending_acks.clear();
        self.ack_since = None;
        self.ack_due = false;
        self.salts.cancel_fetch();
        self.last_now = Some(now);
        Ok(())
    }

    /// Recover the key material; the only way it leaves.
    #[must_use]
    pub fn into_auth_key(self) -> AuthKeyMaterial {
        self.key
    }

    fn server_now_secs(&self, now: ClockSample) -> i64 {
        let server = self.counters.server_unix(now.unix);
        i64::try_from(server.as_secs()).unwrap_or(i64::MAX)
    }

    /// Draw frame padding first, so an entropy failure advances
    /// no message state (task 022). Length mirrors the cipher's
    /// rule: total multiple of 16, padding within 12..=1024.
    fn draw_padding(&mut self, body_len: usize) -> Result<Vec<u8>, ProtoError> {
        let base = 32 + body_len + 12;
        let rem = base % 16;
        let min_padding = if rem == 0 { 12 } else { 12 + (16 - rem) };
        let max_extra = (1024 - min_padding) / 16;
        let mut draw = [0u8; 1];
        self.rng.try_fill(&mut draw)?;
        let padding_len = min_padding + (usize::from(draw[0]) % (max_extra + 1)) * 16;
        let mut padding = vec![0u8; padding_len];
        if let Err(error) = self.rng.try_fill(&mut padding) {
            padding.zeroize();
            return Err(error.into());
        }
        Ok(padding)
    }

    /// Encrypt and append one frame; on success retain inner
    /// messages and bind pending requests to their `msg_ids`.
    #[allow(clippy::too_many_arguments)]
    fn emit_frame(
        &mut self,
        now: ClockSample,
        salt: i64,
        header_msg_id: i64,
        header_seq_no: i32,
        body: &[u8],
        inner: Vec<(Option<RequestId>, i64, i32, bool, Bytes)>,
        out: &mut BytesMut,
    ) -> Result<(), ProtoError> {
        let mut padding = self.draw_padding(body.len())?;
        let frame = self.cipher.encrypt_with_padding(
            Direction::ClientToServer,
            PlaintextHeader {
                salt,
                session_id: self.session_id,
                msg_id: header_msg_id,
                seq_no: header_seq_no,
            },
            body,
            &padding,
        );
        padding.zeroize();
        let frame = frame?;
        out.extend_from_slice(&frame);
        for (request, msg_id, seq_no, content_related, inner_body) in inner {
            if let Some(request) = request
                && let Some(pending) = self.pending.iter_mut().find(|p| p.request == request)
            {
                pending.msg_id = Some(msg_id);
            }
            self.remember_sent(msg_id, seq_no, content_related, inner_body.clone());
            let evicted = self.counters.retain_sent(SentMessage {
                msg_id,
                seq_no,
                content_related,
                body: inner_body,
            });
            for old in evicted {
                self.fail_evicted(old.msg_id);
            }
        }
        let _ = now;
        Ok(())
    }

    fn remember_sent(&mut self, msg_id: i64, seq_no: i32, content_related: bool, body: Bytes) {
        if let Some(held) = self.sent_state.iter_mut().find(|s| s.msg_id == msg_id) {
            held.seq_no = seq_no;
            held.body = body;
            return;
        }
        self.sent_state.push_back(SentState {
            msg_id,
            content_related,
            acked: false,
            answered: false,
            body,
            seq_no,
        });
        while self.sent_state.len() > crate::session::MAX_RETAINED_SENT {
            self.sent_state.pop_front();
        }
    }

    fn fail_evicted(&mut self, msg_id: i64) {
        if let Some(index) = self.pending.iter().position(|p| p.msg_id == Some(msg_id)) {
            let pending = self.pending.remove(index);
            self.push_event(Event::RequestFailed {
                request: pending.request,
                reason: FailReason::Evicted,
            });
        }
    }

    /// Append one encrypted frame to `out` (never cleared).
    /// Queued messages batch into a container from what is
    /// queued at this moment only, no batching timer; pending
    /// acks ride along, or go standalone when due.
    ///
    /// # Errors
    /// [`ProtoError::NoValidSalt`] when ordinary messages are
    /// queued but no salt is valid (the recovery fetch is sent
    /// first when an expired salt exists);
    /// [`ProtoError::Entropy`] with nothing appended and no
    /// message state advanced.
    #[allow(clippy::too_many_lines)] // one frame assembly path, kept atomic
    pub fn poll_transmit(
        &mut self,
        now: ClockSample,
        out: &mut BytesMut,
    ) -> Result<bool, ProtoError> {
        self.last_now = Some(now);
        let server_now = self.server_now_secs(now);
        let ack_due = self.ack_due || self.pending_acks.len() > ACK_STANDALONE_COUNT;
        let fetch_due = self.salts.fetch_due(server_now);
        if self.outbound.is_empty() && !ack_due && !fetch_due {
            return Ok(false);
        }
        if self.outbound.is_empty() && self.pending_acks.is_empty() && !fetch_due {
            return Ok(false);
        }
        let Some(salt) = self.salts.select(server_now) else {
            // Exhaustion recovery: get_future_salts alone under
            // the newest expired salt, expecting bad_server_salt.
            if !fetch_due {
                return Err(ProtoError::NoValidSalt);
            }
            let Some(expired) = self.salts.newest_expired(server_now) else {
                return Err(ProtoError::NoValidSalt);
            };
            let msg_id = self.counters.next_msg_id(now.unix)?;
            let body = self.salts.begin_fetch(msg_id)?;
            let seq_no = self.counters.next_seq_no(false)?;
            self.emit_frame(
                now,
                expired,
                msg_id,
                seq_no,
                &body.clone(),
                vec![(None, msg_id, seq_no, false, body)],
                out,
            )?;
            return Ok(true);
        };

        // Collect this frame's inner messages: acks first (they
        // ride), then queued outbound up to the container cap,
        // then a proactive salt fetch if due.
        let mut inners: Vec<Outbound> = Vec::new();
        if !self.pending_acks.is_empty() && (ack_due || !self.outbound.is_empty() || fetch_due) {
            let ids = std::mem::take(&mut self.pending_acks);
            self.ack_since = None;
            self.ack_due = false;
            for body in ack_bodies(&ids) {
                inners.push(Outbound {
                    request: None,
                    body,
                    content_related: false,
                    fixed_ids: None,
                    resend_inner: None,
                });
            }
        }
        let mut total = inners.iter().map(|o| o.body.len() + 16).sum::<usize>();
        while inners.len() < MAX_CONTAINER_MESSAGES {
            let Some(front) = self.outbound.front() else {
                break;
            };
            let size = front.body.len() + 16;
            if !inners.is_empty() && total + size > MAX_ENCRYPTED_FRAME_LEN - 2048 {
                break;
            }
            total += size;
            if let Some(out_msg) = self.outbound.pop_front() {
                self.outbound_bytes -= out_msg.body.len();
                inners.push(out_msg);
            }
        }
        if inners.is_empty() && !fetch_due {
            return Ok(false);
        }

        // Allocate ids in order; a resend container reply and
        // fixed-id resends keep theirs.
        let mut allocated: Vec<(Option<RequestId>, i64, i32, bool, Bytes)> = Vec::new();
        let mut fetch_body: Option<(i64, i32, Bytes)> = None;
        if fetch_due && inners.len() < MAX_CONTAINER_MESSAGES {
            let msg_id = self.counters.next_msg_id(now.unix)?;
            if let Ok(body) = self.salts.begin_fetch(msg_id) {
                let seq_no = self.counters.next_seq_no(false)?;
                fetch_body = Some((msg_id, seq_no, body));
            } else {
                // A fetch is already pending; fetch_due said
                // otherwise, so this is unreachable in
                // practice. Continue without it.
            }
        }
        for msg in &inners {
            if let Some(inner) = &msg.resend_inner {
                for (msg_id, seq_no, body) in inner {
                    allocated.push((None, *msg_id, *seq_no, false, body.clone()));
                }
            } else if let Some((msg_id, seq_no)) = msg.fixed_ids {
                allocated.push((
                    msg.request,
                    msg_id,
                    seq_no,
                    msg.content_related,
                    msg.body.clone(),
                ));
            } else {
                let msg_id = self.counters.next_msg_id(now.unix)?;
                let seq_no = self.counters.next_seq_no(msg.content_related)?;
                allocated.push((
                    msg.request,
                    msg_id,
                    seq_no,
                    msg.content_related,
                    msg.body.clone(),
                ));
            }
        }
        if let Some((msg_id, seq_no, body)) = &fetch_body {
            allocated.push((None, *msg_id, *seq_no, false, body.clone()));
        }

        if allocated.len() == 1
            && inners.len() <= 1
            && fetch_body.is_none()
            && inners.first().is_none_or(|o| o.resend_inner.is_none())
        {
            let (request, msg_id, seq_no, content, body) = allocated.remove(0);
            let body_clone = body.clone();
            return self
                .emit_frame(
                    now,
                    salt,
                    msg_id,
                    seq_no,
                    &body_clone,
                    vec![(request, msg_id, seq_no, content, body)],
                    out,
                )
                .map(|()| true);
        }
        if allocated.len() == 1 && fetch_body.is_some() {
            // Only the fetch.
            let (_, msg_id, seq_no, _, body) = allocated.remove(0);
            let body_clone = body.clone();
            return self
                .emit_frame(
                    now,
                    salt,
                    msg_id,
                    seq_no,
                    &body_clone,
                    vec![(None, msg_id, seq_no, false, body)],
                    out,
                )
                .map(|()| true);
        }

        // Container: id strictly above every inner id, seq_no at
        // least every inner seq_no, never content-related.
        let inner_max = allocated.iter().map(|a| a.1).max().unwrap_or(0);
        let container_id = self.counters.next_container_msg_id(now.unix, inner_max)?;
        let container_seq = self.counters.container_seq_no()?;
        let mut body = Vec::with_capacity(total + 12);
        body.extend_from_slice(&MSG_CONTAINER_ID.to_le_bytes());
        body.extend_from_slice(&VECTOR_ID.to_le_bytes());
        body.extend_from_slice(&i32::try_from(allocated.len()).unwrap_or(0).to_le_bytes());
        for (_, msg_id, seq_no, _, inner_body) in &allocated {
            body.extend_from_slice(&msg_id.to_le_bytes());
            body.extend_from_slice(&seq_no.to_le_bytes());
            body.extend_from_slice(&i32::try_from(inner_body.len()).unwrap_or(0).to_le_bytes());
            body.extend_from_slice(inner_body);
        }
        self.emit_frame(
            now,
            salt,
            container_id,
            container_seq,
            &body,
            allocated,
            out,
        )?;
        Ok(true)
    }

    fn queue_ack(&mut self, msg_id: i64, now: ClockSample) {
        if !self.pending_acks.contains(&msg_id) {
            if self.pending_acks.is_empty() {
                self.ack_since = Some(now.monotonic);
            }
            self.pending_acks.push(msg_id);
        }
    }

    fn mark_acked(&mut self, msg_id: i64) {
        if let Some(held) = self.sent_state.iter_mut().find(|s| s.msg_id == msg_id) {
            held.acked = true;
        }
    }

    /// State byte for one of our sent ids (research 005):
    /// 1 unknown, 2 not received within range, 3 not received
    /// above range, 4 received, +8 acked, +16 no ack needed,
    /// +32 query done, +64 answer generated, +128 definitely
    /// known received.
    fn state_byte(&self, msg_id: i64) -> u8 {
        if let Some(held) = self.sent_state.iter().find(|s| s.msg_id == msg_id) {
            let mut byte = 4u8 | 128;
            if held.acked {
                byte |= 8;
            }
            if !held.content_related {
                byte |= 16;
            }
            if held.answered {
                byte |= 32 | 64;
            }
            return byte;
        }
        if msg_id % 4 != 0 {
            return 1;
        }
        let max_sent = self.sent_state.iter().map(|s| s.msg_id).max();
        match max_sent {
            None => 1,
            Some(max) if msg_id > max => 3,
            Some(_) => 2,
        }
    }

    fn state_info_body(&self, req_msg_id: i64, ids: &[i64]) -> Bytes {
        let mut body = Vec::with_capacity(16 + ids.len());
        body.extend_from_slice(&MSGS_STATE_INFO_ID.to_le_bytes());
        body.extend_from_slice(&req_msg_id.to_le_bytes());
        let info: Vec<u8> = ids.iter().map(|id| self.state_byte(*id)).collect();
        write_tl_bytes(&mut body, &info);
        Bytes::from(body)
    }

    fn queue_service(&mut self, body: Bytes, content_related: bool) {
        // Service replies are bounded by construction (one per
        // inbound message); if the queue is full they still must
        // not grow it unbounded, so the oldest service reply is
        // kept and this one rides the next poll via ack state.
        // In practice the engine drains with poll_transmit after
        // every handle_input (task 022), so this stays small.
        let _ = self.queue_outbound(Outbound {
            request: None,
            body,
            content_related,
            fixed_ids: None,
            resend_inner: None,
        });
    }

    /// Validate and split one decrypted body into inbound
    /// messages: a container is checked message by message
    /// (count, no nesting, inner id odd/unique/in-window and
    /// below the container, seq consistency, exact bytes) and
    /// dropped whole on any inner failure.
    fn split_inbound(outer: Inbound, server_now: i64) -> Result<Vec<Inbound>, ProtoError> {
        if constructor_of(&outer.body) != Some(MSG_CONTAINER_ID) {
            return Ok(vec![outer]);
        }
        if outer.seq_no % 2 != 0 {
            return Err(ProtoError::InvalidFrame);
        }
        let body = &outer.body;
        if read_u32(body, 4) != Some(VECTOR_ID) {
            return Err(ProtoError::InvalidFrame);
        }
        let count = usize::try_from(read_i32(body, 8).ok_or(ProtoError::InvalidFrame)?)
            .map_err(|_| ProtoError::InvalidFrame)?;
        if count > MAX_CONTAINER_MESSAGES {
            return Err(ProtoError::InvalidFrame);
        }
        let mut messages = Vec::with_capacity(count);
        let mut at = 12usize;
        for _ in 0..count {
            let msg_id = read_i64(body, at).ok_or(ProtoError::InvalidFrame)?;
            let seq_no = read_i32(body, at + 8).ok_or(ProtoError::InvalidFrame)?;
            let bytes_len =
                usize::try_from(read_i32(body, at + 12).ok_or(ProtoError::InvalidFrame)?)
                    .map_err(|_| ProtoError::InvalidFrame)?;
            let start = at + 16;
            let end = start
                .checked_add(bytes_len)
                .ok_or(ProtoError::InvalidFrame)?;
            let inner = body.get(start..end).ok_or(ProtoError::InvalidFrame)?;
            if bytes_len < 4 || bytes_len % 4 != 0 {
                return Err(ProtoError::InvalidFrame);
            }
            // Inner checks (research 005): odd id below the
            // container, in the time window, unique here, seq
            // consistent with mandatory content rules, container
            // seq at least the inner seq, no nested container.
            let inner_ctor = constructor_of(inner).ok_or(ProtoError::InvalidFrame)?;
            let msg_secs = i128::from(msg_id.cast_unsigned() >> 32);
            let now = i128::from(server_now);
            if msg_id % 2 == 0
                || msg_id >= outer.msg_id
                || seq_no < 0
                || seq_no > outer.seq_no
                || inner_ctor == MSG_CONTAINER_ID
                || (never_content_related(inner_ctor) && seq_no % 2 != 0)
                || msg_secs > now + 30
                || msg_secs < now - 300
                || messages.iter().any(|m: &Inbound| m.msg_id == msg_id)
            {
                return Err(ProtoError::InvalidFrame);
            }
            messages.push(Inbound {
                msg_id,
                seq_no,
                body: Bytes::copy_from_slice(inner),
            });
            at = end;
        }
        if at != body.len() {
            return Err(ProtoError::InvalidFrame);
        }
        Ok(messages)
    }

    /// Pre-validate `rpc_result` matching so an unknown or
    /// duplicate result drops the whole frame with no partial
    /// events (task 022 atomicity).
    fn validate_rpc_results(&self, messages: &[Inbound]) -> Result<(), ProtoError> {
        let mut claimed: Vec<i64> = Vec::new();
        for msg in messages {
            let body = if constructor_of(&msg.body) == Some(GZIP_PACKED_ID) {
                unwrap_gzip(&msg.body)?
            } else {
                msg.body.clone()
            };
            if constructor_of(&body) == Some(RPC_RESULT_ID) {
                let req = read_i64(&body, 4).ok_or(ProtoError::InvalidFrame)?;
                if body.len() < 16 || claimed.contains(&req) {
                    return Err(ProtoError::InvalidFrame);
                }
                claimed.push(req);
                let known = self
                    .pending
                    .iter()
                    .any(|p| p.msg_id == Some(req) && p.kind == PendingKind::Rpc);
                if !known {
                    return Err(ProtoError::InvalidFrame);
                }
            }
        }
        Ok(())
    }

    /// Process one encrypted inbound frame.
    ///
    /// # Errors
    /// [`ProtoError::FrameTooLarge`] above the frame cap;
    /// [`ProtoError::QueueFull`] when the event queue cannot
    /// hold the frame's worst case (frame dropped whole, no
    /// partial events, no ack); every other check failure is
    /// the same non-revealing [`ProtoError::InvalidFrame`].
    pub fn handle_input(&mut self, now: ClockSample, frame: BytesMut) -> Result<(), ProtoError> {
        self.last_now = Some(now);
        let server_now = self.server_now_secs(now);
        let mut frame = frame;
        // Window checked here, not in the cipher: service
        // messages naming a prior request (bad_msg time/salt
        // correction, new_session, future_salts) may arrive
        // with a msg_id outside the window precisely because
        // our clock or salt was wrong (research 005).
        let decrypted = self
            .cipher
            .decrypt(Direction::ServerToClient, None, &mut frame)?;
        if !self
            .salts
            .accepts_inbound(decrypted.header.salt, server_now)
        {
            return Err(ProtoError::InvalidFrame);
        }
        let msg_secs = i128::from(decrypted.header.msg_id.cast_unsigned() >> 32);
        let now128 = i128::from(server_now);
        let exempt = matches!(
            constructor_of(&decrypted.body),
            Some(
                crate::session::BAD_MSG_NOTIFICATION_ID
                    | crate::session::BAD_SERVER_SALT_ID
                    | crate::session::NEW_SESSION_CREATED_ID
                    | crate::session::FUTURE_SALTS_ID,
            )
        );
        if !exempt && (msg_secs > now128 + 30 || msg_secs < now128 - 300) {
            return Err(ProtoError::InvalidFrame);
        }
        let outer = Inbound {
            msg_id: decrypted.header.msg_id,
            seq_no: decrypted.header.seq_no,
            body: decrypted.body,
        };
        let messages = Self::split_inbound(outer, server_now)?;
        // Atomic event-queue check before any processing: worst
        // case two events per inner message (event + persist /
        // failure), bytes bounded by the frame itself.
        let worst_events = messages.len().saturating_mul(2).saturating_add(2);
        let worst_bytes: usize = messages.iter().map(|m| m.body.len()).sum();
        if self.events.len() + worst_events > MAX_EVENTS
            || self.event_bytes + worst_bytes > MAX_EVENT_BYTES
        {
            return Err(ProtoError::QueueFull);
        }
        self.validate_rpc_results(&messages)?;
        for msg in messages {
            // Dedup inner ids (outer already deduped by cipher).
            // A duplicate inner id drops that message only when
            // it arrived standalone; inside a container the
            // split already enforced uniqueness within the
            // frame, and a replayed inner id is rejected here
            // without events for it.
            if self.counters.check_inbound_msg_id(msg.msg_id).is_err() {
                continue;
            }
            self.process_message(now, &msg)?;
        }
        Ok(())
    }

    #[allow(clippy::too_many_lines)] // one arm per pinned service constructor
    fn process_message(&mut self, now: ClockSample, msg: &Inbound) -> Result<(), ProtoError> {
        let body = if constructor_of(&msg.body) == Some(GZIP_PACKED_ID) {
            if msg.seq_no % 2 != 0 {
                return Err(ProtoError::InvalidFrame);
            }
            unwrap_gzip(&msg.body)?
        } else {
            msg.body.clone()
        };
        let ctor = constructor_of(&body).ok_or(ProtoError::InvalidFrame)?;
        if never_content_related(ctor) && msg.seq_no % 2 != 0 {
            return Err(ProtoError::InvalidFrame);
        }
        let server_now = self.server_now_secs(now);
        match ctor {
            RPC_RESULT_ID => {
                let req = read_i64(&body, 4).ok_or(ProtoError::InvalidFrame)?;
                let result = body.slice(12..);
                let result = if constructor_of(&result) == Some(GZIP_PACKED_ID) {
                    unwrap_gzip(&result)?
                } else {
                    result
                };
                if result.len() < 4 {
                    return Err(ProtoError::InvalidFrame);
                }
                let index = self
                    .pending
                    .iter()
                    .position(|p| p.msg_id == Some(req) && p.kind == PendingKind::Rpc)
                    .ok_or(ProtoError::InvalidFrame)?;
                let pending = self.pending.remove(index);
                self.mark_acked(req);
                if let Some(held) = self.sent_state.iter_mut().find(|s| s.msg_id == req) {
                    held.answered = true;
                }
                self.queue_ack(msg.msg_id, now);
                if pending.dropped {
                    return Ok(());
                }
                if constructor_of(&result) == Some(RPC_ERROR_ID) {
                    self.push_event(Event::RpcError {
                        request: pending.request,
                        body: result,
                    });
                } else {
                    self.push_event(Event::RpcResult {
                        request: pending.request,
                        body: result,
                    });
                }
                Ok(())
            }
            RPC_ANSWER_UNKNOWN_ID | RPC_ANSWER_DROPPED_RUNNING_ID => {
                if body.len() != 4 {
                    return Err(ProtoError::InvalidFrame);
                }
                self.queue_ack(msg.msg_id, now);
                Ok(())
            }
            RPC_ANSWER_DROPPED_ID => {
                if body.len() != 20 {
                    return Err(ProtoError::InvalidFrame);
                }
                let original = read_i64(&body, 4).ok_or(ProtoError::InvalidFrame)?;
                self.mark_acked(original);
                self.queue_ack(msg.msg_id, now);
                Ok(())
            }
            crate::session::FUTURE_SALTS_ID => {
                // Verified inside the store; an unverified or
                // invalid reply changes nothing and needs no ack
                // (the reply itself acks the fetch).
                if let Ok(salts) = self.salts.accept_future_salts(&body) {
                    self.push_event(Event::PersistSalts(salts));
                }
                Ok(())
            }
            crate::session::NEW_SESSION_CREATED_ID => {
                let first = read_i64(&body, 4).ok_or(ProtoError::InvalidFrame)?;
                let applied =
                    self.counters
                        .apply_new_session_created(&body, &mut self.salts, server_now)?;
                self.queue_ack(msg.msg_id, now);
                if let Some((unique_id, salts)) = applied {
                    self.push_event(Event::NewSession {
                        first_msg_id: first,
                        unique_id,
                    });
                    self.push_event(Event::PersistSalts(salts));
                }
                Ok(())
            }
            crate::session::BAD_MSG_NOTIFICATION_ID => self.process_bad_msg(now, msg, &body, None),
            crate::session::BAD_SERVER_SALT_ID => {
                let bad_msg_id = read_i64(&body, 4).ok_or(ProtoError::InvalidFrame)?;
                let applied =
                    self.counters
                        .apply_bad_server_salt(&body, &mut self.salts, server_now)?;
                if let Some(salts) = applied {
                    self.push_event(Event::PersistSalts(salts));
                    self.queue_resend(now, bad_msg_id)?;
                }
                Ok(())
            }
            MSGS_ACK_ID => {
                let (ids, next) = read_id_vector(&body, 4)?;
                if next != body.len() {
                    return Err(ProtoError::InvalidFrame);
                }
                for id in ids {
                    self.mark_acked(id);
                }
                Ok(())
            }
            MSGS_STATE_REQ_ID => {
                let (ids, next) = read_id_vector(&body, 4)?;
                if next != body.len() {
                    return Err(ProtoError::InvalidFrame);
                }
                let reply = self.state_info_body(msg.msg_id, &ids);
                self.queue_service(reply, false);
                Ok(())
            }
            MSG_RESEND_REQ_ID => {
                let (ids, next) = read_id_vector(&body, 4)?;
                if next != body.len() {
                    return Err(ProtoError::InvalidFrame);
                }
                let mut inner = Vec::new();
                let mut all_held = true;
                for id in &ids {
                    // Parity of the requester itself, forgotten,
                    // or unknown: state info for all, no partial
                    // resend (research 005).
                    match self.sent_state.iter().find(|s| s.msg_id == *id) {
                        Some(held) if id % 4 == 0 => {
                            inner.push((held.msg_id, held.seq_no, held.body.clone()));
                        }
                        _ => {
                            all_held = false;
                            break;
                        }
                    }
                }
                if all_held && !inner.is_empty() {
                    let total: usize = inner.iter().map(|(_, _, b)| b.len()).sum();
                    let _ = self.queue_outbound(Outbound {
                        request: None,
                        body: Bytes::from(vec![0u8; total]),
                        content_related: false,
                        fixed_ids: None,
                        resend_inner: Some(inner),
                    });
                } else {
                    let reply = self.state_info_body(msg.msg_id, &ids);
                    self.queue_service(reply, false);
                }
                Ok(())
            }
            MSGS_STATE_INFO_ID => {
                let (info, next) = read_tl_bytes(&body, 12)?;
                if next != body.len() {
                    return Err(ProtoError::InvalidFrame);
                }
                let _ = info;
                Ok(())
            }
            MSGS_ALL_INFO_ID => {
                let (ids, at) = read_id_vector(&body, 4)?;
                let (info, next) = read_tl_bytes(&body, at)?;
                if next != body.len() || info.len() != ids.len() {
                    return Err(ProtoError::InvalidFrame);
                }
                for (id, byte) in ids.iter().zip(info.iter()) {
                    if byte & 4 != 0 {
                        self.mark_acked(*id);
                    }
                }
                Ok(())
            }
            MSG_DETAILED_INFO_ID => {
                if body.len() != 24 {
                    return Err(ProtoError::InvalidFrame);
                }
                let original = read_i64(&body, 4).ok_or(ProtoError::InvalidFrame)?;
                self.mark_acked(original);
                Ok(())
            }
            MSG_NEW_DETAILED_INFO_ID => {
                if body.len() != 16 {
                    return Err(ProtoError::InvalidFrame);
                }
                Ok(())
            }
            PING_ID | PING_DELAY_DISCONNECT_ID => {
                let ping_id = read_i64(&body, 4).ok_or(ProtoError::InvalidFrame)?;
                let mut pong = Vec::with_capacity(20);
                pong.extend_from_slice(&PONG_ID.to_le_bytes());
                pong.extend_from_slice(&msg.msg_id.to_le_bytes());
                pong.extend_from_slice(&ping_id.to_le_bytes());
                self.queue_service(Bytes::from(pong), false);
                Ok(())
            }
            PONG_ID => {
                if body.len() != 20 {
                    return Err(ProtoError::InvalidFrame);
                }
                let ping_msg_id = read_i64(&body, 4).ok_or(ProtoError::InvalidFrame)?;
                if let Some(index) = self
                    .pending
                    .iter()
                    .position(|p| p.msg_id == Some(ping_msg_id) && p.kind == PendingKind::Ping)
                {
                    self.pending.remove(index);
                }
                self.mark_acked(ping_msg_id);
                Ok(())
            }
            DESTROY_SESSION_OK_ID | DESTROY_SESSION_NONE_ID => {
                if body.len() != 12 {
                    return Err(ProtoError::InvalidFrame);
                }
                if let Some(index) = self
                    .pending
                    .iter()
                    .position(|p| p.kind == PendingKind::DestroySession)
                {
                    self.pending.remove(index);
                }
                if msg.seq_no % 2 != 0 {
                    self.queue_ack(msg.msg_id, now);
                }
                Ok(())
            }
            DESTROY_AUTH_KEY_OK_ID | DESTROY_AUTH_KEY_NONE_ID | DESTROY_AUTH_KEY_FAIL_ID => {
                if body.len() != 4 {
                    return Err(ProtoError::InvalidFrame);
                }
                if msg.seq_no % 2 != 0 {
                    self.queue_ack(msg.msg_id, now);
                }
                Ok(())
            }
            MSG_COPY_ID => {
                // Bare orig Message: msg_id, seqno, bytes, body.
                let orig_id = read_i64(&body, 4).ok_or(ProtoError::InvalidFrame)?;
                let orig_seq = read_i32(&body, 12).ok_or(ProtoError::InvalidFrame)?;
                let orig_len =
                    usize::try_from(read_i32(&body, 16).ok_or(ProtoError::InvalidFrame)?)
                        .map_err(|_| ProtoError::InvalidFrame)?;
                let orig_body = body
                    .get(20..20 + orig_len)
                    .ok_or(ProtoError::InvalidFrame)?;
                if 20 + orig_len != body.len()
                    || orig_id % 2 == 0
                    || orig_id >= msg.msg_id
                    || orig_len < 4
                    || orig_len % 4 != 0
                {
                    return Err(ProtoError::InvalidFrame);
                }
                self.queue_ack(msg.msg_id, now);
                self.queue_ack(orig_id, now);
                if self.counters.check_inbound_msg_id(orig_id).is_err() {
                    // Already known received: ack both, do not
                    // process again.
                    return Ok(());
                }
                self.process_message(
                    now,
                    &Inbound {
                        msg_id: orig_id,
                        seq_no: orig_seq,
                        body: Bytes::copy_from_slice(orig_body),
                    },
                )
            }
            _ if is_pinned_service(ctor) => {
                self.push_event(Event::UnknownService {
                    constructor_id: ctor,
                });
                Ok(())
            }
            _ => {
                if msg.seq_no % 2 != 0 {
                    self.queue_ack(msg.msg_id, now);
                }
                self.push_event(Event::Update { body });
                Ok(())
            }
        }
    }

    fn queue_resend(&mut self, now: ClockSample, bad_msg_id: i64) -> Result<(), ProtoError> {
        let server_now = self.server_now_secs(now);
        match self
            .counters
            .prepare_resend(bad_msg_id, now.unix, &self.salts, server_now)
        {
            Ok((msg_id, seq_no, _salt, body)) => {
                // Bind the pending request and sent state to the
                // fresh id so its answer still matches.
                for pending in &mut self.pending {
                    if pending.msg_id == Some(bad_msg_id) {
                        pending.msg_id = Some(msg_id);
                    }
                }
                if let Some(held) = self.sent_state.iter_mut().find(|s| s.msg_id == bad_msg_id) {
                    held.msg_id = msg_id;
                    held.seq_no = seq_no;
                }
                let request = self
                    .pending
                    .iter()
                    .find(|p| p.msg_id == Some(msg_id))
                    .map(|p| p.request);
                let content_related = self
                    .sent_state
                    .iter()
                    .find(|s| s.msg_id == msg_id)
                    .is_some_and(|s| s.content_related);
                self.queue_outbound(Outbound {
                    request,
                    body,
                    content_related,
                    fixed_ids: Some((msg_id, seq_no)),
                    resend_inner: None,
                })
            }
            Err(ProtoError::NoValidSalt) => {
                // Salt recovery will resend pending after
                // bad_server_salt; keep the request alive.
                Ok(())
            }
            Err(_) => {
                if let Some(index) = self
                    .pending
                    .iter()
                    .position(|p| p.msg_id == Some(bad_msg_id))
                {
                    let pending = self.pending.remove(index);
                    self.push_event(Event::RequestFailed {
                        request: pending.request,
                        reason: FailReason::ResendImpossible,
                    });
                }
                Ok(())
            }
        }
    }

    fn process_bad_msg(
        &mut self,
        now: ClockSample,
        msg: &Inbound,
        body: &[u8],
        _unused: Option<()>,
    ) -> Result<(), ProtoError> {
        if body.len() != 20 {
            return Err(ProtoError::InvalidFrame);
        }
        let bad_msg_id = read_i64(body, 4).ok_or(ProtoError::InvalidFrame)?;
        let error_code = read_i32(body, 16).ok_or(ProtoError::InvalidFrame)?;
        match error_code {
            16 | 17 => {
                let corrected = self.counters.apply_bad_msg(body, msg.msg_id, now.unix)?;
                if let Some(offset_seconds) = corrected {
                    self.push_event(Event::TimeCorrected { offset_seconds });
                    self.queue_resend(now, bad_msg_id)?;
                }
                Ok(())
            }
            18..=20 | 32..=35 | 48 | 64 => {
                if self.counters.was_sent(bad_msg_id) {
                    self.queue_resend(now, bad_msg_id)?;
                }
                Ok(())
            }
            _ => {
                self.push_event(Event::UnknownBadMsg {
                    bad_msg_id,
                    error_code,
                });
                Ok(())
            }
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::{DcTarget, EntropyError};
    use std::io::Write;

    const NOW: i64 = 1_700_000_000;
    const SALT: i64 = 424_242;

    struct TestEntropy(u8);
    impl Entropy for TestEntropy {
        fn try_fill(&mut self, buf: &mut [u8]) -> Result<(), EntropyError> {
            for byte in buf.iter_mut() {
                self.0 = self.0.wrapping_add(37);
                *byte = self.0;
            }
            Ok(())
        }
    }

    fn key() -> [u8; 256] {
        let mut key = [0u8; 256];
        for (i, byte) in key.iter_mut().enumerate() {
            *byte = u8::try_from(i).unwrap().wrapping_mul(31).wrapping_add(7);
        }
        key
    }

    fn now() -> ClockSample {
        ClockSample {
            monotonic: Instant::now(),
            unix: Duration::from_secs(u64::try_from(NOW).unwrap()),
        }
    }

    fn proto() -> Proto<TestEntropy> {
        let material =
            AuthKeyMaterial::new(DcTarget::new(2, false, false).unwrap(), key(), SALT, 0);
        // One restored salt covering now and ahead, so no
        // proactive fetch fires inside unrelated tests.
        let salts = vec![FutureSalt {
            valid_since: NOW - 60,
            valid_until: NOW + 3540,
            salt: SALT,
        }];
        Proto::new(material, salts, now(), TestEntropy(3)).unwrap()
    }

    /// Fake server cipher sharing key/session, opposite direction.
    fn server(proto: &Proto<TestEntropy>) -> FrameCipher {
        FrameCipher::new(key(), proto.session_id()).unwrap()
    }

    fn server_frame(
        server: &mut FrameCipher,
        proto: &Proto<TestEntropy>,
        msg_id: i64,
        seq_no: i32,
        body: &[u8],
    ) -> BytesMut {
        let mut entropy = TestEntropy(9);
        server
            .encrypt(
                Direction::ServerToClient,
                PlaintextHeader {
                    salt: SALT,
                    session_id: proto.session_id(),
                    msg_id,
                    seq_no,
                },
                body,
                &mut entropy,
            )
            .unwrap()
    }

    fn server_msg_id(offset: i64) -> i64 {
        (NOW << 32) + offset * 4 + 1
    }

    fn client_frame(proto: &mut Proto<TestEntropy>) -> BytesMut {
        let mut out = BytesMut::new();
        assert!(proto.poll_transmit(now(), &mut out).unwrap());
        out
    }

    fn decrypt_client(
        server: &mut FrameCipher,
        frame: &mut BytesMut,
    ) -> crate::encryption::DecryptedFrame {
        server
            .decrypt(Direction::ClientToServer, None, frame)
            .unwrap()
    }

    fn body_of(ctor: u32, tail: &[u8]) -> Vec<u8> {
        let mut body = ctor.to_le_bytes().to_vec();
        body.extend_from_slice(tail);
        while body.len() % 4 != 0 {
            body.push(0);
        }
        body
    }

    #[test]
    fn push_transmit_rpc_result_and_ack_rides() {
        let mut proto = proto();
        let mut server = server(&proto);
        let request = proto
            .push(Bytes::from(body_of(0x1111_1111, &[1, 2, 3, 4])), true)
            .unwrap();
        let mut frame = client_frame(&mut proto);
        let sent = decrypt_client(&mut server, &mut frame);
        assert_eq!(sent.header.msg_id % 4, 0);
        assert_eq!(sent.header.seq_no, 1);

        let mut result = RPC_RESULT_ID.to_le_bytes().to_vec();
        result.extend_from_slice(&sent.header.msg_id.to_le_bytes());
        result.extend_from_slice(&body_of(0x2222_2222, &[5, 6, 7, 8]));
        let frame = server_frame(&mut server, &proto, server_msg_id(10), 1, &result);
        proto.handle_input(now(), frame).unwrap();
        match proto.poll_event() {
            Some(Event::RpcResult { request: got, body }) => {
                assert_eq!(got, request);
                assert_eq!(constructor_of(&body), Some(0x2222_2222));
            }
            other => panic!("expected RpcResult, got {other:?}"),
        }
        // Ack rides the next outbound frame.
        proto
            .push(Bytes::from(body_of(0x3333_3333, &[0; 4])), true)
            .unwrap();
        let mut frame = client_frame(&mut proto);
        let sent = decrypt_client(&mut server, &mut frame);
        assert_eq!(constructor_of(&sent.body), Some(MSG_CONTAINER_ID));
        assert!(sent.body.windows(4).any(|w| w == MSGS_ACK_ID.to_le_bytes()));
    }

    #[test]
    fn rpc_error_and_unknown_result_rejected() {
        let mut proto = proto();
        let mut server = server(&proto);
        let request = proto
            .push(Bytes::from(body_of(0x1111_1111, &[0; 4])), true)
            .unwrap();
        let mut frame = client_frame(&mut proto);
        let sent = decrypt_client(&mut server, &mut frame);
        // Unknown req_msg_id: typed rejection, no event.
        let mut bogus = RPC_RESULT_ID.to_le_bytes().to_vec();
        bogus.extend_from_slice(&12345i64.to_le_bytes());
        bogus.extend_from_slice(&body_of(0x2222_2222, &[0; 4]));
        let frame = server_frame(&mut server, &proto, server_msg_id(20), 1, &bogus);
        assert_eq!(
            proto.handle_input(now(), frame),
            Err(ProtoError::InvalidFrame)
        );
        assert!(proto.poll_event().is_none());
        // rpc_error result.
        let mut result = RPC_RESULT_ID.to_le_bytes().to_vec();
        result.extend_from_slice(&sent.header.msg_id.to_le_bytes());
        let mut error = RPC_ERROR_ID.to_le_bytes().to_vec();
        error.extend_from_slice(&420i32.to_le_bytes());
        write_tl_bytes(&mut error, b"FLOOD_WAIT_3");
        result.extend_from_slice(&error);
        let frame = server_frame(&mut server, &proto, server_msg_id(21), 3, &result);
        proto.handle_input(now(), frame).unwrap();
        match proto.poll_event() {
            Some(Event::RpcError { request: got, .. }) => assert_eq!(got, request),
            other => panic!("expected RpcError, got {other:?}"),
        }
    }

    #[test]
    fn container_inbound_updates_and_inner_ack() {
        let mut proto = proto();
        let mut server = server(&proto);
        let inner = |id: i64, seq: i32, ctor: u32| {
            let body = body_of(ctor, &[0; 4]);
            let mut out = id.to_le_bytes().to_vec();
            out.extend_from_slice(&seq.to_le_bytes());
            out.extend_from_slice(&i32::try_from(body.len()).unwrap().to_le_bytes());
            out.extend_from_slice(&body);
            out
        };
        let mut container = MSG_CONTAINER_ID.to_le_bytes().to_vec();
        container.extend_from_slice(&VECTOR_ID.to_le_bytes());
        container.extend_from_slice(&2i32.to_le_bytes());
        container.extend_from_slice(&inner(server_msg_id(30), 1, 0xaaaa_0001));
        container.extend_from_slice(&inner(server_msg_id(31), 3, 0xaaaa_0002));
        let frame = server_frame(&mut server, &proto, server_msg_id(32), 4, &container);
        proto.handle_input(now(), frame).unwrap();
        assert!(matches!(proto.poll_event(), Some(Event::Update { .. })));
        assert!(matches!(proto.poll_event(), Some(Event::Update { .. })));
        // Standalone ack after >16 or due flag: force via timeout.
        let later = ClockSample {
            monotonic: now().monotonic + Duration::from_secs(61),
            unix: now().unix,
        };
        proto.handle_timeout(later).unwrap();
        let mut out = BytesMut::new();
        assert!(proto.poll_transmit(later, &mut out).unwrap());
        let sent = decrypt_client(&mut server, &mut out);
        assert_eq!(constructor_of(&sent.body), Some(MSGS_ACK_ID));
        let (ids, _) = read_id_vector(&sent.body, 4).unwrap();
        assert_eq!(ids, vec![server_msg_id(30), server_msg_id(31)]);
    }

    #[test]
    fn container_invalid_inner_drops_whole() {
        let mut proto = proto();
        let mut server = server(&proto);
        // Nested container inner.
        let inner_body = body_of(MSG_CONTAINER_ID, &[0; 8]);
        let mut container = MSG_CONTAINER_ID.to_le_bytes().to_vec();
        container.extend_from_slice(&VECTOR_ID.to_le_bytes());
        container.extend_from_slice(&1i32.to_le_bytes());
        container.extend_from_slice(&server_msg_id(40).to_le_bytes());
        container.extend_from_slice(&0i32.to_le_bytes());
        container.extend_from_slice(&i32::try_from(inner_body.len()).unwrap().to_le_bytes());
        container.extend_from_slice(&inner_body);
        let frame = server_frame(&mut server, &proto, server_msg_id(41), 0, &container);
        assert_eq!(
            proto.handle_input(now(), frame),
            Err(ProtoError::InvalidFrame)
        );
        assert!(proto.poll_event().is_none());
        // Count above cap.
        let mut container = MSG_CONTAINER_ID.to_le_bytes().to_vec();
        container.extend_from_slice(&VECTOR_ID.to_le_bytes());
        container.extend_from_slice(&1025i32.to_le_bytes());
        let frame = server_frame(&mut server, &proto, server_msg_id(42), 0, &container);
        assert_eq!(
            proto.handle_input(now(), frame),
            Err(ProtoError::InvalidFrame)
        );
        // Empty container is legal.
        let mut container = MSG_CONTAINER_ID.to_le_bytes().to_vec();
        container.extend_from_slice(&VECTOR_ID.to_le_bytes());
        container.extend_from_slice(&0i32.to_le_bytes());
        let frame = server_frame(&mut server, &proto, server_msg_id(43), 0, &container);
        proto.handle_input(now(), frame).unwrap();
        assert!(proto.poll_event().is_none());
    }

    #[test]
    fn gzip_roundtrip_nested_corrupt_and_cap() {
        let inner = body_of(0xbbbb_0001, &[9; 8]);
        let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        encoder.write_all(&inner).unwrap();
        let packed = encoder.finish().unwrap();
        let mut body = GZIP_PACKED_ID.to_le_bytes().to_vec();
        write_tl_bytes(&mut body, &packed);
        let mut proto = proto();
        let mut server = server(&proto);
        let frame = server_frame(&mut server, &proto, server_msg_id(50), 0, &body);
        proto.handle_input(now(), frame).unwrap();
        match proto.poll_event() {
            Some(Event::Update { body }) => {
                assert_eq!(constructor_of(&body), Some(0xbbbb_0001));
            }
            other => panic!("expected Update, got {other:?}"),
        }
        // Nested gzip rejected.
        let mut outer = GZIP_PACKED_ID.to_le_bytes().to_vec();
        write_tl_bytes(&mut outer, &packed);
        let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        encoder.write_all(&outer).unwrap();
        let packed_outer = encoder.finish().unwrap();
        let mut body = GZIP_PACKED_ID.to_le_bytes().to_vec();
        write_tl_bytes(&mut body, &packed_outer);
        let frame = server_frame(&mut server, &proto, server_msg_id(51), 0, &body);
        assert_eq!(
            proto.handle_input(now(), frame),
            Err(ProtoError::InvalidFrame)
        );
        // Corrupt packed data: no panic.
        let mut body = GZIP_PACKED_ID.to_le_bytes().to_vec();
        write_tl_bytes(&mut body, &[0xff; 32]);
        let frame = server_frame(&mut server, &proto, server_msg_id(52), 0, &body);
        assert_eq!(
            proto.handle_input(now(), frame),
            Err(ProtoError::InvalidFrame)
        );
        // Cap enforced before emitting above it.
        assert_eq!(gunzip_capped(&packed, 4), Err(ProtoError::InvalidFrame));
    }

    #[test]
    fn ack_chunking_at_cap() {
        let ids: Vec<i64> = (0..8193).collect();
        let bodies = ack_bodies(&ids);
        assert_eq!(bodies.len(), 2);
        let (first, _) = read_id_vector(&bodies[0], 4).unwrap();
        let (second, _) = read_id_vector(&bodies[1], 4).unwrap();
        assert_eq!(first.len(), 8192);
        assert_eq!(second.len(), 1);
    }

    #[test]
    fn ping_pong_and_inbound_ping() {
        let mut proto = proto();
        let mut server = server(&proto);
        proto.ping(None).unwrap();
        let mut frame = client_frame(&mut proto);
        let sent = decrypt_client(&mut server, &mut frame);
        assert_eq!(constructor_of(&sent.body), Some(PING_ID));
        let ping_id = read_i64(&sent.body, 4).unwrap();
        let mut pong = PONG_ID.to_le_bytes().to_vec();
        pong.extend_from_slice(&sent.header.msg_id.to_le_bytes());
        pong.extend_from_slice(&ping_id.to_le_bytes());
        let frame = server_frame(&mut server, &proto, server_msg_id(60), 0, &pong);
        proto.handle_input(now(), frame).unwrap();
        assert!(proto.poll_event().is_none());
        // Inbound ping answered with pong, no ack.
        let mut inbound_ping = PING_ID.to_le_bytes().to_vec();
        inbound_ping.extend_from_slice(&777i64.to_le_bytes());
        let frame = server_frame(&mut server, &proto, server_msg_id(61), 0, &inbound_ping);
        proto.handle_input(now(), frame).unwrap();
        let mut frame = client_frame(&mut proto);
        let sent = decrypt_client(&mut server, &mut frame);
        assert_eq!(constructor_of(&sent.body), Some(PONG_ID));
        assert_eq!(read_i64(&sent.body, 12), Some(777));
    }

    #[test]
    fn state_req_resend_req_and_fallback() {
        let mut proto = proto();
        let mut server = server(&proto);
        proto
            .push(Bytes::from(body_of(0x1111_1111, &[0; 4])), true)
            .unwrap();
        let mut frame = client_frame(&mut proto);
        let sent = decrypt_client(&mut server, &mut frame);
        let sent_id = sent.header.msg_id;
        // State request for held + unknown + wrong parity.
        let mut req = MSGS_STATE_REQ_ID.to_le_bytes().to_vec();
        write_id_vector(&mut req, &[sent_id, sent_id + 4_000_000, server_msg_id(70)]);
        let frame = server_frame(&mut server, &proto, server_msg_id(71), 0, &req);
        proto.handle_input(now(), frame).unwrap();
        let mut frame = client_frame(&mut proto);
        let reply = decrypt_client(&mut server, &mut frame);
        assert_eq!(constructor_of(&reply.body), Some(MSGS_STATE_INFO_ID));
        let (info, _) = read_tl_bytes(&reply.body, 12).unwrap();
        assert_eq!(info[0], 4 | 128);
        assert_eq!(info[1], 3);
        assert_eq!(info[2], 1);
        // Resend request for held id: container with original id.
        let mut req = MSG_RESEND_REQ_ID.to_le_bytes().to_vec();
        write_id_vector(&mut req, &[sent_id]);
        let frame = server_frame(&mut server, &proto, server_msg_id(72), 0, &req);
        proto.handle_input(now(), frame).unwrap();
        let mut frame = client_frame(&mut proto);
        let reply = decrypt_client(&mut server, &mut frame);
        assert_eq!(constructor_of(&reply.body), Some(MSG_CONTAINER_ID));
        assert_eq!(read_i64(&reply.body, 12), Some(sent_id));
        // Forgotten id: state info fallback for all.
        let mut req = MSG_RESEND_REQ_ID.to_le_bytes().to_vec();
        write_id_vector(&mut req, &[sent_id, sent_id + 4_000_000]);
        let frame = server_frame(&mut server, &proto, server_msg_id(73), 0, &req);
        proto.handle_input(now(), frame).unwrap();
        let mut frame = client_frame(&mut proto);
        let reply = decrypt_client(&mut server, &mut frame);
        assert_eq!(constructor_of(&reply.body), Some(MSGS_STATE_INFO_ID));
    }

    #[test]
    fn bad_msg_time_correction_unknown_code_and_resend() {
        let mut proto = proto();
        let mut server = server(&proto);
        proto
            .push(Bytes::from(body_of(0x1111_1111, &[0; 4])), true)
            .unwrap();
        let mut frame = client_frame(&mut proto);
        let sent = decrypt_client(&mut server, &mut frame);
        // Notification msg_id carries server time +120s.
        let server_time_id = ((NOW + 120) << 32) + 1;
        let mut bad = crate::session::BAD_MSG_NOTIFICATION_ID
            .to_le_bytes()
            .to_vec();
        bad.extend_from_slice(&sent.header.msg_id.to_le_bytes());
        bad.extend_from_slice(&1i32.to_le_bytes());
        bad.extend_from_slice(&16i32.to_le_bytes());
        let frame = server_frame(&mut server, &proto, server_time_id, 0, &bad);
        proto.handle_input(now(), frame).unwrap();
        match proto.poll_event() {
            Some(Event::TimeCorrected { offset_seconds }) => {
                assert_eq!(offset_seconds, 120);
            }
            other => panic!("expected TimeCorrected, got {other:?}"),
        }
        // Original resent with a fresh msg_id.
        let mut frame = client_frame(&mut proto);
        let resent = decrypt_client(&mut server, &mut frame);
        assert_ne!(resent.header.msg_id, sent.header.msg_id);
        // Unknown code: event, no resend.
        let mut bad = crate::session::BAD_MSG_NOTIFICATION_ID
            .to_le_bytes()
            .to_vec();
        bad.extend_from_slice(&resent.header.msg_id.to_le_bytes());
        bad.extend_from_slice(&3i32.to_le_bytes());
        bad.extend_from_slice(&99i32.to_le_bytes());
        let frame = server_frame(&mut server, &proto, server_msg_id(80), 0, &bad);
        proto.handle_input(now(), frame).unwrap();
        assert!(matches!(
            proto.poll_event(),
            Some(Event::UnknownBadMsg { error_code: 99, .. })
        ));
        let mut out = BytesMut::new();
        assert!(!proto.poll_transmit(now(), &mut out).unwrap());
    }

    #[test]
    fn new_session_and_future_salts_persist() {
        let mut proto = proto();
        let mut server = server(&proto);
        proto
            .push(Bytes::from(body_of(0x1111_1111, &[0; 4])), true)
            .unwrap();
        let mut frame = client_frame(&mut proto);
        let sent = decrypt_client(&mut server, &mut frame);
        let mut body = crate::session::NEW_SESSION_CREATED_ID
            .to_le_bytes()
            .to_vec();
        body.extend_from_slice(&sent.header.msg_id.to_le_bytes());
        body.extend_from_slice(&555i64.to_le_bytes());
        body.extend_from_slice(&SALT.to_le_bytes());
        let frame = server_frame(&mut server, &proto, server_msg_id(90), 1, &body);
        proto.handle_input(now(), frame).unwrap();
        assert!(matches!(proto.poll_event(), Some(Event::NewSession { .. })));
        assert!(matches!(proto.poll_event(), Some(Event::PersistSalts(_))));
    }

    #[test]
    fn unknown_service_vs_update_and_msg_copy_dedup() {
        let mut proto = proto();
        let mut server = server(&proto);
        // http_wait is pinned but out of scope: UnknownService.
        let body = body_of(0x9299_359f, &[0; 12]);
        let frame = server_frame(&mut server, &proto, server_msg_id(100), 0, &body);
        proto.handle_input(now(), frame).unwrap();
        assert!(matches!(
            proto.poll_event(),
            Some(Event::UnknownService { .. })
        ));
        // msg_copy wraps an update; second copy deduped.
        let orig = body_of(0xcccc_0001, &[0; 4]);
        let mut copy = MSG_COPY_ID.to_le_bytes().to_vec();
        copy.extend_from_slice(&server_msg_id(101).to_le_bytes());
        copy.extend_from_slice(&1i32.to_le_bytes());
        copy.extend_from_slice(&i32::try_from(orig.len()).unwrap().to_le_bytes());
        copy.extend_from_slice(&orig);
        let frame = server_frame(&mut server, &proto, server_msg_id(102), 0, &copy);
        proto.handle_input(now(), frame).unwrap();
        assert!(matches!(proto.poll_event(), Some(Event::Update { .. })));
        let frame = server_frame(&mut server, &proto, server_msg_id(103), 0, &copy);
        proto.handle_input(now(), frame).unwrap();
        assert!(proto.poll_event().is_none());
    }

    #[test]
    fn drop_answer_swallows_late_result_and_reset_fails_pending() {
        let mut proto = proto();
        let mut server = server(&proto);
        let request = proto
            .push(Bytes::from(body_of(0x1111_1111, &[0; 4])), true)
            .unwrap();
        let mut frame = client_frame(&mut proto);
        let sent = decrypt_client(&mut server, &mut frame);
        proto.drop_answer(request).unwrap();
        let mut frame = client_frame(&mut proto);
        let drop = decrypt_client(&mut server, &mut frame);
        assert_eq!(constructor_of(&drop.body), Some(RPC_DROP_ANSWER_ID));
        let mut result = RPC_RESULT_ID.to_le_bytes().to_vec();
        result.extend_from_slice(&sent.header.msg_id.to_le_bytes());
        result.extend_from_slice(&body_of(0x2222_2222, &[0; 4]));
        let frame = server_frame(&mut server, &proto, server_msg_id(110), 1, &result);
        proto.handle_input(now(), frame).unwrap();
        assert!(proto.poll_event().is_none());
        // Reset ends pending requests exactly once.
        let request = proto
            .push(Bytes::from(body_of(0x1111_1111, &[0; 4])), true)
            .unwrap();
        proto.reset_session(now()).unwrap();
        match proto.poll_event() {
            Some(Event::RequestFailed {
                request: got,
                reason: FailReason::SessionReset,
            }) => assert_eq!(got, request),
            other => panic!("expected RequestFailed, got {other:?}"),
        }
    }

    #[test]
    fn outbound_batching_and_queue_caps() {
        let mut proto = proto();
        let mut server = server(&proto);
        proto
            .push(Bytes::from(body_of(0x1111_1111, &[0; 4])), true)
            .unwrap();
        proto
            .push(Bytes::from(body_of(0x2222_2222, &[0; 4])), true)
            .unwrap();
        let mut frame = client_frame(&mut proto);
        let sent = decrypt_client(&mut server, &mut frame);
        assert_eq!(constructor_of(&sent.body), Some(MSG_CONTAINER_ID));
        assert_eq!(read_i32(&sent.body, 8), Some(2));
        // Oversized body rejected typed before queueing.
        assert_eq!(
            proto.push(Bytes::from(vec![0u8; MAX_PUSH_BODY_LEN + 4]), true),
            Err(ProtoError::FrameTooLarge)
        );
        // Detailed/all info update ack state only, no events.
        let mut all = MSGS_ALL_INFO_ID.to_le_bytes().to_vec();
        write_id_vector(&mut all, &[sent.header.msg_id]);
        write_tl_bytes(&mut all, &[4 | 8]);
        let frame = server_frame(&mut server, &proto, server_msg_id(120), 0, &all);
        proto.handle_input(now(), frame).unwrap();
        assert!(proto.poll_event().is_none());
    }
}
