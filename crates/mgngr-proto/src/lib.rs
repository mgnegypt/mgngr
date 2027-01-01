//! mgngr-proto: `MTProto` logic, sans-IO.
//!
//! Task 017 fixes the `auth_key` handshake contract from
//! `docs/research/004.md`: external entropy and clock, `DcTarget`,
//! named errors without secrets, inbound frame classification with
//! per-state caps, transport payloads `-404`/`-444`, retransmission
//! timing, and redacted secret material. Response-body handling
//! (`pq`/`RSA_PAD`, server DH checks, `dh_gen` completion) lands in
//! tasks 018-020 on top of this contract. Task 023 lands `MTProto`
//! 2.0 frame encryption and the single AES-256-IGE implementation
//! in [`encryption`]; the `Proto` state machine (tasks 024-026)
//! builds on the same contract types defined here
//! (`docs/research/004.md`, `docs/research/005.md`, and the task 022
//! contract in `docs/DECISIONS.md`). Time and randomness enter from
//! outside ([`ClockSample`], [`Entropy`]), so everything here is
//! deterministically testable.
#![forbid(unsafe_code)]

pub mod dh_gen;
pub mod encryption;
pub mod handshake;
pub mod pq_rsa;
pub mod server_dh;
pub mod service;
pub mod session;

use std::fmt;
use std::time::{Duration, Instant};

use bytes::Bytes;
use zeroize::Zeroize;

/// Maximum inbound handshake payload, transport header excluded.
/// Source: `docs/research/004.md` frame contract.
pub const MAX_FRAME_LEN: usize = 1024;
/// Response deadline for one query before identical retransmission.
pub const RESPONSE_TIMEOUT: Duration = Duration::from_secs(30);
/// No retransmission at or after this long from the first send; the
/// official server response memory ends at ten minutes.
pub const RETRANSMIT_WINDOW: Duration = Duration::from_secs(600);
/// Maximum `dh_gen_retry` responses accepted in one handshake.
pub const MAX_DH_GEN_RETRIES: u8 = 3;
/// Maximum `b` candidates sampled per DH attempt, rejects included.
pub const MAX_B_CANDIDATES: u16 = 128;
/// Pollard-Brent evaluation budget for factoring `pq`.
pub const PQ_FACTOR_BUDGET: u32 = 2_000_000;
/// Maximum Pollard-Brent restarts for factoring `pq`.
pub const PQ_FACTOR_RESTARTS: u16 = 128;
/// Maximum trusted RSA keys accepted at handshake construction.
pub const MAX_SERVER_KEYS: usize = 16;
/// Maximum RSA fingerprints accepted in one `resPQ`.
pub const MAX_FINGERPRINTS: usize = 64;

/// One clock reading supplied from outside the sans-IO state machine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClockSample {
    /// Monotonic reading; must never move backwards within one machine.
    pub monotonic: Instant,
    /// Wall-clock reading since the Unix epoch.
    pub unix: Duration,
}

/// Failure of the external entropy source. Carries no secret bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EntropyError;

impl fmt::Display for EntropyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("entropy source failed")
    }
}

impl std::error::Error for EntropyError {}

/// External randomness. Production implementations are a CSPRNG;
/// deterministic implementations belong in tests only.
pub trait Entropy: Send {
    /// Fill `buf` completely or fail without partial secret use.
    ///
    /// # Errors
    /// Returns [`EntropyError`] when the source cannot fill `buf`.
    fn try_fill(&mut self, buf: &mut [u8]) -> Result<(), EntropyError>;
}

/// Named proto errors. No variant carries secret bytes.
///
/// Inbound encrypted-frame check failures all collapse into the
/// single non-revealing [`ProtoError::InvalidFrame`] (task 022
/// contract): which check failed is never observable. Local
/// failures are typed separately.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProtoError {
    /// Base DC id outside `1..=9999`.
    InvalidDcTarget,
    /// Transport payload `-404`: restart the whole handshake.
    HandshakeRejected404,
    /// Transport payload `-444`: correct target or endpoint first.
    InvalidDcTarget444,
    /// External entropy failed.
    Entropy,
    /// A monotonic clock sample moved backwards.
    ClockWentBackwards,
    /// Inbound payload above the general or per-state cap.
    FrameTooLarge,
    /// Structurally invalid inbound payload.
    InvalidFrame,
    /// Inbound `message_id` parity or ordering violation.
    InvalidMessageId,
    /// Constructor not expected in the current waiting state.
    UnexpectedConstructor,
    /// Input or timeout offered after a terminal state.
    Terminal,
    /// Ten-minute retransmission window expired.
    RetransmitWindowExpired,
    /// Server key list empty, oversized, duplicated, or malformed.
    InvalidServerKeys,
    /// Big-integer input outside the fixed 2048-bit contract.
    InvalidBigIntInput,
    /// A bounded queue is full; nothing was queued or changed.
    QueueFull,
    /// No currently valid salt for an ordinary outbound message.
    NoValidSalt,
}

