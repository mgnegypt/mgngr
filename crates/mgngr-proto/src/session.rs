//! Session counters, salts, and time correction (task 024).
//!
//! Source: <https://core.telegram.org/mtproto/description>,
//! <https://core.telegram.org/mtproto/service_messages_about_messages>,
//! `docs/research/005.md`, and the task 022 contract limits in
//! `docs/DECISIONS.md`. This module is the sans-IO state the
//! `Proto` machine (task 025) drives: monotonic outbound
//! `msg_id`/`seq_no`, the salt store bound to one `auth_key`,
//! proactive `get_future_salts`, verified adoption of
//! `server_salt`/`bad_server_salt`, and `bad_msg` 16/17 time
//! correction. No salt is ever adopted from an unverified reply:
//! `future_salts` must match the pending request, and
//! `bad_server_salt`/`new_session_created` must name a message
//! this session actually sent.

use std::collections::VecDeque;
use std::fmt;
use std::time::Duration;

use bytes::Bytes;
use zeroize::Zeroize;

use crate::{ProtoError, next_message_id};

/// `get_future_salts#b921bd04` (schema/mtproto.tl).
pub const GET_FUTURE_SALTS_ID: u32 = 0xb921_bd04;
/// `future_salts#ae500895` (schema/mtproto.tl).
pub const FUTURE_SALTS_ID: u32 = 0xae50_0895;
/// `future_salt#0949d9dc` (schema/mtproto.tl).
pub const FUTURE_SALT_ID: u32 = 0x0949_d9dc;
/// `new_session_created#9ec20908` (schema/mtproto.tl).
pub const NEW_SESSION_CREATED_ID: u32 = 0x9ec2_0908;
/// `bad_msg_notification#a7eff811` (schema/mtproto.tl).
pub const BAD_MSG_NOTIFICATION_ID: u32 = 0xa7ef_f811;
/// `bad_server_salt#edab447b` (schema/mtproto.tl).
pub const BAD_SERVER_SALT_ID: u32 = 0xedab_447b;

/// Salts requested per fetch: the specification maximum, chosen
/// by proto, not the engine. Source: task 022 contract.
pub const FUTURE_SALTS_REQUEST_NUM: i32 = 64;
/// Restored salt list cap at construction. Source: task 022.
pub const MAX_RESTORED_SALTS: usize = 128;
/// One salt window may span at most this long. Source: task 022.
pub const MAX_SALT_WINDOW_SECS: i64 = 3600;
/// An expired salt stays acceptable inbound for this grace.
/// Source: docs/research/005.md salt lifecycle.
pub const SALT_GRACE_SECS: i64 = 1800;
/// Fetch proactively when no salt covers `now + 900`.
/// Source: task 022 contract.
pub const SALT_FETCH_AHEAD_SECS: i64 = 900;
/// Sent-message retention for verification and resend: count cap.
/// Source: task 022 contract limits table.
pub const MAX_RETAINED_SENT: usize = 1024;
/// Sent-message retention byte cap. Source: task 022 contract.
pub const MAX_RETAINED_SENT_BYTES: usize = 16 * 1024 * 1024;
/// Total salt cap, so a persisted list always restores.
/// Source: task 022 contract (restored cap) applied to growth.
pub const MAX_SALTS: usize = MAX_RESTORED_SALTS;
/// Inbound `msg_id` dedup memory cap. Source: task 022 limits.
pub const MAX_INBOUND_MSG_IDS: usize = 1024;

/// One future salt with its validity window, in Unix seconds.
/// The salt value is secret-adjacent: redacted in `Debug` and
/// zeroized on drop.
#[derive(Clone, PartialEq, Eq)]
pub struct FutureSalt {
    /// First Unix second the salt is valid.
    pub valid_since: i64,
    /// First Unix second the salt is no longer valid.
    pub valid_until: i64,
    /// The salt value.
    pub salt: i64,
}

impl fmt::Debug for FutureSalt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FutureSalt")
            .field("valid_since", &self.valid_since)
            .field("valid_until", &self.valid_until)
            .field("salt", &"<redacted>")
            .finish()
    }
}

impl Drop for FutureSalt {
    fn drop(&mut self) {
        self.salt.zeroize();
    }
}

/// Drop salts expired past the inbound grace at `now`, then
/// oldest-ending first until within [`MAX_SALTS`], so repeated
/// fetches cannot grow the store or its persist list unbounded.
fn prune_salts(store: &mut Vec<FutureSalt>, now: i64) {
    store.retain(|salt| salt.valid_until.saturating_add(SALT_GRACE_SECS) > now);
    while store.len() > MAX_SALTS {
        let oldest = store
            .iter()
            .enumerate()
            .min_by_key(|(_, salt)| salt.valid_until)
            .map(|(index, _)| index);
        match oldest {
            Some(index) => {
                store.remove(index);
            }
            None => break,
        }
    }
}

fn validate_salt_window(salt: &FutureSalt) -> Result<(), ProtoError> {
    let span = salt
        .valid_until
        .checked_sub(salt.valid_since)
        .ok_or(ProtoError::InvalidFrame)?;
    if span <= 0 || span > MAX_SALT_WINDOW_SECS {
        return Err(ProtoError::InvalidFrame);
    }
    Ok(())
}

/// Merge `incoming` into `store`, widest window winning per salt
/// value, after validating every entry. On any violation the
/// store is left unchanged.
fn merge_salts(store: &mut Vec<FutureSalt>, incoming: Vec<FutureSalt>) -> Result<(), ProtoError> {
    for salt in &incoming {
        validate_salt_window(salt)?;
    }
    let mut merged = store.clone();
    for salt in incoming {
        if let Some(existing) = merged.iter_mut().find(|held| held.salt == salt.salt) {
            existing.valid_since = existing.valid_since.min(salt.valid_since);
            existing.valid_until = existing.valid_until.max(salt.valid_until);
            // The merged window must still obey the span cap.
            validate_salt_window(existing)?;
        } else {
            merged.push(salt);
        }
    }
    *store = merged;
    Ok(())
}

