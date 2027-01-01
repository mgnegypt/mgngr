//! Task 025: service messages and the `Proto` state machine.
//!
//! Implements the task 022 contract (`docs/DECISIONS.md`) and the
//! service behaviour contract in `docs/research/005.md` on top of
//! [`crate::encryption::FrameCipher`] (task 023) and
//! [`crate::session`] counters/salts (task 024). Sans-IO: time and
//! entropy enter from outside, one encrypted frame per
//! `poll_transmit`, no timer ever delays a user request to batch it
//! (a container takes only what is already queued).

use std::collections::VecDeque;
use std::fmt;
use std::io::Read;
use std::time::{Duration, Instant};

use bytes::{Bytes, BytesMut};

use crate::encryption::{Direction, FrameCipher, PlaintextHeader};
use crate::session::{FutureSalt, SaltStore, SentMessage, SessionCounters};
use crate::{AuthKeyMaterial, ClockSample, Entropy, ProtoError};

/// `msg_container#73f1f8dc` (pinned `schema/mtproto.tl`).
pub const MSG_CONTAINER_ID: u32 = 0x73f1_f8dc;
/// `msg_copy#e06046b2`.
pub const MSG_COPY_ID: u32 = 0xe060_46b2;
/// `gzip_packed#3072cfa1`.
pub const GZIP_PACKED_ID: u32 = 0x3072_cfa1;
/// `rpc_result#f35c6d01`.
pub const RPC_RESULT_ID: u32 = 0xf35c_6d01;
/// `rpc_error#2144ca19`.
pub const RPC_ERROR_ID: u32 = 0x2144_ca19;
/// `rpc_drop_answer#58e4a740`.
pub const RPC_DROP_ANSWER_ID: u32 = 0x58e4_a740;
/// `rpc_answer_unknown#5e2ad36e`.
pub const RPC_ANSWER_UNKNOWN_ID: u32 = 0x5e2a_d36e;
/// `rpc_answer_dropped_running#cd78e586`.
pub const RPC_ANSWER_DROPPED_RUNNING_ID: u32 = 0xcd78_e586;
/// `rpc_answer_dropped#a43ad8b7`.
pub const RPC_ANSWER_DROPPED_ID: u32 = 0xa43a_d8b7;
/// `pong#347773c5`.
pub const PONG_ID: u32 = 0x3477_73c5;
/// `ping#7abe77ec`.
pub const PING_ID: u32 = 0x7abe_77ec;
/// `ping_delay_disconnect#f3427b8c`.
pub const PING_DELAY_DISCONNECT_ID: u32 = 0xf342_7b8c;
/// `destroy_session#e7512126`.
pub const DESTROY_SESSION_ID: u32 = 0xe751_2126;
/// `destroy_session_ok#e22045fc`.
pub const DESTROY_SESSION_OK_ID: u32 = 0xe220_45fc;
/// `destroy_session_none#62d350c9`.
pub const DESTROY_SESSION_NONE_ID: u32 = 0x62d3_50c9;
/// `destroy_auth_key#d1435160`.
pub const DESTROY_AUTH_KEY_ID: u32 = 0xd143_5160;
/// `msgs_ack#62d6b459`.
pub const MSGS_ACK_ID: u32 = 0x62d6_b459;
/// `msg_resend_req#7d861a08`.
pub const MSG_RESEND_REQ_ID: u32 = 0x7d86_1a08;
/// `msgs_state_req#da69fb52`.
pub const MSGS_STATE_REQ_ID: u32 = 0xda69_fb52;
/// `msgs_state_info#04deb57d`.
pub const MSGS_STATE_INFO_ID: u32 = 0x04de_b57d;
/// `msgs_all_info#8cc0d131`.
pub const MSGS_ALL_INFO_ID: u32 = 0x8cc0_d131;
/// `msg_detailed_info#276d3ec6`.
pub const MSG_DETAILED_INFO_ID: u32 = 0x276d_3ec6;
/// `msg_new_detailed_info#809db6df`.
pub const MSG_NEW_DETAILED_INFO_ID: u32 = 0x809d_b6df;
/// TL vector constructor.
const VECTOR_ID: u32 = 0x1cb5_c415;

/// Container cap (research 005: at most 1024 inner messages).
pub const MAX_CONTAINER_MESSAGES: usize = 1024;
/// Ids per ack/state/resend constructor (research 005).
pub const MAX_IDS_PER_MESSAGE: usize = 8192;
/// gzip unpack cap, one layer (task 022 contract table).
pub const MAX_GZIP_UNPACKED: usize = 64 * 1024 * 1024;
/// Outbound queue caps (task 022 contract table).
pub const MAX_QUEUED_MESSAGES: usize = 1024;
/// Outbound queue byte cap (task 022 contract table).
pub const MAX_QUEUED_BYTES: usize = 16 * 1024 * 1024;
/// Event queue caps (task 022 contract table).
pub const MAX_QUEUED_EVENTS: usize = 1024;
/// Event queue byte cap (task 022 contract table).
pub const MAX_QUEUED_EVENT_BYTES: usize = 32 * 1024 * 1024;
/// Single `push` body cap (task 022 contract table).
pub const MAX_PUSH_BODY: usize = 16 * 1024 * 1024;
/// Standalone ack above this many unacked ids (research 005).
pub const ACK_STANDALONE_ABOVE: usize = 16;
/// Standalone ack deadline from the oldest unacked id (task 022).
pub const ACK_DEADLINE: Duration = Duration::from_secs(60);

/// Stable request handle across resends; never reused.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RequestId(u64);

impl RequestId {
    /// Numeric value, for logs and correlation only.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}

/// Why a request ended without a result (task 022).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FailReason {
    /// Evicted from bounded outbound retention.
    Evicted,
    /// A `bad_msg` resend could not be prepared.
    ResendImpossible,
    /// The session was reset.
    SessionReset,
}

/// Events for the engine; fields fixed by the task 022 contract.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    /// Matched `rpc_result` body (inner object bytes).
    RpcResult {
        /// Request this answers.
        request: RequestId,
        /// Inner result object bytes.
        body: Bytes,
    },
    /// Matched `rpc_error` body.
    RpcError {
        /// Request this answers.
        request: RequestId,
        /// `rpc_error` object bytes.
        body: Bytes,
    },
    /// Any non-service constructor, for the engine/TL layer.
    Update {
        /// Whole body bytes.
        body: Bytes,
    },
    /// Verified `new_session_created` (salt adopted internally).
    NewSession {
        /// First `msg_id` of this session.
        first_msg_id: i64,
        /// Server unique id.
        unique_id: i64,
    },
    /// Salts to persist with the `auth_key`; never dropped.
    PersistSalts(Vec<FutureSalt>),
    /// Pinned service constructor not implemented here.
    UnknownService {
        /// Its constructor id.
        constructor_id: u32,
    },
    /// Future unknown `bad_msg_notification` code.
    UnknownBadMsg {
        /// Message the notification names.
        bad_msg_id: i64,
        /// Unknown error code.
        error_code: i32,
    },
    /// Verified time correction (server minus local, seconds).
    TimeCorrected {
        /// New offset in seconds.
        offset_seconds: i64,
    },
    /// A request ended without a result, exactly once.
    RequestFailed {
        /// The ended request.
        request: RequestId,
        /// Why it ended.
        reason: FailReason,
    },
}

impl Event {
    fn body_len(&self) -> usize {
        match self {
            Self::RpcResult { body, .. } | Self::RpcError { body, .. } | Self::Update { body } => {
                body.len()
            }
            // PersistSalts is exempt from the byte cap (task 022).
            _ => 0,
        }
    }
}