impl fmt::Display for ProtoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            Self::InvalidDcTarget => "invalid DC target",
            Self::HandshakeRejected404 => "handshake rejected by transport payload -404",
            Self::InvalidDcTarget444 => "invalid DC target reported by transport payload -444",
            Self::Entropy => "entropy source failed",
            Self::ClockWentBackwards => "monotonic clock moved backwards",
            Self::FrameTooLarge => "frame above its cap",
            Self::InvalidFrame => "invalid frame",
            Self::InvalidMessageId => "invalid handshake message_id",
            Self::UnexpectedConstructor => "unexpected constructor for waiting state",
            Self::Terminal => "handshake is terminal",
            Self::RetransmitWindowExpired => "retransmission window expired",
            Self::InvalidServerKeys => "invalid server key list",
            Self::InvalidBigIntInput => "big-integer input outside contract",
            Self::QueueFull => "bounded queue is full",
            Self::NoValidSalt => "no currently valid salt",
        };
        f.write_str(text)
    }
}

impl std::error::Error for ProtoError {}

impl From<EntropyError> for ProtoError {
    fn from(_: EntropyError) -> Self {
        Self::Entropy
    }
}

/// A DC identity before wire encoding: base id, environment, and
/// media (non-CDN) flag. Raw encoded ids are never accepted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DcTarget {
    id: u16,
    test: bool,
    media_non_cdn: bool,
}

impl DcTarget {
    /// Build a target from a base id in `1..=9999`.
    ///
    /// # Errors
    /// Returns [`ProtoError::InvalidDcTarget`] outside that range.
    pub fn new(id: u16, test: bool, media_non_cdn: bool) -> Result<Self, ProtoError> {
        if !(1..=9999).contains(&id) {
            return Err(ProtoError::InvalidDcTarget);
        }
        Ok(Self {
            id,
            test,
            media_non_cdn,
        })
    }

    /// Base DC id, unencoded.
    #[must_use]
    pub fn id(self) -> u16 {
        self.id
    }

    /// Whether this is the test environment.
    #[must_use]
    pub fn test(self) -> bool {
        self.test
    }

    /// Whether this is a media (non-CDN) endpoint.
    #[must_use]
    pub fn media_non_cdn(self) -> bool {
        self.media_non_cdn
    }

    /// The only wire encoding: `sign * (id + test * 10000)`, negative
    /// only for media non-CDN. CDN targets stay positive here.
    #[must_use]
    pub fn encoded_dc_id(self) -> i32 {
        let magnitude = i32::from(self.id) + if self.test { 10_000 } else { 0 };
        if self.media_non_cdn {
            -magnitude
        } else {
            magnitude
        }
    }
}

/// States in which the handshake waits for exactly one response.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WaitingState {
    /// Waiting for `resPQ`.
    ResPq,
    /// Waiting for `server_DH_params_ok`.
    ServerDhParams,
    /// Waiting for one `dh_gen_*` answer.
    DhGen,
}

impl WaitingState {
    /// Every waiting state, for exhaustive contract tests.
    pub const ALL: [Self; 3] = [Self::ResPq, Self::ServerDhParams, Self::DhGen];

    /// Maximum TL body length accepted in this state.
    #[must_use]
    pub fn max_body_len(self) -> usize {
        match self {
            Self::ResPq => 568,
            Self::ServerDhParams => 632,
            Self::DhGen => 52,
        }
    }

    fn accepts_constructor(self, constructor: u32) -> bool {
        // Constructor ids from schema/mtproto.tl (official schema).
        match self {
            Self::ResPq => constructor == 0x0516_2463,
            Self::ServerDhParams => constructor == 0xd0e8_075c,
            Self::DhGen => matches!(constructor, 0x3bcb_f734 | 0x46dc_1fb9 | 0xa69d_ae02),
        }
    }
}

