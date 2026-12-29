//! `mgngr-proto`: `MTProto` logic, sans-IO.
//!
//! Time and randomness enter from outside ([`ClockSample`],
//! [`Entropy`]), so everything here is deterministically testable.
//! Task 023 lands `MTProto` 2.0 frame encryption and the single
//! AES-256-IGE implementation in [`encryption`]; the `auth_key`
//! handshake (tasks 017-021) and the `Proto` state machine
//! (tasks 024-026) build on the same contract types defined here
//! (`docs/research/004.md`, `docs/research/005.md`, and the task 022
//! contract in `docs/DECISIONS.md`).
#![forbid(unsafe_code)]

pub mod encryption;

use std::fmt;
use std::time::{Duration, Instant};

/// One clock reading supplied from outside the sans-IO state machine.
///
/// Same definition as the approved `auth_key` contract
/// (`docs/research/004.md`); one type serves handshake and `Proto`.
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
///
/// Same definition as the approved `auth_key` contract
/// (`docs/research/004.md`), name and signature included; there is
/// no second trait and no adapter.
pub trait Entropy: Send {
    /// Fill `buf` completely or fail without partial secret use.
    ///
    /// # Errors
    /// Returns [`EntropyError`] when the source cannot fill `buf`.
    fn try_fill(&mut self, buf: &mut [u8]) -> Result<(), EntropyError>;
}

/// Named proto errors. No variant carries secret bytes.
///
/// Inbound frame check failures all collapse into the single
/// non-revealing [`ProtoError::InvalidFrame`] (task 022 contract):
/// which check failed is never observable. Local failures are typed
/// separately.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProtoError {
    /// Any inbound frame check failed; deliberately non-revealing.
    InvalidFrame,
    /// Frame or body above its contract cap, rejected before work.
    FrameTooLarge,
    /// A bounded queue is full; nothing was queued or changed.
    QueueFull,
    /// External entropy failed; no partial frame was produced.
    Entropy,
    /// No currently valid salt for an ordinary outbound message.
    NoValidSalt,
    /// Base DC id outside `1..=9999`.
    InvalidDcTarget,
    /// Transport payload `-404`: restart the whole handshake.
    HandshakeRejected404,
    /// Transport payload `-444`: correct target or endpoint first.
    InvalidDcTarget444,
    /// A monotonic clock sample moved backwards.
    ClockWentBackwards,
    /// Inbound handshake `message_id` parity or ordering violation.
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
}

impl fmt::Display for ProtoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            Self::InvalidFrame => "invalid frame",
            Self::FrameTooLarge => "frame above its cap",
            Self::QueueFull => "bounded queue is full",
            Self::Entropy => "entropy source failed",
            Self::NoValidSalt => "no currently valid salt",
            Self::InvalidDcTarget => "invalid DC target",
            Self::HandshakeRejected404 => "handshake rejected by transport payload -404",
            Self::InvalidDcTarget444 => "invalid DC target reported by transport payload -444",
            Self::ClockWentBackwards => "monotonic clock moved backwards",
            Self::InvalidMessageId => "invalid handshake message_id",
            Self::UnexpectedConstructor => "unexpected constructor for waiting state",
            Self::Terminal => "handshake is terminal",
            Self::RetransmitWindowExpired => "retransmission window expired",
            Self::InvalidServerKeys => "invalid server key list",
            Self::InvalidBigIntInput => "big-integer input outside contract",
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