struct Queued {
    request: Option<RequestId>,
    body: Bytes,
    content_related: bool,
}

struct Pending {
    request: RequestId,
    msg_id: Option<i64>,
    cancelled: bool,
    ping_id: Option<i64>,
}

/// The sans-IO `MTProto` state machine (task 022 interface).
pub struct Proto<R: Entropy> {
    material: AuthKeyMaterial,
    cipher: FrameCipher,
    session_id: i64,
    salts: SaltStore,
    counters: SessionCounters,
    rng: R,
    queue: VecDeque<Queued>,
    queue_bytes: usize,
    service_out: VecDeque<Bytes>,
    pending: Vec<Pending>,
    next_request: u64,
    events: VecDeque<Event>,
    event_bytes: usize,
    acks: Vec<i64>,
    ack_since: Option<Instant>,
    acked_sent: Vec<i64>,
    answered_sent: Vec<i64>,
    ping_deadline: Option<Instant>,
    last_now: Option<ClockSample>,
}

impl<R: Entropy> fmt::Debug for Proto<R> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Proto")
            .field("session_id", &self.session_id)
            .field("queued", &self.queue.len())
            .field("pending", &self.pending.len())
            .field("events", &self.events.len())
            .field("acks", &self.acks.len())
            .finish_non_exhaustive()
    }
}

fn read_u32(buf: &[u8], at: usize) -> Option<u32> {
    buf.get(at..at + 4)
        .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}
fn read_i32(buf: &[u8], at: usize) -> Option<i32> {
    read_u32(buf, at).map(|v| i32::from_le_bytes(v.to_le_bytes()))
}
fn read_i64(buf: &[u8], at: usize) -> Option<i64> {
    buf.get(at..at + 8)
        .map(|b| i64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]]))
}
fn constructor(body: &[u8]) -> Option<u32> {
    read_u32(body, 0)
}

/// Parse a TL `bytes` field at `at`; returns (value, next offset).
fn read_tl_bytes(buf: &[u8], at: usize) -> Result<(&[u8], usize), ProtoError> {
    let first = *buf.get(at).ok_or(ProtoError::InvalidFrame)?;
    let (len, header) = if first == 254 {
        let b = buf.get(at + 1..at + 4).ok_or(ProtoError::InvalidFrame)?;
        (
            usize::from(b[0]) | usize::from(b[1]) << 8 | usize::from(b[2]) << 16,
            4,
        )
    } else {
        (usize::from(first), 1)
    };
    let start = at + header;
    let end = start.checked_add(len).ok_or(ProtoError::InvalidFrame)?;
    let value = buf.get(start..end).ok_or(ProtoError::InvalidFrame)?;
    let total = header + len;
    let padded = total.div_ceil(4) * 4;
    if at + padded > buf.len() {
        return Err(ProtoError::InvalidFrame);
    }
    Ok((value, at + padded))
}

fn write_tl_bytes(out: &mut Vec<u8>, value: &[u8]) {
    if value.len() < 254 {
        out.push(u8::try_from(value.len()).unwrap_or(0));
    } else {
        out.push(254);
        let len = value.len();
        out.push(u8::try_from(len & 0xff).unwrap_or(0));
        out.push(u8::try_from((len >> 8) & 0xff).unwrap_or(0));
        out.push(u8::try_from((len >> 16) & 0xff).unwrap_or(0));
    }
    out.extend_from_slice(value);
    while out.len() % 4 != 0 {
        out.push(0);
    }
}

/// Parse `Vector<long>` exactly to the end of `body` after the
/// constructor at offset 4, capped before allocation.
fn parse_id_vector(body: &[u8]) -> Result<Vec<i64>, ProtoError> {
    if read_u32(body, 4) != Some(VECTOR_ID) {
        return Err(ProtoError::InvalidFrame);
    }
    let count = usize::try_from(read_i32(body, 8).ok_or(ProtoError::InvalidFrame)?)
        .map_err(|_| ProtoError::InvalidFrame)?;
    if count > MAX_IDS_PER_MESSAGE || body.len() != 12 + count * 8 {
        return Err(ProtoError::InvalidFrame);
    }
    let mut ids = Vec::with_capacity(count);
    for i in 0..count {
        ids.push(read_i64(body, 12 + i * 8).ok_or(ProtoError::InvalidFrame)?);
    }
    Ok(ids)
}

fn write_id_vector(out: &mut Vec<u8>, ids: &[i64]) {
    out.extend_from_slice(&VECTOR_ID.to_le_bytes());
    out.extend_from_slice(&i32::try_from(ids.len()).unwrap_or(0).to_le_bytes());
    for id in ids {
        out.extend_from_slice(&id.to_le_bytes());
    }
}

/// Build a `msgs_ack` body for at most [`MAX_IDS_PER_MESSAGE`] ids.
#[must_use]
pub fn build_msgs_ack(ids: &[i64]) -> Bytes {
    let mut out = Vec::with_capacity(12 + ids.len() * 8);
    out.extend_from_slice(&MSGS_ACK_ID.to_le_bytes());
    write_id_vector(&mut out, ids);
    Bytes::from(out)
}

/// Unpack one `gzip_packed` layer with a streaming cap: stops
/// before producing more than [`MAX_GZIP_UNPACKED`] bytes, and a
/// nested `gzip_packed` in the output is rejected, never recursed.
///
/// # Errors
/// [`ProtoError::InvalidFrame`] on malformed, nested, oversized,
/// or trailing data.
pub fn unpack_gzip(body: &[u8]) -> Result<Bytes, ProtoError> {
    if constructor(body) != Some(GZIP_PACKED_ID) {
        return Err(ProtoError::InvalidFrame);
    }
    let (packed, next) = read_tl_bytes(body, 4)?;
    if next != body.len() {
        return Err(ProtoError::InvalidFrame);
    }
    let decoder = flate2::read::GzDecoder::new(packed);
    let mut out = Vec::new();
    decoder
        .take(u64::try_from(MAX_GZIP_UNPACKED + 1).unwrap_or(u64::MAX))
        .read_to_end(&mut out)
        .map_err(|_| ProtoError::InvalidFrame)?;
    if out.len() > MAX_GZIP_UNPACKED || constructor(&out) == Some(GZIP_PACKED_ID) {
        return Err(ProtoError::InvalidFrame);
    }
    if out.len() < 4 || out.len() % 4 != 0 {
        return Err(ProtoError::InvalidFrame);
    }
    Ok(Bytes::from(out))
}

/// One validated inner message of a container / `msg_copy`.
struct Inner {
    msg_id: i64,
    seq_no: i32,
    body: Bytes,
}