/// Salt state for one `auth_key`, restored across sessions.
///
/// With no restored salts, the initial `server_salt` from the
/// handshake is an open window until the first verified
/// `future_salts` or `bad_server_salt` replaces it, so there is
/// no state without an exit (task 022 contract).
pub struct SaltStore {
    salts: Vec<FutureSalt>,
    fallback: Option<i64>,
    pending_fetch: Option<i64>,
}

impl fmt::Debug for SaltStore {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SaltStore")
            .field("salts", &self.salts.len())
            .field("fallback", &self.fallback.is_some())
            .field("pending_fetch", &self.pending_fetch.is_some())
            .finish()
    }
}

impl Drop for SaltStore {
    fn drop(&mut self) {
        if let Some(salt) = &mut self.fallback {
            salt.zeroize();
        }
    }
}

impl SaltStore {
    /// Restore salts persisted with the `auth_key`.
    ///
    /// # Errors
    /// [`ProtoError::InvalidFrame`] if more than
    /// [`MAX_RESTORED_SALTS`] salts arrive or any window is
    /// empty, inverted, or longer than [`MAX_SALT_WINDOW_SECS`].
    pub fn new(initial_server_salt: i64, restored: Vec<FutureSalt>) -> Result<Self, ProtoError> {
        if restored.len() > MAX_RESTORED_SALTS {
            return Err(ProtoError::InvalidFrame);
        }
        let mut salts = Vec::new();
        merge_salts(&mut salts, restored)?;
        let fallback = if salts.is_empty() {
            Some(initial_server_salt)
        } else {
            None
        };
        Ok(Self {
            salts,
            fallback,
            pending_fetch: None,
        })
    }

    /// Salt for an outbound message at `now` (Unix seconds): the
    /// newest window covering `now`, else the open fallback.
    /// `None` means no valid salt; ordinary messages must not be
    /// sent expired (the fetch-recovery path is the only exit).
    #[must_use]
    pub fn select(&self, now: i64) -> Option<i64> {
        self.salts
            .iter()
            .filter(|salt| salt.valid_since <= now && now < salt.valid_until)
            .max_by_key(|salt| salt.valid_since)
            .map(|salt| salt.salt)
            .or(self.fallback)
    }

    /// Most recently expired salt, for the exhaustion-recovery
    /// `get_future_salts` that expects `bad_server_salt`.
    #[must_use]
    pub fn newest_expired(&self, now: i64) -> Option<i64> {
        self.salts
            .iter()
            .filter(|salt| salt.valid_until <= now)
            .max_by_key(|salt| salt.valid_until)
            .map(|salt| salt.salt)
            .or(self.fallback)
    }

    /// Whether an inbound frame salt is acceptable at `now`:
    /// current or future within its window, or expired within
    /// the [`SALT_GRACE_SECS`] grace. Anything else fails the
    /// frame with the same non-revealing error at the caller.
    #[must_use]
    pub fn accepts_inbound(&self, salt: i64, now: i64) -> bool {
        if self.fallback == Some(salt) {
            return true;
        }
        self.salts.iter().any(|held| {
            held.salt == salt
                && held.valid_since <= now
                && now < held.valid_until.saturating_add(SALT_GRACE_SECS)
        })
    }

    /// Whether a proactive fetch is due at `now`: no known salt
    /// covers `now + SALT_FETCH_AHEAD_SECS` and no fetch is
    /// already pending. The open fallback never covers ahead, so
    /// a fresh key fetches on first use.
    #[must_use]
    pub fn fetch_due(&self, now: i64) -> bool {
        if self.pending_fetch.is_some() {
            return false;
        }
        let ahead = now.saturating_add(SALT_FETCH_AHEAD_SECS);
        !self
            .salts
            .iter()
            .any(|salt| salt.valid_since <= ahead && ahead < salt.valid_until)
    }

    /// Unix second at which a proactive fetch becomes due, for
    /// `poll_timeout`; `None` while a fetch is pending.
    #[must_use]
    pub fn fetch_deadline(&self, now: i64) -> Option<i64> {
        if self.pending_fetch.is_some() {
            return None;
        }
        if self.fetch_due(now) {
            return Some(now);
        }
        // Contiguous coverage horizon from `now`: a distant
        // window after a gap does not postpone the fetch.
        let mut windows: Vec<(i64, i64)> = self
            .salts
            .iter()
            .map(|salt| (salt.valid_since, salt.valid_until))
            .collect();
        windows.sort_unstable();
        let mut horizon = now;
        for (since, until) in windows {
            if since <= horizon && until > horizon {
                horizon = until;
            }
        }
        Some(horizon.saturating_sub(SALT_FETCH_AHEAD_SECS).max(now))
    }

    /// Begin a fetch sent as `req_msg_id`; returns the
    /// `get_future_salts` body. One fetch at a time.
    ///
    /// # Errors
    /// [`ProtoError::QueueFull`] if a fetch is already pending.
    pub fn begin_fetch(&mut self, req_msg_id: i64) -> Result<Bytes, ProtoError> {
        if self.pending_fetch.is_some() {
            return Err(ProtoError::QueueFull);
        }
        self.pending_fetch = Some(req_msg_id);
        let mut body = Vec::with_capacity(8);
        body.extend_from_slice(&GET_FUTURE_SALTS_ID.to_le_bytes());
        body.extend_from_slice(&FUTURE_SALTS_REQUEST_NUM.to_le_bytes());
        Ok(Bytes::from(body))
    }

    /// Cancel a pending fetch whose reply was lost (timeout or
    /// disconnect), so a replacement fetch can begin.
    pub fn cancel_fetch(&mut self) {
        self.pending_fetch = None;
    }