/// A validated inbound envelope. Body parsing belongs to tasks
/// 018-020; this type only proves the frame contract.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InboundFrame<'a> {
    /// Server `message_id`, `mod 4 == 1` and strictly increasing.
    pub message_id: i64,
    /// TL constructor id of the body.
    pub constructor: u32,
    /// TL body, constructor included, exactly as received.
    pub body: &'a [u8],
}

/// Classify one inbound payload in a waiting state.
///
/// Transport payloads of exactly four bytes (`-404`, `-444`,
/// little-endian) are classified before any TL frame check, in every
/// waiting state. Any other four-byte payload is rejected. Caps are
/// checked before body parsing; `auth_key_id` must be zero, the
/// declared body length must equal the remaining bytes, be positive
/// and divisible by four, and the constructor must match the state.
///
/// # Errors
/// Returns the named [`ProtoError`] for the first violated rule.
/// Every error is terminal for the handshake attempt.
pub fn classify_inbound(
    state: WaitingState,
    frame: &[u8],
    last_message_id: Option<i64>,
) -> Result<InboundFrame<'_>, ProtoError> {
    if frame.len() == 4 {
        let value = i32::from_le_bytes([frame[0], frame[1], frame[2], frame[3]]);
        return Err(match value {
            -404 => ProtoError::HandshakeRejected404,
            -444 => ProtoError::InvalidDcTarget444,
            _ => ProtoError::InvalidFrame,
        });
    }
    if frame.len() > MAX_FRAME_LEN || frame.len() > 20 + state.max_body_len() {
        return Err(ProtoError::FrameTooLarge);
    }
    if frame.len() < 24 {
        return Err(ProtoError::InvalidFrame);
    }
    let auth_key_id = i64::from_le_bytes(
        frame[0..8]
            .try_into()
            .map_err(|_| ProtoError::InvalidFrame)?,
    );
    if auth_key_id != 0 {
        return Err(ProtoError::InvalidFrame);
    }
    let message_id = i64::from_le_bytes(
        frame[8..16]
            .try_into()
            .map_err(|_| ProtoError::InvalidFrame)?,
    );
    if message_id.rem_euclid(4) != 1 || last_message_id.is_some_and(|last| message_id <= last) {
        return Err(ProtoError::InvalidMessageId);
    }
    let declared = i32::from_le_bytes(
        frame[16..20]
            .try_into()
            .map_err(|_| ProtoError::InvalidFrame)?,
    );
    let body = &frame[20..];
    if declared <= 0 || declared % 4 != 0 || usize::try_from(declared).ok() != Some(body.len()) {
        return Err(ProtoError::InvalidFrame);
    }
    if state == WaitingState::DhGen && body.len() != 52 {
        return Err(ProtoError::InvalidFrame);
    }
    let constructor = u32::from_le_bytes(
        body[0..4]
            .try_into()
            .map_err(|_| ProtoError::InvalidFrame)?,
    );
    if !state.accepts_constructor(constructor) {
        return Err(ProtoError::UnexpectedConstructor);
    }
    Ok(InboundFrame {
        message_id,
        constructor,
        body,
    })
}

/// Next outbound `message_id` from a wall-clock sample: seconds in
/// the high half, sub-second nanoseconds aligned down to a multiple
/// of four and never zero, strictly above `last` by at least four
/// even if the wall clock moved backwards.
///
/// # Errors
/// Returns [`ProtoError::InvalidFrame`] only if the sample cannot
/// fit an `i64` message id.
pub fn next_message_id(unix: Duration, last: Option<i64>) -> Result<i64, ProtoError> {
    // Seconds must fit the signed high half; at or after 2^31 the
    // shifted value would wrap instead of naming a future id.
    if unix.as_secs() >= 1 << 31 {
        return Err(ProtoError::InvalidFrame);
    }
    let secs = i64::try_from(unix.as_secs()).map_err(|_| ProtoError::InvalidFrame)?;
    let mut fraction = i64::from(unix.subsec_nanos() & !3);
    if fraction == 0 {
        fraction = 4;
    }
    let candidate = secs
        .checked_shl(32)
        .and_then(|high| high.checked_add(fraction))
        .ok_or(ProtoError::InvalidFrame)?;
    Ok(match last {
        Some(last) if candidate <= last => last.checked_add(4).ok_or(ProtoError::InvalidFrame)?,
        _ => candidate,
    })
}