/// Parse and validate a container body whole: count cap, no
/// nesting, inner ids odd, strictly below the container id,
/// unique inside, `bytes` exact with no remainder, `seq_no` parity
/// consistent with mandatory content-related rules, container
/// `seq_no` at least every inner `seq_no`. Time window and dedup
/// against session memory are the caller's checks.
fn parse_container(
    body: &[u8],
    container_msg_id: i64,
    container_seq_no: i32,
) -> Result<Vec<Inner>, ProtoError> {
    if constructor(body) != Some(MSG_CONTAINER_ID) || read_u32(body, 4) != Some(VECTOR_ID) {
        return Err(ProtoError::InvalidFrame);
    }
    let count = usize::try_from(read_i32(body, 8).ok_or(ProtoError::InvalidFrame)?)
        .map_err(|_| ProtoError::InvalidFrame)?;
    if count > MAX_CONTAINER_MESSAGES {
        return Err(ProtoError::InvalidFrame);
    }
    let mut at = 12usize;
    let mut inners = Vec::with_capacity(count);
    for _ in 0..count {
        let msg_id = read_i64(body, at).ok_or(ProtoError::InvalidFrame)?;
        let seq_no = read_i32(body, at + 8).ok_or(ProtoError::InvalidFrame)?;
        let len = usize::try_from(read_i32(body, at + 12).ok_or(ProtoError::InvalidFrame)?)
            .map_err(|_| ProtoError::InvalidFrame)?;
        let start = at + 16;
        let end = start.checked_add(len).ok_or(ProtoError::InvalidFrame)?;
        let inner_body = body.get(start..end).ok_or(ProtoError::InvalidFrame)?;
        if msg_id % 2 == 0
            || msg_id >= container_msg_id
            || len < 4
            || len % 4 != 0
            || seq_no < 0
            || seq_no > container_seq_no
            || inners.iter().any(|held: &Inner| held.msg_id == msg_id)
            || constructor(inner_body) == Some(MSG_CONTAINER_ID)
        {
            return Err(ProtoError::InvalidFrame);
        }
        check_seq_parity(seq_no, constructor(inner_body))?;
        inners.push(Inner {
            msg_id,
            seq_no,
            body: Bytes::copy_from_slice(inner_body),
        });
        at = end;
    }
    if at != body.len() {
        return Err(ProtoError::InvalidFrame);
    }
    Ok(inners)
}

/// Mandatory `seq_no` parity: ack/container/copy/gzip never
/// content-related (even); everything else may be either, so only
/// the never-list is enforced inbound.
fn check_seq_parity(seq_no: i32, id: Option<u32>) -> Result<(), ProtoError> {
    let never = matches!(
        id,
        Some(MSGS_ACK_ID | MSG_CONTAINER_ID | MSG_COPY_ID | GZIP_PACKED_ID)
    );
    if never && seq_no % 2 != 0 {
        return Err(ProtoError::InvalidFrame);
    }
    Ok(())
}

impl<R: Entropy> Proto<R> {
    /// Build from handshake material and restored salts. A fresh
    /// random `session_id` is drawn from `rng`.
    ///
    /// # Errors
    /// [`ProtoError::Entropy`] if the draw fails;
    /// [`ProtoError::InvalidFrame`] on invalid restored salts.
    pub fn new(
        material: AuthKeyMaterial,
        salts: Vec<FutureSalt>,
        now: ClockSample,
        mut rng: R,
    ) -> Result<Self, ProtoError> {
        let mut raw = [0u8; 8];
        rng.try_fill(&mut raw)?;
        let session_id = i64::from_le_bytes(raw);
        let cipher = FrameCipher::new(*material.auth_key(), session_id)?;
        let salts = SaltStore::new(material.server_salt(), salts)?;
        let counters = SessionCounters::new(material.server_time_offset_seconds());
        Ok(Self {
            material,
            cipher,
            session_id,
            salts,
            counters,
            rng,
            queue: VecDeque::new(),
            queue_bytes: 0,
            service_out: VecDeque::new(),
            pending: Vec::new(),
            next_request: 1,
            events: VecDeque::new(),
            event_bytes: 0,
            acks: Vec::new(),
            ack_since: None,
            acked_sent: Vec::new(),
            answered_sent: Vec::new(),
            ping_deadline: None,
            last_now: Some(now),
        })
    }

    fn alloc_request(&mut self) -> RequestId {
        let id = RequestId(self.next_request);
        self.next_request = self.next_request.saturating_add(1);
        id
    }

    /// Queue one outbound body. Bodies are never interpreted as
    /// service messages (task 022).
    ///
    /// # Errors
    /// [`ProtoError::FrameTooLarge`] above the body cap;
    /// [`ProtoError::QueueFull`] at the queue caps.
    pub fn push(&mut self, body: Bytes, content_related: bool) -> Result<RequestId, ProtoError> {
        if body.len() > MAX_PUSH_BODY {
            return Err(ProtoError::FrameTooLarge);
        }
        if self.queue.len() >= MAX_QUEUED_MESSAGES
            || self.queue_bytes + body.len() > MAX_QUEUED_BYTES
        {
            return Err(ProtoError::QueueFull);
        }
        let request = self.alloc_request();
        self.queue_bytes += body.len();
        self.queue.push_back(Queued {
            request: Some(request),
            body,
            content_related,
        });
        self.pending.push(Pending {
            request,
            msg_id: None,
            cancelled: false,
            ping_id: None,
        });
        Ok(request)
    }

    fn queue_service(
        &mut self,
        body: Bytes,
        content_related: bool,
    ) -> Result<RequestId, ProtoError> {
        if self.queue.len() >= MAX_QUEUED_MESSAGES
            || self.queue_bytes + body.len() > MAX_QUEUED_BYTES
        {
            return Err(ProtoError::QueueFull);
        }
        let request = self.alloc_request();
        self.queue_bytes += body.len();
        self.queue.push_back(Queued {
            request: Some(request),
            body,
            content_related,
        });
        self.pending.push(Pending {
            request,
            msg_id: None,
            cancelled: false,
            ping_id: None,
        });
        Ok(request)
    }