    /// Accept a `future_salts` reply body. The `req_msg_id` must
    /// match the pending fetch and every window must validate
    /// before any state changes; a violating reply is dropped
    /// whole and the fetch may be retried. On success returns
    /// the full list to persist with the `auth_key`
    /// (`PersistSalts` in the task 022 contract).
    ///
    /// # Errors
    /// [`ProtoError::InvalidFrame`] on any mismatch or malformed
    /// body; state is unchanged.
    pub fn accept_future_salts(&mut self, body: &[u8]) -> Result<Vec<FutureSalt>, ProtoError> {
        let (req_msg_id, reply_now, salts) = parse_future_salts(body)?;
        if self.pending_fetch != Some(req_msg_id) {
            // Unverified reply: pending fetch stays.
            return Err(ProtoError::InvalidFrame);
        }
        // Matching reply, valid or not, ends this fetch: a
        // violating or empty reply is dropped whole and the
        // fetch is retried at the next deadline, never wedged.
        self.pending_fetch = None;
        if salts.is_empty() || salts.len() > usize::try_from(FUTURE_SALTS_REQUEST_NUM).unwrap_or(0)
        {
            return Err(ProtoError::InvalidFrame);
        }
        let mut merged = self.salts.clone();
        merge_salts(&mut merged, salts)?;
        prune_salts(&mut merged, i64::from(reply_now));
        // The resulting store must keep an exit at `reply_now`:
        // a salt already covering it, or an expired one (within
        // grace, so it survived pruning) for the recovery
        // fetch. An expired-only or future-only reply would
        // otherwise clear the fallback and wedge the store
        // with no salt to encrypt even `get_future_salts`;
        // drop it whole and keep the previous state.
        if !merged
            .iter()
            .any(|salt| salt.valid_since <= i64::from(reply_now))
        {
            return Err(ProtoError::InvalidFrame);
        }
        self.salts = merged;
        self.fallback = None;
        Ok(self.salts.clone())
    }

    /// Adopt a verified `new_server_salt` (from
    /// `bad_server_salt` or `new_session_created` after the
    /// caller verified the named message was sent). The window
    /// opens at `now` for one rotation period; the next fetch
    /// replaces it with server windows. Returns the list to
    /// persist.
    pub fn adopt_server_salt(&mut self, salt: i64, now: i64) -> Vec<FutureSalt> {
        // Reasoning for the invented window: the reply carries
        // no window, so open one rotation period from `now`;
        // the next fetch replaces it with server windows, and a
        // sooner real expiry surfaces as `bad_server_salt`.
        // A same-value entry is replaced, not widened: widening
        // could exceed the span cap and silently not adopt.
        self.salts.retain(|held| held.salt != salt);
        self.salts.push(FutureSalt {
            valid_since: now,
            valid_until: now.saturating_add(SALT_GRACE_SECS),
            salt,
        });
        prune_salts(&mut self.salts, now);
        self.fallback = None;
        self.pending_fetch = None;
        self.salts.clone()
    }

    /// Current salts, for persistence snapshots.
    #[must_use]
    pub fn salts(&self) -> &[FutureSalt] {
        &self.salts
    }
}

/// Parse a `future_salts` body exactly: constructor, `req_msg_id`,
/// `now`, then a TL vector of bare `future_salt` entries, with no
/// trailing bytes. The count is capped before allocation.
fn parse_future_salts(body: &[u8]) -> Result<(i64, i32, Vec<FutureSalt>), ProtoError> {
    // 4 id + 8 req + 4 now + 4 vector id + 4 count.
    if body.len() < 24 || read_u32(body, 0) != FUTURE_SALTS_ID {
        return Err(ProtoError::InvalidFrame);
    }
    let req_msg_id = read_i64(body, 4);
    let now = read_i32(body, 12);
    // TL vector constructor 0x1cb5c415.
    if read_u32(body, 16) != 0x1cb5_c415 {
        return Err(ProtoError::InvalidFrame);
    }
    let count = usize::try_from(read_i32(body, 20)).map_err(|_| ProtoError::InvalidFrame)?;
    if count > usize::try_from(FUTURE_SALTS_REQUEST_NUM).unwrap_or(0) {
        return Err(ProtoError::InvalidFrame);
    }
    // Each bare future_salt: 4 id + 4 since + 4 until + 8 salt.
    if body.len() != 24 + count * 20 {
        return Err(ProtoError::InvalidFrame);
    }
    let mut salts = Vec::with_capacity(count);
    for index in 0..count {
        let at = 24 + index * 20;
        if read_u32(body, at) != FUTURE_SALT_ID {
            return Err(ProtoError::InvalidFrame);
        }
        salts.push(FutureSalt {
            valid_since: i64::from(read_i32(body, at + 4)),
            valid_until: i64::from(read_i32(body, at + 8)),
            salt: read_i64(body, at + 12),
        });
    }
    Ok((req_msg_id, now, salts))
}

fn read_u32(buf: &[u8], at: usize) -> u32 {
    let mut bytes = [0u8; 4];
    bytes.copy_from_slice(&buf[at..at + 4]);
    u32::from_le_bytes(bytes)
}

fn read_i32(buf: &[u8], at: usize) -> i32 {
    let mut bytes = [0u8; 4];
    bytes.copy_from_slice(&buf[at..at + 4]);
    i32::from_le_bytes(bytes)
}

fn read_i64(buf: &[u8], at: usize) -> i64 {
    let mut bytes = [0u8; 8];
    bytes.copy_from_slice(&buf[at..at + 8]);
    i64::from_le_bytes(bytes)
}

/// One retained outbound message, for `bad_msg` verification and
/// resend with a fresh `msg_id`.
#[derive(Clone)]
pub struct SentMessage {
    /// `msg_id` it was sent with.
    pub msg_id: i64,
    /// `seq_no` it was sent with.
    pub seq_no: i32,
    /// Whether it was content-related.
    pub content_related: bool,
    /// Body exactly as sent.
    pub body: Bytes,
}

impl fmt::Debug for SentMessage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SentMessage")
            .field("msg_id", &self.msg_id)
            .field("seq_no", &self.seq_no)
            .field("content_related", &self.content_related)
            .field("body_len", &self.body.len())
            .finish()
    }
}