/// Retransmission timing for one query frame. The identical frame is
/// resent every [`RESPONSE_TIMEOUT`]; at [`RETRANSMIT_WINDOW`] from
/// the first send the attempt is terminal.
#[derive(Debug)]
pub struct RetransmitTimer {
    frame: Bytes,
    first_sent: Instant,
    next_deadline: Instant,
    last_seen: Instant,
    terminal: bool,
}

impl RetransmitTimer {
    /// Start timing `frame`, first sent at `now`.
    #[must_use]
    pub fn new(frame: Bytes, now: Instant) -> Self {
        Self {
            frame,
            first_sent: now,
            next_deadline: now + RESPONSE_TIMEOUT,
            last_seen: now,
            terminal: false,
        }
    }

    /// Next retransmission deadline, or `None` once terminal.
    #[must_use]
    pub fn poll_timeout(&self) -> Option<Instant> {
        if self.terminal {
            None
        } else {
            Some(self.next_deadline)
        }
    }

    /// Handle a clock tick. Before the deadline nothing is resent;
    /// at or after it the identical frame is returned once per call.
    ///
    /// # Errors
    /// [`ProtoError::ClockWentBackwards`] if `now` precedes the last
    /// sample, [`ProtoError::RetransmitWindowExpired`] at or after
    /// ten minutes from the first send, [`ProtoError::Terminal`]
    /// after either terminal outcome.
    pub fn handle_timeout(&mut self, now: Instant) -> Result<Option<Bytes>, ProtoError> {
        if self.terminal {
            return Err(ProtoError::Terminal);
        }
        if now < self.last_seen {
            self.terminal = true;
            return Err(ProtoError::ClockWentBackwards);
        }
        self.last_seen = now;
        if now >= self.first_sent + RETRANSMIT_WINDOW {
            self.terminal = true;
            return Err(ProtoError::RetransmitWindowExpired);
        }
        if now < self.next_deadline {
            return Ok(None);
        }
        while self.next_deadline <= now {
            self.next_deadline += RESPONSE_TIMEOUT;
        }
        Ok(Some(self.frame.clone()))
    }
}

/// Fixed-size secret bytes: redacted `Debug`, zeroized on drop, no
/// `Clone` or `Copy`.
pub struct SecretArray<const N: usize> {
    bytes: [u8; N],
}

impl<const N: usize> SecretArray<N> {
    /// Wrap secret bytes, taking ownership of the only copy.
    #[must_use]
    pub fn new(bytes: [u8; N]) -> Self {
        Self { bytes }
    }

    /// Borrow the secret bytes.
    #[must_use]
    pub fn as_slice(&self) -> &[u8; N] {
        &self.bytes
    }

    /// Mutably borrow the secret bytes for in-place work.
    pub fn as_mut_slice(&mut self) -> &mut [u8; N] {
        &mut self.bytes
    }

    /// Zeroize the secret now, before drop.
    pub fn wipe(&mut self) {
        self.bytes.zeroize();
    }
}

impl<const N: usize> fmt::Debug for SecretArray<N> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "SecretArray<{N}>(<redacted>)")
    }
}

impl<const N: usize> Drop for SecretArray<N> {
    fn drop(&mut self) {
        self.bytes.zeroize();
    }
}

/// Completed handshake material, moved by ownership only: no
/// `Clone` or `Copy`, redacted `Debug`, zeroized on drop.
pub struct AuthKeyMaterial {
    target: DcTarget,
    auth_key: [u8; 256],
    server_salt: i64,
    server_time_offset_seconds: i64,
}

impl AuthKeyMaterial {
    // Constructed by task 020 when dh_gen_ok is verified.
    #[allow(dead_code)]
    pub(crate) fn new(
        target: DcTarget,
        auth_key: [u8; 256],
        server_salt: i64,
        server_time_offset_seconds: i64,
    ) -> Self {
        Self {
            target,
            auth_key,
            server_salt,
            server_time_offset_seconds,
        }
    }

    /// DC this key belongs to, environment included.
    #[must_use]
    pub fn target(&self) -> DcTarget {
        self.target
    }

    /// The 256-byte auth key, big-endian.
    #[must_use]
    pub fn auth_key(&self) -> &[u8; 256] {
        &self.auth_key
    }