    /// Queue `ping`, or `ping_delay_disconnect` when a delay is
    /// given. The disconnect timer belongs to the engine/net;
    /// proto only exposes it through `poll_timeout`.
    ///
    /// # Errors
    /// [`ProtoError::QueueFull`] at the queue caps;
    /// [`ProtoError::Entropy`] if the ping id draw fails.
    pub fn ping(&mut self, disconnect_delay: Option<Duration>) -> Result<RequestId, ProtoError> {
        let mut raw = [0u8; 8];
        self.rng.try_fill(&mut raw)?;
        let ping_id = i64::from_le_bytes(raw);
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
                    self.ping_deadline = Some(now.monotonic + delay);
                }
            }
        }
        let request = self.queue_service(Bytes::from(body), false)?;
        if let Some(held) = self.pending.iter_mut().find(|p| p.request == request) {
            held.ping_id = Some(ping_id);
        }
        Ok(request)
    }

    /// Queue `rpc_drop_answer` and mark the request cancelled:
    /// a late original answer is acked, never delivered.
    ///
    /// # Errors
    /// [`ProtoError::QueueFull`] at the queue caps;
    /// [`ProtoError::InvalidFrame`] for an unknown request.
    pub fn drop_answer(&mut self, request: RequestId) -> Result<(), ProtoError> {
        let Some(held) = self.pending.iter_mut().find(|p| p.request == request) else {
            return Err(ProtoError::InvalidFrame);
        };
        let Some(req_msg_id) = held.msg_id else {
            // Not sent yet: cancelling locally is enough.
            held.cancelled = true;
            return Ok(());
        };
        held.cancelled = true;
        let mut body = Vec::with_capacity(12);
        body.extend_from_slice(&RPC_DROP_ANSWER_ID.to_le_bytes());
        body.extend_from_slice(&req_msg_id.to_le_bytes());
        self.queue_service(Bytes::from(body), true)?;
        Ok(())
    }

    /// Queue `destroy_session` for another session of this key.
    ///
    /// # Errors
    /// [`ProtoError::QueueFull`] at the queue caps.
    pub fn destroy_session(&mut self, session_id: i64) -> Result<RequestId, ProtoError> {
        let mut body = Vec::with_capacity(12);
        body.extend_from_slice(&DESTROY_SESSION_ID.to_le_bytes());
        body.extend_from_slice(&session_id.to_le_bytes());
        self.queue_service(Bytes::from(body), true)
    }

    /// New session: fresh `session_id`, counters/dedup/acks
    /// reset, every pending request ends `SessionReset` before
    /// anything is sent on the new session. Key and salts stay.
    ///
    /// # Errors
    /// [`ProtoError::Entropy`] if the draw fails (state
    /// unchanged).
    pub fn reset_session(&mut self, now: ClockSample) -> Result<(), ProtoError> {
        let mut raw = [0u8; 8];
        self.rng.try_fill(&mut raw)?;
        let session_id = i64::from_le_bytes(raw);
        let cipher = FrameCipher::new(*self.material.auth_key(), session_id)?;
        self.session_id = session_id;
        self.cipher = cipher;
        self.counters = SessionCounters::new(self.counters.time_offset_seconds());
        self.queue.clear();
        self.queue_bytes = 0;
        self.service_out.clear();
        self.acks.clear();
        self.ack_since = None;
        self.acked_sent.clear();
        self.answered_sent.clear();
        self.salts.cancel_fetch();
        let pending = std::mem::take(&mut self.pending);
        for held in pending {
            self.push_event(Event::RequestFailed {
                request: held.request,
                reason: FailReason::SessionReset,
            });
        }
        self.last_now = Some(now);
        Ok(())
    }

    /// Recover the auth key material; the only exit for the key.
    #[must_use]
    pub fn into_auth_key(self) -> AuthKeyMaterial {
        self.material
    }

    /// Next event for the engine, if any.
    pub fn poll_event(&mut self) -> Option<Event> {
        let event = self.events.pop_front()?;
        self.event_bytes = self.event_bytes.saturating_sub(event.body_len());
        Some(event)
    }

    fn push_event(&mut self, event: Event) {
        self.event_bytes += event.body_len();
        self.events.push_back(event);
    }

    /// Earliest deadline: standalone ack, salt fetch, or the
    /// engine-owned ping disconnect timer.
    #[must_use]
    pub fn poll_timeout(&self) -> Option<Instant> {
        let mut best: Option<Instant> = self.ping_deadline;
        if let Some(since) = self.ack_since {
            let at = since + ACK_DEADLINE;
            best = Some(best.map_or(at, |held| held.min(at)));
        }
        if let Some(now) = self.last_now {
            let now_secs = i64::try_from(now.unix.as_secs()).unwrap_or(i64::MAX);
            if let Some(deadline) = self.salts.fetch_deadline(now_secs) {
                let delta = deadline.saturating_sub(now_secs);
                let at =
                    now.monotonic + Duration::from_secs(u64::try_from(delta.max(0)).unwrap_or(0));
                best = Some(best.map_or(at, |held| held.min(at)));
            }
        }
        best
    }

    /// Advance timers at `now`: a due standalone ack or salt
    /// fetch becomes transmittable on the next `poll_transmit`.
    ///
    /// # Errors
    /// Currently infallible; `Result` per the task 022 contract.
    pub fn handle_timeout(&mut self, now: ClockSample) -> Result<(), ProtoError> {
        self.last_now = Some(now);
        Ok(())
    }

    fn now_secs(&self, now: ClockSample) -> i64 {
        let local = i64::try_from(now.unix.as_secs()).unwrap_or(i64::MAX);
        local.saturating_add(self.counters.time_offset_seconds())
    }

    /// Append one encrypted frame to `out` (never cleared).
    /// `Ok(false)` only when nothing is transmittable; a missing
    /// salt for ordinary messages is [`ProtoError::NoValidSalt`],
    /// while the recovery `get_future_salts` still goes out
    /// under the newest expired salt.
    ///
    /// # Errors
    /// [`ProtoError::NoValidSalt`], [`ProtoError::Entropy`]
    /// (nothing appended, no state advanced), or
    /// [`ProtoError::FrameTooLarge`].
    #[allow(clippy::too_many_lines)]
    pub fn poll_transmit(
        &mut self,
        now: ClockSample,
        out: &mut BytesMut,
    ) -> Result<bool, ProtoError> {
        self.last_now = Some(now);
        let now_secs = self.now_secs(now);
        let ack_due = self.acks.len() > ACK_STANDALONE_ABOVE
            || self
                .ack_since
                .is_some_and(|since| now.monotonic >= since + ACK_DEADLINE);
        let fetch_due = self.salts.fetch_due(now_secs);
        if self.queue.is_empty() && self.service_out.is_empty() && !ack_due && !fetch_due {
            // Acks ride the next outbound message; alone they
            // wait for the deadline or the >16 rule.
            return Ok(false);
        }
        let salt = match self.salts.select(now_secs) {
            Some(salt) => salt,
            None => {
                if fetch_due {
                    match self.salts.newest_expired(now_secs) {
                        Some(expired) => expired,
                        None => return Err(ProtoError::NoValidSalt),
                    }
                } else {
                    return Err(ProtoError::NoValidSalt);
                }
            }
        };
        // Draw padding entropy before draining anything: an
        // entropy failure appends nothing and advances no state
        // (task 022). The exact slice is chosen once the body
        // length is known.
        let mut padding_pool = vec![0u8; 1025];
        self.rng.try_fill(&mut padding_pool)?;
        // Collect inners: acks first (chunked at the cap), then
        // service replies, then queued messages, then the salt
        // fetch. Container takes only what is queued right now.
        let mut inners: Vec<Queued> = Vec::new();
        if !self.acks.is_empty() && (ack_due || !self.queue.is_empty() || fetch_due) {
            let take = self.acks.len().min(MAX_IDS_PER_MESSAGE);
            let ids: Vec<i64> = self.acks.drain(..take).collect();
            if self.acks.is_empty() {
                self.ack_since = None;
            }
            inners.push(Queued {
                request: None,
                body: build_msgs_ack(&ids),
                content_related: false,
            });
        }
        while let Some(body) = self.service_out.pop_front() {
            inners.push(Queued {
                request: None,
                body,
                content_related: false,
            });
            if inners.len() >= MAX_CONTAINER_MESSAGES {
                break;
            }
        }
        while inners.len() < MAX_CONTAINER_MESSAGES {
            let Some(queued) = self.queue.pop_front() else {
                break;
            };
            self.queue_bytes -= queued.body.len();
            inners.push(queued);
        }
        if inners.is_empty() && !fetch_due {
            return Ok(false);
        }
        // Allocate ids/seq_nos and build the frame body.
        let mut allocated: Vec<(Option<RequestId>, i64, i32, bool, Bytes)> = Vec::new();
        for queued in inners {
            let msg_id = self.counters.next_msg_id(now.unix)?;
            let seq_no = self.counters.next_seq_no(queued.content_related)?;
            allocated.push((
                queued.request,
                msg_id,
                seq_no,
                queued.content_related,
                queued.body,
            ));
        }
        if fetch_due && allocated.len() < MAX_CONTAINER_MESSAGES {
            let msg_id = self.counters.next_msg_id(now.unix)?;
            let seq_no = self.counters.next_seq_no(true)?;
            let body = self.salts.begin_fetch(msg_id)?;
            allocated.push((None, msg_id, seq_no, true, body));
        }
        let (body, header_msg_id, header_seq_no) = if allocated.len() == 1 {
            let (_, msg_id, seq_no, _, body) = allocated[0].clone_tuple();
            (body, msg_id, seq_no)
        } else {
            let inner_max = allocated.iter().map(|held| held.1).max().unwrap_or(0);
            let container_id = self.counters.next_container_msg_id(now.unix, inner_max)?;
            let container_seq = self.counters.container_seq_no()?;
            let mut body = Vec::new();
            body.extend_from_slice(&MSG_CONTAINER_ID.to_le_bytes());
            body.extend_from_slice(&VECTOR_ID.to_le_bytes());
            body.extend_from_slice(&i32::try_from(allocated.len()).unwrap_or(0).to_le_bytes());
            for (_, msg_id, seq_no, _, inner) in &allocated {
                body.extend_from_slice(&msg_id.to_le_bytes());
                body.extend_from_slice(&seq_no.to_le_bytes());
                body.extend_from_slice(&i32::try_from(inner.len()).unwrap_or(0).to_le_bytes());
                body.extend_from_slice(inner);
            }
            (Bytes::from(body), container_id, container_seq)
        };
        let header = PlaintextHeader {
            salt,
            session_id: self.session_id,
            msg_id: header_msg_id,
            seq_no: header_seq_no,
        };
        let min_padding = (12..=1024)
            .find(|len| (32 + body.len() + len) % 16 == 0)
            .unwrap_or(12);
        let extra_blocks = usize::from(padding_pool[0]) % ((1024 - min_padding) / 16 + 1);
        let padding_len = min_padding + extra_blocks * 16;
        let frame = self.cipher.encrypt_with_padding(
            Direction::ClientToServer,
            header,
            &body,
            &padding_pool[1..=padding_len],
        )?;
        // Commit: retain sent, map pending, fail evicted.
        for (request, msg_id, seq_no, content_related, inner) in allocated {
            if let Some(request) = request
                && let Some(held) = self.pending.iter_mut().find(|p| p.request == request)
            {
                held.msg_id = Some(msg_id);
            }
            let evicted = self.counters.retain_sent(SentMessage {
                msg_id,
                seq_no,
                content_related,
                body: inner,
            });
            for old in evicted {
                if let Some(pos) = self
                    .pending
                    .iter()
                    .position(|p| p.msg_id == Some(old.msg_id))
                {
                    let held = self.pending.remove(pos);
                    self.push_event(Event::RequestFailed {
                        request: held.request,
                        reason: FailReason::Evicted,
                    });
                }
            }
        }
        out.extend_from_slice(&frame);
        Ok(true)
    }

    /// Handle one inbound encrypted frame. Any check failure is
    /// the single non-revealing [`ProtoError::InvalidFrame`] and
    /// the whole frame is dropped with no partial effects;
    /// event-queue overflow is [`ProtoError::QueueFull`] checked
    /// before any state change (task 022 atomicity).
    ///
    /// # Errors
    /// [`ProtoError::FrameTooLarge`] above the frame cap,
    /// [`ProtoError::QueueFull`], else `InvalidFrame`.
    pub fn handle_input(
        &mut self,
        now: ClockSample,
        mut frame: BytesMut,
    ) -> Result<(), ProtoError> {
        self.last_now = Some(now);
        let now_secs = self.now_secs(now);
        let decrypted =
            self.cipher
                .decrypt(Direction::ServerToClient, Some(now_secs), &mut frame)?;
        let header = decrypted.header;
        let body = decrypted.body;
        // Salt gate, with verified-reply exceptions whose own
        // verification (sent id / first id / fetch req id) is the
        // replay protection research 005 requires.
        let id = constructor(&body);
        let salt_exempt = matches!(
            id,
            Some(
                crate::session::BAD_SERVER_SALT_ID
                    | crate::session::NEW_SESSION_CREATED_ID
                    | crate::session::FUTURE_SALTS_ID,
            )
        );
        if !salt_exempt && !self.salts.accepts_inbound(header.salt, now_secs) {
            return Err(ProtoError::InvalidFrame);
        }
        check_seq_parity(header.seq_no, id)?;
        // Expand to inner messages, validating the whole frame
        // before any state change.
        let inners: Vec<Inner> = match id {
            Some(MSG_CONTAINER_ID) => {
                let inners = parse_container(&body, header.msg_id, header.seq_no)?;
                for inner in &inners {
                    let secs = i128::from(inner.msg_id.cast_unsigned() >> 32);
                    if secs > i128::from(now_secs) + 30 || secs < i128::from(now_secs) - 300 {
                        return Err(ProtoError::InvalidFrame);
                    }
                }
                inners
            }
            Some(MSG_COPY_ID) => vec![Self::parse_msg_copy(&body, header.msg_id)?],
            Some(GZIP_PACKED_ID) => vec![Inner {
                msg_id: header.msg_id,
                seq_no: header.seq_no,
                body: unpack_gzip(&body)?,
            }],
            _ => vec![Inner {
                msg_id: header.msg_id,
                seq_no: header.seq_no,
                body,
            }],
        };
        // Worst-case event capacity check before committing.
        let worst_events = inners.len() * 2 + 2;
        let worst_bytes: usize = inners.iter().map(|inner| inner.body.len()).sum();
        if self.events.len() + worst_events > MAX_QUEUED_EVENTS
            || self.event_bytes + worst_bytes > MAX_QUEUED_EVENT_BYTES
        {
            return Err(ProtoError::QueueFull);
        }
        // Pre-validate rpc_result matching so a container with an
        // unknown/duplicate answer drops whole, no partial events.
        let mut claimed: Vec<i64> = Vec::new();
        for inner in &inners {
            if constructor(&inner.body) == Some(RPC_RESULT_ID) {
                let req = read_i64(&inner.body, 4).ok_or(ProtoError::InvalidFrame)?;
                let known = self
                    .pending
                    .iter()
                    .any(|p| p.msg_id == Some(req) && !p.cancelled);
                let cancelled = self
                    .pending
                    .iter()
                    .any(|p| p.msg_id == Some(req) && p.cancelled);
                if (!known && !cancelled) || claimed.contains(&req) {
                    return Err(ProtoError::InvalidFrame);
                }
                claimed.push(req);
            }
        }
        // Commit inner dedup (container/copy inners; the outer
        // frame id was already deduped by the cipher).
        if id == Some(MSG_CONTAINER_ID) || id == Some(MSG_COPY_ID) {
            for inner in &inners {
                if inner.msg_id != header.msg_id {
                    self.counters.check_inbound_msg_id(inner.msg_id)?;
                }
            }
        }
        for inner in inners {
            self.process_inner(now, inner)?;
        }
        Ok(())
    }

    fn parse_msg_copy(body: &[u8], wrapper_msg_id: i64) -> Result<Inner, ProtoError> {
        // msg_copy orig_message:Message (bare message).
        let msg_id = read_i64(body, 4).ok_or(ProtoError::InvalidFrame)?;
        let seq_no = read_i32(body, 12).ok_or(ProtoError::InvalidFrame)?;
        let len = usize::try_from(read_i32(body, 16).ok_or(ProtoError::InvalidFrame)?)
            .map_err(|_| ProtoError::InvalidFrame)?;
        let inner = body.get(20..20 + len).ok_or(ProtoError::InvalidFrame)?;
        if 20 + len != body.len()
            || msg_id % 2 == 0
            || msg_id >= wrapper_msg_id
            || len < 4
            || len % 4 != 0
            || constructor(inner) == Some(MSG_CONTAINER_ID)
            || constructor(inner) == Some(MSG_COPY_ID)
        {
            return Err(ProtoError::InvalidFrame);
        }
        Ok(Inner {
            msg_id,
            seq_no,
            body: Bytes::copy_from_slice(inner),
        })
    }

    fn queue_ack(&mut self, now: ClockSample, msg_id: i64) {
        if !self.acks.contains(&msg_id) {
            if self.acks.is_empty() {
                self.ack_since = Some(now.monotonic);
            }
            self.acks.push(msg_id);
        }
    }

    fn state_byte(&self, msg_id: i64) -> u8 {
        if msg_id % 4 != 0 {
            // The asker's own parity: not ours to report.
            return 1;
        }
        let retained = self.counters.was_sent(msg_id);
        if !retained {
            return 1;
        }
        let mut byte = 4u8; // received (by us, as sender record)
        if self.acked_sent.contains(&msg_id) {
            byte |= 8 | 128;
        }
        if self.answered_sent.contains(&msg_id) {
            byte |= 32 | 64;
        } else if self.pending.iter().any(|p| p.msg_id == Some(msg_id)) {
            byte |= 32;
        }
        byte
    }

    fn queue_state_info(&mut self, req_msg_id: i64, ids: &[i64]) {
        let mut body = Vec::with_capacity(16 + ids.len());
        body.extend_from_slice(&MSGS_STATE_INFO_ID.to_le_bytes());
        body.extend_from_slice(&req_msg_id.to_le_bytes());
        let info: Vec<u8> = ids.iter().map(|id| self.state_byte(*id)).collect();
        write_tl_bytes(&mut body, &info);
        self.service_out.push_back(Bytes::from(body));
    }

    #[allow(clippy::too_many_lines)]
    fn process_inner(&mut self, now: ClockSample, inner: Inner) -> Result<(), ProtoError> {
        let now_secs = self.now_secs(now);
        let body = inner.body;
        let id = constructor(&body).ok_or(ProtoError::InvalidFrame)?;
        let content_related = inner.seq_no % 2 != 0;
        match id {
            RPC_RESULT_ID => {
                let req = read_i64(&body, 4).ok_or(ProtoError::InvalidFrame)?;
                let result = body.get(12..).ok_or(ProtoError::InvalidFrame)?;
                if result.len() < 4 {
                    return Err(ProtoError::InvalidFrame);
                }
                let result = if constructor(result) == Some(GZIP_PACKED_ID) {
                    unpack_gzip(result)?
                } else {
                    Bytes::copy_from_slice(result)
                };
                self.queue_ack(now, inner.msg_id);
                self.answered_sent.push(req);
                if let Some(pos) = self.pending.iter().position(|p| p.msg_id == Some(req)) {
                    let held = self.pending.remove(pos);
                    if !held.cancelled {
                        if constructor(&result) == Some(RPC_ERROR_ID) {
                            self.push_event(Event::RpcError {
                                request: held.request,
                                body: result,
                            });
                        } else {
                            self.push_event(Event::RpcResult {
                                request: held.request,
                                body: result,
                            });
                        }
                    }
                }
            }
            MSGS_ACK_ID => {
                for acked in parse_id_vector(&body)? {
                    if !self.acked_sent.contains(&acked) {
                        self.acked_sent.push(acked);
                    }
                }
            }
            MSGS_STATE_REQ_ID => {
                let ids = parse_id_vector(&body)?;
                self.queue_state_info(inner.msg_id, &ids);
            }
            MSG_RESEND_REQ_ID => {
                let ids = parse_id_vector(&body)?;
                let all_held = ids
                    .iter()
                    .all(|held| held % 4 == 0 && self.counters.was_sent(*held));
                if all_held && !ids.is_empty() {
                    for held in ids {
                        if let Ok((_, _, _, resent)) =
                            self.counters
                                .prepare_resend(held, now.unix, &self.salts, now_secs)
                        {
                            self.service_out.push_back(resent);
                        }
                    }
                } else {
                    self.queue_state_info(inner.msg_id, &ids);
                }
            }
            MSGS_STATE_INFO_ID => {
                let req = read_i64(&body, 4).ok_or(ProtoError::InvalidFrame)?;
                let (info, next) = read_tl_bytes(&body, 12)?;
                if next != body.len() || info.len() > MAX_IDS_PER_MESSAGE {
                    return Err(ProtoError::InvalidFrame);
                }
                if info.iter().any(|byte| byte & 4 != 0) && !self.acked_sent.contains(&req) {
                    self.acked_sent.push(req);
                }
            }
            MSGS_ALL_INFO_ID => {
                // msg_ids vector then info bytes, same length.
                if read_u32(&body, 4) != Some(VECTOR_ID) {
                    return Err(ProtoError::InvalidFrame);
                }
                let count = usize::try_from(read_i32(&body, 8).ok_or(ProtoError::InvalidFrame)?)
                    .map_err(|_| ProtoError::InvalidFrame)?;
                if count > MAX_IDS_PER_MESSAGE {
                    return Err(ProtoError::InvalidFrame);
                }
                let ids_at = 12;
                let info_at = ids_at + count * 8;
                let (info, next) = read_tl_bytes(&body, info_at)?;
                if next != body.len() || info.len() != count {
                    return Err(ProtoError::InvalidFrame);
                }
                for (i, byte) in info.iter().enumerate() {
                    let held = read_i64(&body, ids_at + i * 8).ok_or(ProtoError::InvalidFrame)?;
                    if byte & 4 != 0 && !self.acked_sent.contains(&held) {
                        self.acked_sent.push(held);
                    }
                }
            }
            MSG_DETAILED_INFO_ID => {
                if body.len() != 24 {
                    return Err(ProtoError::InvalidFrame);
                }
                let msg_id = read_i64(&body, 4).ok_or(ProtoError::InvalidFrame)?;
                if !self.acked_sent.contains(&msg_id) {
                    self.acked_sent.push(msg_id);
                }
            }
            MSG_NEW_DETAILED_INFO_ID => {
                if body.len() != 16 {
                    return Err(ProtoError::InvalidFrame);
                }
            }
            PING_ID | PING_DELAY_DISCONNECT_ID => {
                let ping_id = read_i64(&body, 4).ok_or(ProtoError::InvalidFrame)?;
                let mut pong = Vec::with_capacity(20);
                pong.extend_from_slice(&PONG_ID.to_le_bytes());
                pong.extend_from_slice(&inner.msg_id.to_le_bytes());
                pong.extend_from_slice(&ping_id.to_le_bytes());
                self.service_out.push_back(Bytes::from(pong));
            }
            PONG_ID => {
                let ping_id = read_i64(&body, 12).ok_or(ProtoError::InvalidFrame)?;
                if let Some(pos) = self.pending.iter().position(|p| p.ping_id == Some(ping_id)) {
                    self.pending.remove(pos);
                }
            }
            crate::session::NEW_SESSION_CREATED_ID => {
                self.queue_ack(now, inner.msg_id);
                if let Some((unique_id, salts)) =
                    self.counters
                        .apply_new_session_created(&body, &mut self.salts, now_secs)?
                {
                    let first = read_i64(&body, 4).unwrap_or(0);
                    self.push_event(Event::NewSession {
                        first_msg_id: first,
                        unique_id,
                    });
                    self.push_event(Event::PersistSalts(salts));
                }
            }
            crate::session::BAD_MSG_NOTIFICATION_ID => {
                let bad_msg_id = read_i64(&body, 4).ok_or(ProtoError::InvalidFrame)?;
                let error_code = read_i32(&body, 16).ok_or(ProtoError::InvalidFrame)?;
                match error_code {
                    16 | 17 => {
                        if let Some(offset) =
                            self.counters.apply_bad_msg(&body, inner.msg_id, now.unix)?
                        {
                            self.push_event(Event::TimeCorrected {
                                offset_seconds: offset,
                            });
                            self.queue_resend(now, bad_msg_id);
                        }
                    }
                    18 | 20 | 32 | 33 | 34 | 35 | 64 => {
                        if self.counters.was_sent(bad_msg_id) {
                            self.queue_resend(now, bad_msg_id);
                        }
                    }
                    19 => {
                        // Duplicate container: already received.
                    }
                    _ => {
                        self.push_event(Event::UnknownBadMsg {
                            bad_msg_id,
                            error_code,
                        });
                    }
                }
            }
            crate::session::BAD_SERVER_SALT_ID => {
                let bad_msg_id = read_i64(&body, 4).ok_or(ProtoError::InvalidFrame)?;
                if let Some(salts) =
                    self.counters
                        .apply_bad_server_salt(&body, &mut self.salts, now_secs)?
                {
                    self.push_event(Event::PersistSalts(salts));
                    self.queue_resend(now, bad_msg_id);
                }
            }
            crate::session::FUTURE_SALTS_ID => {
                let salts = self.salts.accept_future_salts(&body)?;
                self.push_event(Event::PersistSalts(salts));
            }
            RPC_ANSWER_UNKNOWN_ID
            | RPC_ANSWER_DROPPED_RUNNING_ID
            | DESTROY_SESSION_OK_ID
            | DESTROY_SESSION_NONE_ID => {
                self.queue_ack(now, inner.msg_id);
            }
            RPC_ANSWER_DROPPED_ID => {
                if body.len() != 20 {
                    return Err(ProtoError::InvalidFrame);
                }
                self.queue_ack(now, inner.msg_id);
                let msg_id = read_i64(&body, 4).ok_or(ProtoError::InvalidFrame)?;
                if !self.acked_sent.contains(&msg_id) {
                    self.acked_sent.push(msg_id);
                }
            }
            GZIP_PACKED_ID => {
                let unpacked = unpack_gzip(&body)?;
                return self.process_inner(
                    now,
                    Inner {
                        msg_id: inner.msg_id,
                        seq_no: inner.seq_no,
                        body: unpacked,
                    },
                );
            }
            MSG_CONTAINER_ID | MSG_COPY_ID => {
                // Nested containers/copies were rejected in
                // validation; reaching here is malformed.
                return Err(ProtoError::InvalidFrame);
            }
            _ => {
                if is_pinned_service(id) {
                    self.push_event(Event::UnknownService { constructor_id: id });
                } else {
                    if content_related {
                        self.queue_ack(now, inner.msg_id);
                    }
                    self.push_event(Event::Update { body });
                }
            }
        }
        Ok(())
    }

    fn queue_resend(&mut self, now: ClockSample, bad_msg_id: i64) {
        let now_secs = self.now_secs(now);
        match self
            .counters
            .prepare_resend(bad_msg_id, now.unix, &self.salts, now_secs)
        {
            Ok((msg_id, _, _, body)) => {
                // Keep the pending mapping on the fresh id.
                for held in &mut self.pending {
                    if held.msg_id == Some(bad_msg_id) {
                        held.msg_id = Some(msg_id);
                    }
                }
                self.service_out.push_back(body);
            }
            Err(_) => {
                if let Some(pos) = self
                    .pending
                    .iter()
                    .position(|p| p.msg_id == Some(bad_msg_id))
                {
                    let held = self.pending.remove(pos);
                    self.push_event(Event::RequestFailed {
                        request: held.request,
                        reason: FailReason::ResendImpossible,
                    });
                }
            }
        }
    }
}