/// Outbound counters and verification state for one session.
///
/// `msg_id` is monotonic even if the wall clock or the corrected
/// server offset moves backwards; `seq_no` never goes backwards
/// within the session. A new session is a new `SessionCounters`
/// (task 022 `reset_session`); salts and the auth key survive in
/// [`SaltStore`], outside this type.
pub struct SessionCounters {
    last_msg_id: Option<i64>,
    first_msg_id: Option<i64>,
    content_related_sent: u64,
    time_offset_seconds: i64,
    sent: VecDeque<SentMessage>,
    sent_bytes: usize,
    seen_new_session_unique_ids: VecDeque<i64>,
    inbound_msg_ids: VecDeque<i64>,
}

impl fmt::Debug for SessionCounters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SessionCounters")
            .field("last_msg_id", &self.last_msg_id)
            .field("content_related_sent", &self.content_related_sent)
            .field("sent", &self.sent.len())
            .field("inbound_msg_ids", &self.inbound_msg_ids.len())
            .finish_non_exhaustive()
    }
}

impl Default for SessionCounters {
    fn default() -> Self {
        Self::new(0)
    }
}

impl SessionCounters {
    /// Start a session with the handshake time offset
    /// (server minus local, seconds).
    #[must_use]
    pub fn new(time_offset_seconds: i64) -> Self {
        Self {
            last_msg_id: None,
            first_msg_id: None,
            content_related_sent: 0,
            time_offset_seconds,
            sent: VecDeque::new(),
            sent_bytes: 0,
            seen_new_session_unique_ids: VecDeque::new(),
            inbound_msg_ids: VecDeque::new(),
        }
    }

    /// Current server-minus-local offset in seconds.
    #[must_use]
    pub fn time_offset_seconds(&self) -> i64 {
        self.time_offset_seconds
    }

    /// Server time estimate for a local sample.
    #[must_use]
    pub fn server_unix(&self, local_unix: Duration) -> Duration {
        let secs = i64::try_from(local_unix.as_secs()).unwrap_or(i64::MAX);
        let adjusted = secs.saturating_add(self.time_offset_seconds).max(0);
        Duration::new(
            u64::try_from(adjusted).unwrap_or(0),
            local_unix.subsec_nanos(),
        )
    }

    /// Next outbound `msg_id`: divisible by four, non-empty
    /// fraction, strictly above every id issued this session
    /// even after a backwards time correction.
    ///
    /// # Errors
    /// [`ProtoError::InvalidFrame`] if the corrected time cannot
    /// fit a `msg_id`.
    pub fn next_msg_id(&mut self, local_unix: Duration) -> Result<i64, ProtoError> {
        let id = next_message_id(self.server_unix(local_unix), self.last_msg_id)?;
        self.last_msg_id = Some(id);
        if self.first_msg_id.is_none() {
            self.first_msg_id = Some(id);
        }
        Ok(id)
    }

    /// `msg_id` for a container: strictly greater than every
    /// inner id and than every id issued this session.
    ///
    /// # Errors
    /// [`ProtoError::InvalidFrame`] on overflow.
    pub fn next_container_msg_id(
        &mut self,
        local_unix: Duration,
        inner_max: i64,
    ) -> Result<i64, ProtoError> {
        let floor = self
            .last_msg_id
            .map_or(inner_max, |last| last.max(inner_max));
        let id = next_message_id(self.server_unix(local_unix), Some(floor))?;
        if id <= inner_max {
            return Err(ProtoError::InvalidFrame);
        }
        self.last_msg_id = Some(id);
        if self.first_msg_id.is_none() {
            self.first_msg_id = Some(id);
        }
        Ok(id)
    }

    /// Next `seq_no` by the content-related rule: twice the
    /// previous content-related count, plus one when this
    /// message is content-related. A container takes the
    /// `seq_no` of its last inner message, so it is greater
    /// than or equal to every inner `seq_no` by construction
    /// when allocated after them with `content_related = false`
    /// only if no inner message was content-related; callers
    /// pass the last inner `seq_no` through
    /// [`SessionCounters::container_seq_no`].
    ///
    /// # Errors
    /// [`ProtoError::InvalidFrame`] when the count would
    /// overflow `i32`; the session must be reset.
    pub fn next_seq_no(&mut self, content_related: bool) -> Result<i32, ProtoError> {
        let base = self
            .content_related_sent
            .checked_mul(2)
            .ok_or(ProtoError::InvalidFrame)?;
        let seq_no = base + u64::from(content_related);
        let seq_no = i32::try_from(seq_no).map_err(|_| ProtoError::InvalidFrame)?;
        if content_related {
            self.content_related_sent += 1;
        }
        Ok(seq_no)
    }

    /// Container `seq_no`: containers are never content-related,
    /// and the value must be at least every inner `seq_no`, so
    /// it reuses the current counter state without advancing it:
    /// twice the content-related count so far (even), which is
    /// at least the last inner `seq_no` whenever inner messages were
    /// allocated through [`SessionCounters::next_seq_no`].
    ///
    /// # Errors
    /// [`ProtoError::InvalidFrame`] on `i32` overflow.
    pub fn container_seq_no(&self) -> Result<i32, ProtoError> {
        let base = self
            .content_related_sent
            .checked_mul(2)
            .ok_or(ProtoError::InvalidFrame)?;
        i32::try_from(base).map_err(|_| ProtoError::InvalidFrame)
    }

    /// Retain a sent message for verification and resend,
    /// evicting oldest beyond the contract caps. Returns the
    /// evicted messages so the caller can fail their requests
    /// (`RequestFailed { Evicted }`, task 022) instead of
    /// dropping them silently.
    pub fn retain_sent(&mut self, message: SentMessage) -> Vec<SentMessage> {
        self.sent_bytes += message.body.len();
        self.sent.push_back(message);
        let mut evicted = Vec::new();
        while self.sent.len() > MAX_RETAINED_SENT || self.sent_bytes > MAX_RETAINED_SENT_BYTES {
            match self.sent.pop_front() {
                Some(old) => {
                    self.sent_bytes -= old.body.len();
                    evicted.push(old);
                }
                None => break,
            }
        }
        evicted
    }