    /// Initial server salt.
    #[must_use]
    pub fn server_salt(&self) -> i64 {
        self.server_salt
    }

    /// Server time minus local unix time, in seconds.
    #[must_use]
    pub fn server_time_offset_seconds(&self) -> i64 {
        self.server_time_offset_seconds
    }
}

impl fmt::Debug for AuthKeyMaterial {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AuthKeyMaterial")
            .field("target", &self.target)
            .field("auth_key", &"<redacted>")
            .field("server_salt", &"<redacted>")
            .field(
                "server_time_offset_seconds",
                &self.server_time_offset_seconds,
            )
            .finish()
    }
}

impl Drop for AuthKeyMaterial {
    fn drop(&mut self) {
        self.auth_key.zeroize();
        self.server_salt.zeroize();
    }
}

/// A trusted RSA public key supplied by the caller, never taken
/// from the wire. Production keys come from `docs/server-info.md`.
#[derive(Clone, PartialEq, Eq)]
pub struct RsaPublicKey {
    modulus: [u8; 256],
    exponent: Vec<u8>,
    fingerprint: i64,
}

impl RsaPublicKey {
    /// Validate a 2048-bit odd modulus with its top bit set and a
    /// shortest-form odd exponent of 1 to 8 bytes, at least 3, and
    /// compute the key fingerprint: the low 64 bits of SHA1 over
    /// the bare TL form `rsa_public_key n:string e:string`, read
    /// as a little-endian `i64` from the last eight digest bytes.
    ///
    /// # Errors
    /// Returns [`ProtoError::InvalidServerKeys`] on any violation.
    pub fn new(modulus: [u8; 256], exponent: &[u8]) -> Result<Self, ProtoError> {
        if modulus[0] & 0x80 == 0
            || modulus[255] % 2 == 0
            || exponent.is_empty()
            || exponent.len() > 8
            || exponent[0] == 0
            || exponent[exponent.len() - 1] % 2 == 0
            || (exponent.len() == 1 && exponent[0] < 3)
        {
            return Err(ProtoError::InvalidServerKeys);
        }
        let fingerprint = rsa_fingerprint(&modulus, exponent);
        Ok(Self {
            modulus,
            exponent: exponent.to_vec(),
            fingerprint,
        })
    }

    /// Modulus, big-endian, 256 bytes.
    #[must_use]
    pub fn modulus(&self) -> &[u8; 256] {
        &self.modulus
    }

    /// Exponent, big-endian, shortest form.
    #[must_use]
    pub fn exponent(&self) -> &[u8] {
        &self.exponent
    }

    /// Fingerprint matched against `resPQ`
    /// `server_public_key_fingerprints`.
    #[must_use]
    pub fn fingerprint(&self) -> i64 {
        self.fingerprint
    }
}

/// SHA1 fingerprint of a trusted RSA key over its bare TL form.
/// `n` is always the 256-byte long form; `e` is 1 to 8 bytes, so
/// always the short form. Both carry zero padding to a multiple
/// of four, per TL binary data serialization.
fn rsa_fingerprint(modulus: &[u8; 256], exponent: &[u8]) -> i64 {
    use sha1::{Digest, Sha1};

    let mut hasher = Sha1::new();
    hasher.update([254]);
    hasher.update([0, 1, 0]); // 256 as a 3-byte little-endian length
    hasher.update(modulus);
    // 4 + 256 is already a multiple of four: no padding for `n`.
    hasher.update([u8::try_from(exponent.len()).unwrap_or(0)]);
    hasher.update(exponent);
    let padding = (4 - (1 + exponent.len()) % 4) % 4;
    hasher.update([0u8; 3][..padding].as_ref());
    let digest = hasher.finalize();
    let mut low = [0u8; 8];
    low.copy_from_slice(&digest[12..20]);
    i64::from_le_bytes(low)
}

impl fmt::Debug for RsaPublicKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "RsaPublicKey(modulus: 256 bytes, exponent: {} bytes)",
            self.exponent.len()
        )
    }
}