trait CloneTuple {
    fn clone_tuple(&self) -> (Option<RequestId>, i64, i32, bool, Bytes);
}
impl CloneTuple for (Option<RequestId>, i64, i32, bool, Bytes) {
    fn clone_tuple(&self) -> Self {
        (self.0, self.1, self.2, self.3, self.4.clone())
    }
}

/// Pinned service constructors from `schema/mtproto.tl` that this
/// module does not process (task 022 classification rule).
fn is_pinned_service(id: u32) -> bool {
    matches!(
        id,
        0x0516_2463 // resPQ
            | 0xd0e8_075c // server_DH_params_ok
            | 0x3bcb_f734 | 0x46dc_1fb9 | 0xa69d_ae02 // dh_gen_*
            | 0x75a3_f765 // bind_auth_key_inner
            | 0x0949_d9dc // future_salt (bare, inside future_salts)
            | 0xf660_e1d4 | 0x0a9f_2259 | 0xea10_9b13 // destroy_auth_key_*
            | 0x9299_359f // http_wait (out of scope, task 025)
            | 0xbe7e_8ef1 | 0xd712_e4be | 0xf504_5f1f // handshake functions
            | crate::session::GET_FUTURE_SALTS_ID
            | RPC_DROP_ANSWER_ID
            | DESTROY_SESSION_ID
            | DESTROY_AUTH_KEY_ID
    )
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic, clippy::assert_is_empty)]
mod tests {
    use super::*;
    use crate::DcTarget;