    /// Check and remember an inbound server `msg_id`: odd,
    /// non-duplicated, and not at or below everything
    /// remembered once the memory is full (research 005).
    /// Evicts the numerically lowest id beyond the cap, so a
    /// replay of an evicted id is still rejected.
    ///
    /// # Errors
    /// [`ProtoError::InvalidFrame`] on even, duplicate, or
    /// too-old ids; the caller drops the whole message.
    pub fn check_inbound_msg_id(&mut self, msg_id: i64) -> Result<(), ProtoError> {
        if msg_id % 2 == 0 || self.inbound_msg_ids.contains(&msg_id) {
            return Err(ProtoError::InvalidFrame);
        }
        if self.inbound_msg_ids.len() >= MAX_INBOUND_MSG_IDS
            && self
                .inbound_msg_ids
                .iter()
                .min()
                .is_some_and(|lowest| msg_id <= *lowest)
        {
            return Err(ProtoError::InvalidFrame);
        }
        self.inbound_msg_ids.push_back(msg_id);
        while self.inbound_msg_ids.len() > MAX_INBOUND_MSG_IDS {
            if let Some((index, _)) = self
                .inbound_msg_ids
                .iter()
                .enumerate()
                .min_by_key(|(_, id)| **id)
            {
                self.inbound_msg_ids.remove(index);
            } else {
                break;
            }
        }
        Ok(())
    }

    /// Whether `msg_id` names a retained message this session
    /// sent. `bad_msg`/`bad_server_salt` for anything else is
    /// ignored: no state changes on unverified replies.
    #[must_use]
    pub fn was_sent(&self, msg_id: i64) -> bool {
        self.sent.iter().any(|held| held.msg_id == msg_id)
    }

    /// First `msg_id` issued this session, for verifying
    /// `new_session_created`.
    #[must_use]
    pub fn first_msg_id(&self) -> Option<i64> {
        self.first_msg_id
    }

    /// Prepare resending a retained message after `bad_msg` or
    /// `bad_server_salt`: fresh monotonic `msg_id`, fresh
    /// `seq_no` by its content-related flag, and the currently
    /// selected salt. The retained entry is updated to the new
    /// ids so a second correction still verifies.
    ///
    /// # Errors
    /// [`ProtoError::InvalidFrame`] if the message is not
    /// retained or ids overflow; [`ProtoError::NoValidSalt`] if
    /// no salt is valid at `now`.
    pub fn prepare_resend(
        &mut self,
        bad_msg_id: i64,
        local_unix: Duration,
        salts: &SaltStore,
        now: i64,
    ) -> Result<(i64, i32, i64, Bytes), ProtoError> {
        let index = self
            .sent
            .iter()
            .position(|held| held.msg_id == bad_msg_id)
            .ok_or(ProtoError::InvalidFrame)?;
        let salt = salts.select(now).ok_or(ProtoError::NoValidSalt)?;
        let content_related = self.sent[index].content_related;
        let msg_id = self.next_msg_id(local_unix)?;
        let seq_no = self.next_seq_no(content_related)?;
        let held = &mut self.sent[index];
        held.msg_id = msg_id;
        held.seq_no = seq_no;
        Ok((msg_id, seq_no, salt, held.body.clone()))
    }

    /// Apply a `bad_msg_notification` body. Codes 16/17 correct
    /// the time offset from the notification's own server
    /// `msg_id`, only when `bad_msg_id` was actually sent;
    /// monotonic `msg_id` and `seq_no` are preserved by
    /// construction. Returns the new offset when corrected.
    /// Unknown codes and unverified ids change nothing.
    ///
    /// # Errors
    /// [`ProtoError::InvalidFrame`] on a malformed body.
    pub fn apply_bad_msg(
        &mut self,
        body: &[u8],
        notification_msg_id: i64,
        local_unix: Duration,
    ) -> Result<Option<i64>, ProtoError> {
        if body.len() != 20 || read_u32(body, 0) != BAD_MSG_NOTIFICATION_ID {
            return Err(ProtoError::InvalidFrame);
        }
        let bad_msg_id = read_i64(body, 4);
        let error_code = read_i32(body, 16);
        if !matches!(error_code, 16 | 17) || !self.was_sent(bad_msg_id) {
            return Ok(None);
        }
        // The high word is an unsigned Unix timestamp.
        let server_secs = i64::try_from(notification_msg_id.cast_unsigned() >> 32)
            .map_err(|_| ProtoError::InvalidFrame)?;
        let local_secs =
            i64::try_from(local_unix.as_secs()).map_err(|_| ProtoError::InvalidFrame)?;
        self.time_offset_seconds = server_secs - local_secs;
        Ok(Some(self.time_offset_seconds))
    }

    /// Apply a `bad_server_salt` body: adopt `new_server_salt`
    /// only when `bad_msg_id` was actually sent and the code is
    /// 48. Returns the salts to persist when adopted; an
    /// unverified reply changes nothing.
    ///
    /// # Errors
    /// [`ProtoError::InvalidFrame`] on a malformed body.
    pub fn apply_bad_server_salt(
        &mut self,
        body: &[u8],
        salts: &mut SaltStore,
        now: i64,
    ) -> Result<Option<Vec<FutureSalt>>, ProtoError> {
        if body.len() != 28 || read_u32(body, 0) != BAD_SERVER_SALT_ID {
            return Err(ProtoError::InvalidFrame);
        }
        let bad_msg_id = read_i64(body, 4);
        let error_code = read_i32(body, 16);
        let new_salt = read_i64(body, 20);
        if error_code != 48 || !self.was_sent(bad_msg_id) {
            return Ok(None);
        }
        Ok(Some(salts.adopt_server_salt(new_salt, now)))
    }