/// Validate the trusted key list: 1 to [`MAX_SERVER_KEYS`] keys, no
/// duplicate fingerprints, so a `resPQ` fingerprint names exactly
/// one trusted key.
///
/// # Errors
/// Returns [`ProtoError::InvalidServerKeys`] on any violation.
pub fn validate_server_keys(keys: &[RsaPublicKey]) -> Result<(), ProtoError> {
    if keys.is_empty() || keys.len() > MAX_SERVER_KEYS {
        return Err(ProtoError::InvalidServerKeys);
    }
    for (index, key) in keys.iter().enumerate() {
        if keys[..index]
            .iter()
            .any(|earlier| earlier.fingerprint == key.fingerprint)
        {
            return Err(ProtoError::InvalidServerKeys);
        }
    }
    Ok(())
}

/// Fixed-precision modular exponentiation on the chosen big-integer
/// library (`crypto-bigint`, see `docs/DECISIONS.md`). Inputs are
/// big-endian, at most 256 bytes; the modulus must be odd. The
/// library `pow` drops its ladder intermediates unzeroized, so the
/// ladder runs here over the library Montgomery multiplication:
/// every owned intermediate is zeroized before it is dropped, the
/// multiplication scratch is zeroized by the library `zeroize`
/// feature, and the exponent copy is zeroized before returning.
/// `out` receives exactly 256 big-endian bytes.
// Used by tasks 018 (RSA) and 020 (DH); contract-tested here.
#[allow(dead_code)]
pub(crate) fn pow_mod_be(
    base: &[u8],
    exponent: &[u8],
    modulus: &[u8],
    out: &mut [u8; 256],
) -> Result<(), ProtoError> {
    use crypto_bigint::modular::{BoxedMontyForm, BoxedMontyParams};
    use crypto_bigint::{BoxedUint, Choice, CtAssign, Odd};

    if base.is_empty()
        || base.len() > 256
        || exponent.is_empty()
        || exponent.len() > 256
        || modulus.is_empty()
        || modulus.len() > 256
        || modulus[modulus.len() - 1] % 2 == 0
    {
        return Err(ProtoError::InvalidBigIntInput);
    }
    let base = BoxedUint::from_be_slice(base, 2048).map_err(|_| ProtoError::InvalidBigIntInput)?;
    let mut exponent =
        BoxedUint::from_be_slice(exponent, 2048).map_err(|_| ProtoError::InvalidBigIntInput)?;
    let modulus =
        BoxedUint::from_be_slice(modulus, 2048).map_err(|_| ProtoError::InvalidBigIntInput)?;
    let modulus = Odd::new(modulus)
        .into_option()
        .ok_or(ProtoError::InvalidBigIntInput)?;
    // Constant-time ladder over all 2048 exponent bits: square,
    // multiply, and select by the bit with no branch on it. Each
    // step replaces an owned form only after zeroizing the old
    // one, so no secret-derived intermediate reaches the allocator
    // unwiped; the library zeroize feature wipes its own
    // multiplication scratch on drop.
    let params = BoxedMontyParams::new(modulus);
    let mut base_form = BoxedMontyForm::new(base, &params);
    let mut result_form = BoxedMontyForm::one(&params);
    let mut exponent_bytes = exponent.to_be_bytes();
    exponent.zeroize();
    for byte in &exponent_bytes {
        for shift in (0..8).rev() {
            let squared = result_form.square();
            result_form.zeroize();
            let mut candidate = squared.mul(&base_form);
            result_form = squared;
            let bit = Choice::from((byte >> shift) & 1);
            result_form.ct_assign(&candidate, bit);
            candidate.zeroize();
        }
    }
    exponent_bytes.zeroize();
    let mut result = result_form.retrieve();
    base_form.zeroize();
    result_form.zeroize();
    let mut encoded = result.to_be_bytes();
    result.zeroize();
    if encoded.len() != 256 {
        encoded.zeroize();
        return Err(ProtoError::InvalidBigIntInput);
    }
    out.copy_from_slice(&encoded);
    encoded.zeroize();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(message_id: i64, constructor: u32, body_len: usize) -> Vec<u8> {
        let mut body = vec![0u8; body_len];
        body[0..4].copy_from_slice(&constructor.to_le_bytes());
        let mut frame = Vec::new();
        frame.extend_from_slice(&0i64.to_le_bytes());
        frame.extend_from_slice(&message_id.to_le_bytes());
        frame.extend_from_slice(&i32::try_from(body_len).unwrap_or(0).to_le_bytes());
        frame.extend_from_slice(&body);
        frame
    }

    #[test]
    fn dc_target_encoding() {
        assert_eq!(
            DcTarget::new(2, false, false).map(DcTarget::encoded_dc_id),
            Ok(2)
        );
        assert_eq!(
            DcTarget::new(2, true, false).map(DcTarget::encoded_dc_id),
            Ok(10_002)
        );
        assert_eq!(
            DcTarget::new(2, false, true).map(DcTarget::encoded_dc_id),
            Ok(-2)
        );
        assert_eq!(
            DcTarget::new(2, true, true).map(DcTarget::encoded_dc_id),
            Ok(-10_002)
        );
        assert_eq!(
            DcTarget::new(9999, true, true).map(DcTarget::encoded_dc_id),
            Ok(-19_999)
        );
        assert_eq!(
            DcTarget::new(0, false, false),
            Err(ProtoError::InvalidDcTarget)
        );
        assert_eq!(
            DcTarget::new(10_000, false, false),
            Err(ProtoError::InvalidDcTarget)
        );
    }

    #[test]
    fn transport_payloads_in_every_waiting_state() {
        for state in WaitingState::ALL {
            assert_eq!(
                classify_inbound(state, &(-404i32).to_le_bytes(), None),
                Err(ProtoError::HandshakeRejected404)
            );
            assert_eq!(
                classify_inbound(state, &(-444i32).to_le_bytes(), None),
                Err(ProtoError::InvalidDcTarget444)
            );
            assert_eq!(
                classify_inbound(state, &(-429i32).to_le_bytes(), None),
                Err(ProtoError::InvalidFrame)
            );
        }
    }

    #[test]
    fn frame_contract_and_out_of_order() {
        let good = frame(5, 0x0516_2463, 52);
        let parsed = classify_inbound(WaitingState::ResPq, &good, None);
        assert_eq!(parsed.map(|f| f.message_id), Ok(5));
        // Same constructor in the wrong state is out of order.
        assert_eq!(
            classify_inbound(WaitingState::DhGen, &good, None),
            Err(ProtoError::UnexpectedConstructor)
        );
        // Parity and ordering of message_id.
        assert_eq!(
            classify_inbound(WaitingState::ResPq, &frame(6, 0x0516_2463, 52), None),
            Err(ProtoError::InvalidMessageId)
        );
        assert_eq!(
            classify_inbound(WaitingState::ResPq, &good, Some(5)),
            Err(ProtoError::InvalidMessageId)
        );
        // Declared length lying about the remaining bytes.
        let mut lying = good.clone();
        lying[16..20].copy_from_slice(&56i32.to_le_bytes());
        assert_eq!(
            classify_inbound(WaitingState::ResPq, &lying, None),
            Err(ProtoError::InvalidFrame)
        );
        // Above the per-state cap, and above the general cap.
        assert_eq!(
            classify_inbound(WaitingState::DhGen, &frame(5, 0x3bcb_f734, 56), None),
            Err(ProtoError::FrameTooLarge)
        );
        assert_eq!(
            classify_inbound(
                WaitingState::ServerDhParams,
                &vec![0u8; MAX_FRAME_LEN + 1],
                None
            ),
            Err(ProtoError::FrameTooLarge)
        );
        // dh_gen body must be exactly 52 bytes.
        assert_eq!(
            classify_inbound(WaitingState::DhGen, &frame(5, 0x3bcb_f734, 48), None),
            Err(ProtoError::InvalidFrame)
        );
    }

    #[test]
    fn message_id_generation() {
        let first = next_message_id(Duration::new(1_700_000_000, 0), None);
        assert_eq!(first.map(|id| id % 4), Ok(0));
        assert!(first.is_ok_and(|id| id & 0xffff_ffff != 0));
        // Wall clock backwards still increases by at least four.
        let second = next_message_id(Duration::new(1, 0), first.ok());
        assert_eq!(second, first.map(|id| id + 4));
        // At 2^31 seconds the signed high half would wrap.
        assert_eq!(
            next_message_id(Duration::new(1 << 31, 0), None),
            Err(ProtoError::InvalidFrame)
        );
    }

    #[test]
    fn retransmit_timing() {
        let start = Instant::now();
        let mut timer = RetransmitTimer::new(Bytes::from_static(b"frame"), start);
        assert_eq!(timer.poll_timeout(), Some(start + RESPONSE_TIMEOUT));
        assert_eq!(
            timer.handle_timeout(start + Duration::from_secs(29)),
            Ok(None)
        );
        assert_eq!(
            timer.handle_timeout(start + RESPONSE_TIMEOUT),
            Ok(Some(Bytes::from_static(b"frame")))
        );
        // At ten minutes the window is expired and terminal.
        assert_eq!(
            timer.handle_timeout(start + RETRANSMIT_WINDOW),
            Err(ProtoError::RetransmitWindowExpired)
        );
        assert_eq!(timer.poll_timeout(), None);
        assert_eq!(
            timer.handle_timeout(start + RETRANSMIT_WINDOW),
            Err(ProtoError::Terminal)
        );

        let mut backwards = RetransmitTimer::new(Bytes::from_static(b"x"), start);
        assert_eq!(
            backwards.handle_timeout(start + Duration::from_secs(1)),
            Ok(None)
        );
        assert_eq!(
            backwards.handle_timeout(start),
            Err(ProtoError::ClockWentBackwards)
        );
    }

    #[test]
    fn debug_redacts_secrets() {
        let material = AuthKeyMaterial::new(
            DcTarget::new(2, false, false).unwrap_or(DcTarget {
                id: 2,
                test: false,
                media_non_cdn: false,
            }),
            [0xab; 256],
            0x1122_3344_5566_7788,
            3,
        );
        let text = format!("{material:?}");
        assert!(text.contains("<redacted>"));
        assert!(!text.contains("abab"));
        assert!(!text.contains("1122"));
        let secret = SecretArray::<32>::new([0xcd; 32]);
        let text = format!("{secret:?}");
        assert!(text.contains("<redacted>"));
        assert!(!text.contains("cdcd"));
    }

    #[test]
    fn server_key_validation() {
        let mut modulus = [0u8; 256];
        modulus[0] = 0x80;
        modulus[255] = 1;
        let key = RsaPublicKey::new(modulus, &[1, 0, 1]);
        assert!(key.is_ok());
        // Fingerprint vector: SHA1 over the bare TL form, low 64
        // bits little-endian, computed independently of this code.
        assert_eq!(
            key.as_ref().map(RsaPublicKey::fingerprint),
            Ok(6_884_276_983_759_277_248)
        );
        // Even modulus is rejected at construction, not later in
        // pow_mod after the key is selected by fingerprint.
        let mut even = modulus;
        even[255] = 2;
        assert_eq!(
            RsaPublicKey::new(even, &[3]),
            Err(ProtoError::InvalidServerKeys)
        );
        assert_eq!(
            RsaPublicKey::new([0u8; 256], &[3]),
            Err(ProtoError::InvalidServerKeys)
        );
        assert_eq!(
            RsaPublicKey::new(modulus, &[4]),
            Err(ProtoError::InvalidServerKeys)
        );
        assert_eq!(
            RsaPublicKey::new(modulus, &[0, 3]),
            Err(ProtoError::InvalidServerKeys)
        );
        let key = key.unwrap_or(RsaPublicKey {
            modulus,
            exponent: vec![3],
            fingerprint: 0,
        });
        assert_eq!(
            validate_server_keys(&[]),
            Err(ProtoError::InvalidServerKeys)
        );
        assert_eq!(
            validate_server_keys(&[key.clone(), key]),
            Err(ProtoError::InvalidServerKeys)
        );
    }

    #[test]
    fn pow_mod_contract() {
        let mut out = [0u8; 256];
        // 2^10 mod 1001 = 23.
        assert_eq!(pow_mod_be(&[2], &[10], &[0x03, 0xe9], &mut out), Ok(()));
        assert_eq!(out[255], 23);
        assert!(out[..255].iter().all(|byte| *byte == 0));
        // Exponent zero and a base at or above the modulus.
        assert_eq!(pow_mod_be(&[2], &[0], &[0x03, 0xe9], &mut out), Ok(()));
        assert_eq!(out[255], 1);
        assert_eq!(
            pow_mod_be(&[0x03, 0xea], &[2], &[0x03, 0xe9], &mut out),
            Ok(())
        );
        assert_eq!(out[255], 1);
        // Even modulus and oversized inputs are rejected.
        assert_eq!(
            pow_mod_be(&[2], &[10], &[0x03, 0xe8], &mut out),
            Err(ProtoError::InvalidBigIntInput)
        );
        assert_eq!(
            pow_mod_be(&[2; 257], &[10], &[3], &mut out),
            Err(ProtoError::InvalidBigIntInput)
        );
    }
}