    struct FixedEntropy(u8);
    impl Entropy for FixedEntropy {
        fn try_fill(&mut self, buf: &mut [u8]) -> Result<(), crate::EntropyError> {
            for byte in buf.iter_mut() {
                *byte = self.0;
                self.0 = self.0.wrapping_add(1);
            }
            Ok(())
        }
    }

    const NOW: u64 = 1_700_000_000;

    fn sample() -> ClockSample {
        ClockSample {
            monotonic: Instant::now(),
            unix: Duration::new(NOW, 0),
        }
    }

    fn material() -> AuthKeyMaterial {
        AuthKeyMaterial::new(DcTarget::new(2, false, false).unwrap(), [7u8; 256], 111, 0)
    }

    fn proto() -> Proto<FixedEntropy> {
        Proto::new(material(), Vec::new(), sample(), FixedEntropy(1)).unwrap()
    }

    fn server_frame(
        proto: &Proto<FixedEntropy>,
        msg_id: i64,
        seq_no: i32,
        body: &[u8],
    ) -> BytesMut {
        let cipher = FrameCipher::new([7u8; 256], proto.session_id).unwrap();
        cipher
            .encrypt(
                Direction::ServerToClient,
                PlaintextHeader {
                    salt: 111,
                    session_id: proto.session_id,
                    msg_id,
                    seq_no,
                },
                body,
                &mut FixedEntropy(9),
            )
            .unwrap()
    }