    /// Apply a `new_session_created` body: adopt `server_salt`
    /// only when `first_msg_id` matches this session's first
    /// sent id and `unique_id` is not a replay. Returns
    /// `(unique_id, salts_to_persist)` when adopted.
    ///
    /// # Errors
    /// [`ProtoError::InvalidFrame`] on a malformed body.
    pub fn apply_new_session_created(
        &mut self,
        body: &[u8],
        salts: &mut SaltStore,
        now: i64,
    ) -> Result<Option<(i64, Vec<FutureSalt>)>, ProtoError> {
        if body.len() != 28 || read_u32(body, 0) != NEW_SESSION_CREATED_ID {
            return Err(ProtoError::InvalidFrame);
        }
        let first_msg_id = read_i64(body, 4);
        let unique_id = read_i64(body, 12);
        let server_salt = read_i64(body, 20);
        if self.first_msg_id != Some(first_msg_id)
            || self.seen_new_session_unique_ids.contains(&unique_id)
        {
            return Ok(None);
        }
        if self.seen_new_session_unique_ids.len() >= MAX_RETAINED_SENT {
            self.seen_new_session_unique_ids.pop_front();
        }
        self.seen_new_session_unique_ids.push_back(unique_id);
        Ok(Some((unique_id, salts.adopt_server_salt(server_salt, now))))
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    const NOW: i64 = 1_700_000_000;

    fn salt(since: i64, until: i64, value: i64) -> FutureSalt {
        FutureSalt {
            valid_since: since,
            valid_until: until,
            salt: value,
        }
    }

    fn future_salts_body(req_msg_id: i64, salts: &[FutureSalt]) -> Vec<u8> {
        let mut body = Vec::new();
        body.extend_from_slice(&FUTURE_SALTS_ID.to_le_bytes());
        body.extend_from_slice(&req_msg_id.to_le_bytes());
        body.extend_from_slice(&i32::try_from(NOW).unwrap().to_le_bytes());
        body.extend_from_slice(&0x1cb5_c415u32.to_le_bytes());
        body.extend_from_slice(&i32::try_from(salts.len()).unwrap().to_le_bytes());
        for held in salts {
            body.extend_from_slice(&FUTURE_SALT_ID.to_le_bytes());
            body.extend_from_slice(&i32::try_from(held.valid_since).unwrap().to_le_bytes());
            body.extend_from_slice(&i32::try_from(held.valid_until).unwrap().to_le_bytes());
            body.extend_from_slice(&held.salt.to_le_bytes());
        }
        body
    }

    fn sent(counters: &mut SessionCounters, msg_id: i64, content_related: bool) {
        counters.retain_sent(SentMessage {
            msg_id,
            seq_no: 1,
            content_related,
            body: Bytes::from_static(b"body"),
        });
    }

    #[test]
    fn msg_id_monotonic_and_container_above_inner() {
        let mut counters = SessionCounters::new(0);
        let first = counters
            .next_msg_id(Duration::new(1_700_000_000, 0))
            .unwrap();
        assert_eq!(first % 4, 0);
        assert_ne!(first & 0xffff_ffff, 0);
        // Wall clock backwards: still strictly increasing.
        let second = counters.next_msg_id(Duration::new(1, 0)).unwrap();
        assert!(second > first);
        let inner_max = counters.next_msg_id(Duration::new(1, 0)).unwrap();
        let container = counters
            .next_container_msg_id(Duration::new(1, 0), inner_max)
            .unwrap();
        assert!(container > inner_max);
        assert_eq!(container % 4, 0);
    }

    #[test]
    fn seq_no_content_related_rule() {
        let mut counters = SessionCounters::new(0);
        assert_eq!(counters.next_seq_no(false).unwrap(), 0);
        assert_eq!(counters.next_seq_no(true).unwrap(), 1);
        assert_eq!(counters.next_seq_no(false).unwrap(), 2);
        assert_eq!(counters.next_seq_no(true).unwrap(), 3);
        // Container seq_no >= every inner seq_no, even.
        assert_eq!(counters.container_seq_no().unwrap(), 4);
        assert_eq!(counters.next_seq_no(true).unwrap(), 5);
    }

    #[test]
    fn salt_selection_windows_and_grace() {
        let store = SaltStore::new(
            111,
            vec![
                salt(NOW - 1800, NOW, 1),
                salt(NOW, NOW + 1800, 2),
                salt(NOW + 1800, NOW + 3600, 3),
            ],
        )
        .unwrap();
        assert_eq!(store.select(NOW), Some(2));
        assert_eq!(store.select(NOW + 1800), Some(3));
        assert_eq!(store.select(NOW + 3600), None);
        // Inbound: current and future-in-window accepted, old
        // within grace accepted, old past grace rejected.
        assert!(store.accepts_inbound(2, NOW));
        assert!(store.accepts_inbound(1, NOW + 1799));
        assert!(!store.accepts_inbound(1, NOW + 1800));
        assert!(!store.accepts_inbound(99, NOW));
        // Fetch due when nothing covers now+900.
        assert!(!store.fetch_due(NOW));
        assert!(store.fetch_due(NOW + 2701));
    }

    #[test]
    fn salt_restore_validation_and_fallback() {
        assert!(SaltStore::new(1, vec![salt(NOW, NOW, 2)]).is_err());
        assert!(SaltStore::new(1, vec![salt(NOW, NOW + 3601, 2)]).is_err());
        let many: Vec<FutureSalt> = (0..129).map(|i| salt(NOW, NOW + 60, i)).collect();
        assert!(SaltStore::new(1, many).is_err());
        // Empty restore: initial salt is the open fallback and a
        // fetch is due immediately.
        let store = SaltStore::new(777, Vec::new()).unwrap();
        assert_eq!(store.select(NOW), Some(777));
        assert!(store.accepts_inbound(777, NOW));
        assert!(store.fetch_due(NOW));
    }

    #[test]
    fn future_salts_requires_matching_request() {
        let mut store = SaltStore::new(111, Vec::new()).unwrap();
        let body = future_salts_body(42, &[salt(NOW, NOW + 1800, 5)]);
        // No pending fetch: unverified reply adopts nothing.
        assert!(store.accept_future_salts(&body).is_err());
        assert_eq!(store.select(NOW), Some(111));
        let request = store.begin_fetch(42).unwrap();
        assert_eq!(&request[..4], &GET_FUTURE_SALTS_ID.to_le_bytes());
        // Wrong req_msg_id: rejected, state unchanged.
        let wrong = future_salts_body(43, &[salt(NOW, NOW + 1800, 5)]);
        assert!(store.accept_future_salts(&wrong).is_err());
        assert_eq!(store.select(NOW), Some(111));
        // Matching reply: adopted and returned for persistence.
        let persisted = store.accept_future_salts(&body).unwrap();
        assert_eq!(persisted.len(), 1);
        assert_eq!(store.select(NOW), Some(5));
        assert!(!store.accepts_inbound(111, NOW));
    }

    #[test]
    fn future_salts_invalid_window_dropped_whole() {
        let mut store = SaltStore::new(111, Vec::new()).unwrap();
        store.begin_fetch(42).unwrap();
        let body = future_salts_body(42, &[salt(NOW, NOW + 1800, 5), salt(NOW, NOW, 6)]);
        assert!(store.accept_future_salts(&body).is_err());
        assert_eq!(store.select(NOW), Some(111));
        assert_eq!(store.salts().len(), 0);
    }

    #[test]
    fn bad_server_salt_only_for_sent_message() {
        let mut counters = SessionCounters::new(0);
        let mut store = SaltStore::new(111, Vec::new()).unwrap();
        let mut body = Vec::new();
        body.extend_from_slice(&BAD_SERVER_SALT_ID.to_le_bytes());
        body.extend_from_slice(&999i64.to_le_bytes());
        body.extend_from_slice(&1i32.to_le_bytes());
        body.extend_from_slice(&48i32.to_le_bytes());
        body.extend_from_slice(&222i64.to_le_bytes());
        // Never sent 999: unverified, salt unchanged.
        assert_eq!(
            counters
                .apply_bad_server_salt(&body, &mut store, NOW)
                .unwrap(),
            None
        );
        assert_eq!(store.select(NOW), Some(111));
        sent(&mut counters, 999, true);
        let persisted = counters
            .apply_bad_server_salt(&body, &mut store, NOW)
            .unwrap();
        assert!(persisted.is_some());
        assert_eq!(store.select(NOW), Some(222));
    }

    #[test]
    fn new_session_created_verification_and_replay() {
        let mut counters = SessionCounters::new(0);
        let first = counters
            .next_msg_id(Duration::new(1_700_000_000, 0))
            .unwrap();
        let mut store = SaltStore::new(111, Vec::new()).unwrap();
        let make = |first_msg_id: i64, unique_id: i64, server_salt: i64| {
            let mut body = Vec::new();
            body.extend_from_slice(&NEW_SESSION_CREATED_ID.to_le_bytes());
            body.extend_from_slice(&first_msg_id.to_le_bytes());
            body.extend_from_slice(&unique_id.to_le_bytes());
            body.extend_from_slice(&server_salt.to_le_bytes());
            body
        };
        // Wrong first_msg_id: no adoption.
        assert_eq!(
            counters
                .apply_new_session_created(&make(first + 4, 1, 222), &mut store, NOW)
                .unwrap(),
            None
        );
        assert_eq!(store.select(NOW), Some(111));
        // Verified: adopted.
        assert!(
            counters
                .apply_new_session_created(&make(first, 1, 222), &mut store, NOW)
                .unwrap()
                .is_some()
        );
        assert_eq!(store.select(NOW), Some(222));
        // Replay of the same unique_id: no change.
        assert_eq!(
            counters
                .apply_new_session_created(&make(first, 1, 333), &mut store, NOW)
                .unwrap(),
            None
        );
        assert_eq!(store.select(NOW), Some(222));
    }

    #[test]
    fn bad_msg_time_correction_preserves_monotonicity() {
        let mut counters = SessionCounters::new(0);
        let local = Duration::new(1_700_000_000, 0);
        let first = counters.next_msg_id(local).unwrap();
        sent(&mut counters, first, true);
        assert_eq!(counters.next_seq_no(true).unwrap(), 1);
        let make = |bad_msg_id: i64, code: i32| {
            let mut body = Vec::new();
            body.extend_from_slice(&BAD_MSG_NOTIFICATION_ID.to_le_bytes());
            body.extend_from_slice(&bad_msg_id.to_le_bytes());
            body.extend_from_slice(&1i32.to_le_bytes());
            body.extend_from_slice(&code.to_le_bytes());
            body
        };
        // Notification msg_id carries server time 600s behind.
        let notification = ((1_700_000_000i64 - 600) << 32) | 1;
        // Unverified bad_msg_id: ignored.
        assert_eq!(
            counters
                .apply_bad_msg(&make(12345, 17), notification, local)
                .unwrap(),
            None
        );
        assert_eq!(counters.time_offset_seconds(), 0);
        // Verified 17: offset corrected backwards.
        assert_eq!(
            counters
                .apply_bad_msg(&make(first, 17), notification, local)
                .unwrap(),
            Some(-600)
        );
        // Next msg_id still above the previous, seq_no unmoved.
        let next = counters.next_msg_id(local).unwrap();
        assert!(next > first);
        assert_eq!(counters.next_seq_no(false).unwrap(), 2);
    }

    #[test]
    fn resend_gets_fresh_ids_and_valid_salt() {
        let mut counters = SessionCounters::new(0);
        let local = Duration::new(1_700_000_000, 0);
        let first = counters.next_msg_id(local).unwrap();
        sent(&mut counters, first, true);
        let store = SaltStore::new(0, vec![salt(NOW, NOW + 1800, 42)]).unwrap();
        let (msg_id, seq_no, used_salt, body) =
            counters.prepare_resend(first, local, &store, NOW).unwrap();
        assert!(msg_id > first);
        assert_eq!(seq_no, 1);
        assert_eq!(used_salt, 42);
        assert_eq!(&body[..], b"body");
        // Unknown message cannot resend.
        assert!(counters.prepare_resend(777, local, &store, NOW).is_err());
        // No valid salt: typed error, nothing sent expired.
        assert_eq!(
            counters.prepare_resend(msg_id, local, &store, NOW + 3600),
            Err(ProtoError::NoValidSalt)
        );
    }

    #[test]
    fn retention_evicts_oldest_with_report() {
        let mut counters = SessionCounters::new(0);
        let mut evicted_total = 0;
        for id in 0..1029i64 {
            evicted_total += counters
                .retain_sent(SentMessage {
                    msg_id: id * 4,
                    seq_no: 0,
                    content_related: false,
                    body: Bytes::from_static(b"x"),
                })
                .len();
        }
        assert_eq!(evicted_total, 5);
        assert!(!counters.was_sent(0));
        assert!(counters.was_sent(1028 * 4));
    }
    #[test]
    fn inbound_dedup_duplicate_old_and_eviction() {
        let mut counters = SessionCounters::new(0);
        assert!(counters.check_inbound_msg_id(100).is_err());
        counters.check_inbound_msg_id(101).unwrap();
        assert!(counters.check_inbound_msg_id(101).is_err());
        for i in 0..1024i64 {
            counters.check_inbound_msg_id(1000 + i * 2 + 1).unwrap();
        }
        // 101 evicted as lowest; replay still rejected as too old.
        assert!(counters.check_inbound_msg_id(101).is_err());
        assert!(counters.check_inbound_msg_id(1001).is_err());
    }

    #[test]
    fn invalid_or_empty_future_salts_allows_retry() {
        let mut store = SaltStore::new(111, Vec::new()).unwrap();
        store.begin_fetch(42).unwrap();
        let bad = future_salts_body(42, &[salt(NOW, NOW, 5)]);
        assert!(store.accept_future_salts(&bad).is_err());
        // Retry can begin and succeed.
        store.begin_fetch(43).unwrap();
        let empty = future_salts_body(43, &[]);
        assert!(store.accept_future_salts(&empty).is_err());
        assert_eq!(store.select(NOW), Some(111));
        store.begin_fetch(44).unwrap();
        // Lost reply: cancel frees the fetch.
        store.cancel_fetch();
        store.begin_fetch(45).unwrap();
        let good = future_salts_body(45, &[salt(NOW, NOW + 1800, 5)]);
        assert!(store.accept_future_salts(&good).is_ok());
        assert_eq!(store.select(NOW), Some(5));
    }

    #[test]
    fn expired_only_future_salts_keeps_fallback_and_retry() {
        let mut store = SaltStore::new(111, Vec::new()).unwrap();
        store.begin_fetch(42).unwrap();
        // Verified reply, valid window, but expired past grace
        // at reply time: committing it would empty the store
        // and clear the fallback, leaving no exit.
        let expired = future_salts_body(42, &[salt(NOW - 3600, NOW - 1800, 5)]);
        assert!(store.accept_future_salts(&expired).is_err());
        assert_eq!(store.select(NOW), Some(111));
        assert_eq!(store.newest_expired(NOW), Some(111));
        // Future-only reply has the same shape until it opens.
        store.begin_fetch(43).unwrap();
        let future = future_salts_body(43, &[salt(NOW + 3600, NOW + 5400, 6)]);
        assert!(store.accept_future_salts(&future).is_err());
        assert_eq!(store.select(NOW), Some(111));
        // Retry can begin and succeed.
        store.begin_fetch(44).unwrap();
        let good = future_salts_body(44, &[salt(NOW, NOW + 1800, 7)]);
        assert!(store.accept_future_salts(&good).is_ok());
        assert_eq!(store.select(NOW), Some(7));
    }

    #[test]
    fn adopt_same_value_replaces_window() {
        let mut store = SaltStore::new(0, vec![salt(NOW - 3600, NOW, 222)]).unwrap();
        let persisted = store.adopt_server_salt(222, NOW);
        assert_eq!(store.select(NOW), Some(222));
        assert_eq!(persisted.len(), 1);
    }

    #[test]
    fn repeated_fetches_stay_bounded() {
        let mut store = SaltStore::new(111, Vec::new()).unwrap();
        for round in 0..10i64 {
            let at = NOW + round * 1800;
            store.begin_fetch(round).unwrap();
            let salts: Vec<FutureSalt> = (0..64)
                .map(|i| salt(at, at + 1800, round * 1000 + i))
                .collect();
            let mut body = future_salts_body(round, &salts);
            body[12..16].copy_from_slice(&i32::try_from(at).unwrap().to_le_bytes());
            let persisted = store.accept_future_salts(&body).unwrap();
            assert!(persisted.len() <= MAX_SALTS);
        }
        assert!(store.salts().len() <= MAX_SALTS);
    }

    #[test]
    fn fetch_deadline_across_gap() {
        let store = SaltStore::new(
            0,
            vec![salt(NOW, NOW + 1000, 1), salt(NOW + 5000, NOW + 6800, 2)],
        )
        .unwrap();
        assert!(!store.fetch_due(NOW));
        assert_eq!(store.fetch_deadline(NOW), Some(NOW + 100));
    }

    #[test]
    fn debug_redacts_sent_bodies() {
        let mut counters = SessionCounters::new(0);
        counters.retain_sent(SentMessage {
            msg_id: 4,
            seq_no: 1,
            content_related: true,
            body: Bytes::from_static(b"topsecret"),
        });
        let text = format!("{counters:?} {:?}", counters.sent[0]);
        assert!(!text.contains("topsecret"));
        assert!(text.contains("body_len"));
    }
}