    fn odd_id(offset: u64) -> i64 {
        i64::try_from(((NOW + offset) << 32) | 1).unwrap()
    }

    #[test]
    fn ack_chunking_at_cap() {
        let ids: Vec<i64> = (0..8192).collect();
        assert_eq!(parse_id_vector(&build_msgs_ack(&ids)).unwrap().len(), 8192);
        let mut over = build_msgs_ack(&ids).to_vec();
        // Forge count 8193: parser rejects before allocation.
        over[8..12].copy_from_slice(&8193i32.to_le_bytes());
        assert!(parse_id_vector(&over).is_err());
    }

    #[test]
    fn container_validation() {
        let inner_body = [0x62, 0xd6, 0xb4, 0x59, 0, 0, 0, 0];
        let mut body = Vec::new();
        body.extend_from_slice(&MSG_CONTAINER_ID.to_le_bytes());
        body.extend_from_slice(&VECTOR_ID.to_le_bytes());
        body.extend_from_slice(&1i32.to_le_bytes());
        body.extend_from_slice(&odd_id(0).to_le_bytes());
        body.extend_from_slice(&0i32.to_le_bytes());
        body.extend_from_slice(&8i32.to_le_bytes());
        body.extend_from_slice(&inner_body);
        assert_eq!(parse_container(&body, odd_id(1), 0).unwrap().len(), 1);
        // Inner id not below container: whole container invalid.
        assert!(parse_container(&body, odd_id(0), 0).is_err());
        // Empty container is allowed.
        let mut empty = Vec::new();
        empty.extend_from_slice(&MSG_CONTAINER_ID.to_le_bytes());
        empty.extend_from_slice(&VECTOR_ID.to_le_bytes());
        empty.extend_from_slice(&0i32.to_le_bytes());
        assert!(parse_container(&empty, odd_id(0), 0).unwrap().is_empty());
        // Count 1025 rejected.
        let mut over = empty.clone();
        over[8..12].copy_from_slice(&1025i32.to_le_bytes());
        assert!(parse_container(&over, odd_id(0), 0).is_err());
        // Nested container rejected.
        let mut nested = Vec::new();
        nested.extend_from_slice(&MSG_CONTAINER_ID.to_le_bytes());
        nested.extend_from_slice(&VECTOR_ID.to_le_bytes());
        nested.extend_from_slice(&1i32.to_le_bytes());
        nested.extend_from_slice(&odd_id(0).to_le_bytes());
        nested.extend_from_slice(&0i32.to_le_bytes());
        nested.extend_from_slice(&i32::try_from(body.len()).unwrap().to_le_bytes());
        nested.extend_from_slice(&body);
        assert!(parse_container(&nested, odd_id(2), 0).is_err());
    }

    #[test]
    fn gzip_one_layer_and_corrupt() {
        use std::io::Write;
        let plain = [1u8, 0, 0, 0, 2, 0, 0, 0];
        let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        encoder.write_all(&plain).unwrap();
        let packed = encoder.finish().unwrap();
        let mut body = Vec::new();
        body.extend_from_slice(&GZIP_PACKED_ID.to_le_bytes());
        write_tl_bytes(&mut body, &packed);
        assert_eq!(&unpack_gzip(&body).unwrap()[..], &plain[..]);
        // Nested gzip rejected.
        let mut outer = Vec::new();
        outer.extend_from_slice(&GZIP_PACKED_ID.to_le_bytes());
        let mut enc2 = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        enc2.write_all(&body).unwrap();
        write_tl_bytes(&mut outer, &enc2.finish().unwrap());
        assert!(unpack_gzip(&outer).is_err());
        // Corrupt packed data: typed error, no panic.
        let mut corrupt = Vec::new();
        corrupt.extend_from_slice(&GZIP_PACKED_ID.to_le_bytes());
        write_tl_bytes(&mut corrupt, &[0xff; 32]);
        assert!(unpack_gzip(&corrupt).is_err());
    }

    #[test]
    fn rpc_result_matching_and_unknown() {
        let mut proto = proto();
        let request = proto.push(Bytes::from_static(b"\x01\0\0\0"), true).unwrap();
        let mut out = BytesMut::new();
        assert!(proto.poll_transmit(sample(), &mut out).unwrap());
        let sent_id = proto.pending[0].msg_id.unwrap();
        // Unknown req_msg_id rejected, no event.
        let mut result = Vec::new();
        result.extend_from_slice(&RPC_RESULT_ID.to_le_bytes());
        result.extend_from_slice(&999i64.to_le_bytes());
        result.extend_from_slice(b"\x02\0\0\0");
        let frame = server_frame(&proto, odd_id(0), 1, &result);
        assert!(proto.handle_input(sample(), frame).is_err());
        assert!(proto.poll_event().is_none());
        // Matching result delivered and acked.
        let mut result = Vec::new();
        result.extend_from_slice(&RPC_RESULT_ID.to_le_bytes());
        result.extend_from_slice(&sent_id.to_le_bytes());
        result.extend_from_slice(b"\x02\0\0\0");
        let frame = server_frame(&proto, odd_id(1), 1, &result);
        proto.handle_input(sample(), frame).unwrap();
        match proto.poll_event() {
            Some(Event::RpcResult { request: got, .. }) => assert_eq!(got, request),
            other => panic!("unexpected {other:?}"),
        }
        assert_eq!(proto.acks.len(), 1);
        // Duplicate answer now unknown: rejected.
        let frame = server_frame(&proto, odd_id(2), 1, &result);
        assert!(proto.handle_input(sample(), frame).is_err());
    }

    #[test]
    fn state_req_and_resend_fallback() {
        let mut proto = proto();
        proto.push(Bytes::from_static(b"\x01\0\0\0"), true).unwrap();
        let mut out = BytesMut::new();
        proto.poll_transmit(sample(), &mut out).unwrap();
        let sent_id = proto.pending[0].msg_id.unwrap();
        // Resend of a forgotten/wrong-parity id falls back to
        // msgs_state_info for all.
        let mut req = Vec::new();
        req.extend_from_slice(&MSG_RESEND_REQ_ID.to_le_bytes());
        write_id_vector(&mut req, &[sent_id + 1]);
        let frame = server_frame(&proto, odd_id(0), 0, &req);
        proto.handle_input(sample(), frame).unwrap();
        assert_eq!(proto.service_out.len(), 1);
        assert_eq!(constructor(&proto.service_out[0]), Some(MSGS_STATE_INFO_ID));
        // State byte for our retained message: received+pending.
        assert_eq!(proto.state_byte(sent_id) & 4, 4);
        assert_eq!(proto.state_byte(sent_id) & 32, 32);
        assert_eq!(proto.state_byte(12345), 1);
    }

    #[test]
    fn bad_msg_unknown_code_event() {
        let mut proto = proto();
        let mut body = Vec::new();
        body.extend_from_slice(&crate::session::BAD_MSG_NOTIFICATION_ID.to_le_bytes());
        body.extend_from_slice(&123i64.to_le_bytes());
        body.extend_from_slice(&1i32.to_le_bytes());
        body.extend_from_slice(&999i32.to_le_bytes());
        let frame = server_frame(&proto, odd_id(0), 0, &body);
        proto.handle_input(sample(), frame).unwrap();
        assert!(matches!(
            proto.poll_event(),
            Some(Event::UnknownBadMsg {
                error_code: 999,
                ..
            })
        ));
        assert!(proto.acks.is_empty());
    }

    #[test]
    fn ping_pong_and_unknown_service() {
        let mut proto = proto();
        let mut ping = Vec::new();
        ping.extend_from_slice(&PING_ID.to_le_bytes());
        ping.extend_from_slice(&42i64.to_le_bytes());
        let frame = server_frame(&proto, odd_id(0), 0, &ping);
        proto.handle_input(sample(), frame).unwrap();
        assert_eq!(constructor(&proto.service_out[0]), Some(PONG_ID));
        // http_wait is pinned but out of scope: UnknownService.
        let mut wait = Vec::new();
        wait.extend_from_slice(&0x9299_359fu32.to_le_bytes());
        wait.extend_from_slice(&[0u8; 12]);
        let frame = server_frame(&proto, odd_id(1), 0, &wait);
        proto.handle_input(sample(), frame).unwrap();
        assert!(matches!(
            proto.poll_event(),
            Some(Event::UnknownService { .. })
        ));
    }
}
