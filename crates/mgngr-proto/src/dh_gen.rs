//! Task 020: DH completion, `dh_gen` answers, and the initial salt.
//!
//! Implements the `docs/research/004.md` contract for the final
//! handshake step, on top of the verified `server_DH_inner_data`
//! from task 019: sample `b` by rejection from the external
//! [`Entropy`] with a hard candidate cap, compute `g_b` and the
//! candidate `auth_key`, send `client_DH_inner_data` encrypted
//! under the same temporary AES key and IV as task 019, verify the
//! `new_nonce_hash1/2/3` matching the answer kind, retry with a
//! fresh `b` at most [`MAX_DH_GEN_RETRIES`] times, and on
//! `dh_gen_ok` hand out [`AuthKeyMaterial`] by ownership with the
//! initial `server_salt` and the server-time offset. Temporary
//! secrets are wiped on completion, on every error, and on drop;
//! `Debug` is redacted. Binding the material to the encrypted
//! `Proto` state machine is out of scope here.

use std::fmt;
use std::time::Duration;

use bytes::Bytes;
use sha1::{Digest, Sha1};
use zeroize::Zeroize;

use crate::encryption::ige_encrypt;
use crate::server_dh::{ServerDhInner, constant_time_eq, derive_tmp_key_iv, in_strong_bounds};
use crate::{
    AuthKeyMaterial, DcTarget, Entropy, MAX_B_CANDIDATES, MAX_DH_GEN_RETRIES, ProtoError,
    SecretArray, WaitingState, classify_inbound, pow_mod_be,
};

/// `client_DH_inner_data` constructor id from the official schema.
const CLIENT_DH_INNER_DATA: u32 = 0x6643_b654;
/// `set_client_DH_params` constructor id from the official schema.
const SET_CLIENT_DH_PARAMS: u32 = 0xf504_5f1f;
/// `dh_gen_ok` constructor id from the official schema.
const DH_GEN_OK: u32 = 0x3bcb_f734;
/// `dh_gen_retry` constructor id from the official schema.
const DH_GEN_RETRY: u32 = 0x46dc_1fb9;
/// `dh_gen_fail` constructor id from the official schema.
const DH_GEN_FAIL: u32 = 0xa69d_ae02;
/// Inbound `dh_gen_*` message id at most this many seconds ahead
/// of inferred server time. Source: `docs/research/004.md`.
const MAX_MESSAGE_ID_FUTURE_SECONDS: i64 = 30;
/// Inbound `dh_gen_*` message id at most this many seconds behind
/// inferred server time. Source: `docs/research/004.md`.
const MAX_MESSAGE_ID_PAST_SECONDS: i64 = 300;

/// Named task 020 errors. No variant carries secret bytes. Every
/// error except [`DhGenError::InvalidMessageId`] for a locally
/// supplied outbound id is terminal for the handshake attempt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DhGenError {
    /// Transport payload `-404`: restart the whole handshake.
    HandshakeRejected404,
    /// Transport payload `-444`: correct target or endpoint first.
    InvalidDcTarget444,
    /// Envelope or body outside the `dh_gen_*` frame contract.
    InvalidFrame,
    /// Inbound `message_id` parity, ordering, or server-time
    /// window violation, or a locally supplied outbound
    /// `message_id` that is not a positive multiple of four.
    InvalidMessageId,
    /// Answer nonce or server nonce does not match the handshake.
    NonceMismatch,
    /// `new_nonce_hash` does not match the answer kind, including
    /// a hash minted for a different kind.
    NewNonceHashMismatch,
    /// All [`MAX_B_CANDIDATES`] `b` candidates were rejected for
    /// range or `g_b` strength; no modulo fallback was used.
    DhExponentSamplingExhausted,
    /// Verified `dh_gen_fail`: the server rejected the attempt.
    DhGenFailed,
    /// A fourth `dh_gen_retry` arrived; the cap is
    /// [`MAX_DH_GEN_RETRIES`].
    TooManyRetries,
    /// Verified DH parameters do not satisfy the cheap structural
    /// rechecks (generator range, odd top-bit prime, strong
    /// `g_a` bounds).
    InvalidDhParams,
    /// Local unix time cannot form an `i64` server-time offset
    /// without truncation or wrapping.
    InvalidServerTime,
    /// External entropy failed; no partial secret was used.
    Entropy,
    /// Input offered before `start`, after completion, or after a
    /// terminal error.
    Terminal,
}

impl fmt::Display for DhGenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            Self::HandshakeRejected404 => "handshake rejected by transport payload -404",
            Self::InvalidDcTarget444 => "invalid DC target reported by transport payload -444",
            Self::InvalidFrame => "invalid dh_gen frame",
            Self::InvalidMessageId => "invalid dh_gen message_id",
            Self::NonceMismatch => "dh_gen nonce mismatch",
            Self::NewNonceHashMismatch => "new_nonce_hash mismatch for dh_gen answer kind",
            Self::DhExponentSamplingExhausted => "DH exponent sampling exhausted",
            Self::DhGenFailed => "server answered dh_gen_fail",
            Self::TooManyRetries => "dh_gen_retry cap exceeded",
            Self::InvalidDhParams => "invalid verified DH parameters",
            Self::InvalidServerTime => "server-time offset outside i64",
            Self::Entropy => "external entropy failed",
            Self::Terminal => "DH completion is terminal",
        };
        f.write_str(text)
    }
}

impl std::error::Error for DhGenError {}

/// One verified `dh_gen_*` outcome: either the next
/// `set_client_DH_params` frame to send after a retry, or the
/// completed material, moved by ownership only.
// The research 004 contract hands material over unboxed by
// ownership; boxing would add an allocation to the one
// completion path for no caller benefit.
#[allow(clippy::large_enum_variant)]
pub enum DhGenStep {
    /// Send this frame and wait for the next `dh_gen_*` answer.
    Send(Bytes),
    /// `dh_gen_ok` verified; the handshake is complete.
    Done(AuthKeyMaterial),
}

impl fmt::Debug for DhGenStep {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Send(frame) => f
                .debug_tuple("Send")
                .field(&format_args!("{} bytes", frame.len()))
                .finish(),
            Self::Done(material) => f.debug_tuple("Done").field(material).finish(),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    AwaitingStart,
    AwaitingResponse,
    Terminal,
}

/// DH completion state for one handshake attempt, built from the
/// task 019 verified parameters. Owns `new_nonce`, the current
/// `b`, and the candidate `auth_key`; all are wiped on completion,
/// on terminal error, and on drop. No `Clone` or `Copy`.
pub struct DhCompletion {
    target: DcTarget,
    nonce: [u8; 16],
    server_nonce: [u8; 16],
    new_nonce: SecretArray<32>,
    inner: ServerDhInner,
    server_time_offset_seconds: i64,
    state: State,
    retries: u8,
    last_outbound_message_id: i64,
    exponent: SecretArray<256>,
    auth_key: SecretArray<256>,
    aux_hash: [u8; 8],
}

impl DhCompletion {
    /// Start completion from verified parameters.
    ///
    /// `received_unix` is the local wall-clock reading when
    /// `server_DH_params_ok` arrived; the stored offset is
    /// `server_time - received_unix` in whole seconds, exactly,
    /// with no truncation or wrapping. The cheap structural
    /// checks are repeated here because [`ServerDhInner`] fields
    /// are public: generator in `2..=7`, odd `dh_prime` with its
    /// top bit set, and `g_a` inside the strong bounds. The
    /// expensive safe-prime proof stays task 019's.
    ///
    /// # Errors
    /// [`DhGenError::InvalidDhParams`] on a failed recheck and
    /// [`DhGenError::InvalidServerTime`] if the offset cannot fit
    /// an `i64`.
    pub fn new(
        target: DcTarget,
        nonce: [u8; 16],
        server_nonce: [u8; 16],
        new_nonce: SecretArray<32>,
        inner: ServerDhInner,
        received_unix: Duration,
    ) -> Result<Self, DhGenError> {
        if !(2..=7).contains(&inner.g)
            || inner.dh_prime[0] & 0x80 == 0
            || inner.dh_prime[255] % 2 == 0
            || !in_strong_bounds(&inner.g_a, &inner.dh_prime)
        {
            return Err(DhGenError::InvalidDhParams);
        }
        let received_seconds =
            i64::try_from(received_unix.as_secs()).map_err(|_| DhGenError::InvalidServerTime)?;
        let server_time_offset_seconds = i64::from(inner.server_time)
            .checked_sub(received_seconds)
            .ok_or(DhGenError::InvalidServerTime)?;
        Ok(Self {
            target,
            nonce,
            server_nonce,
            new_nonce,
            inner,
            server_time_offset_seconds,
            state: State::AwaitingStart,
            retries: 0,
            last_outbound_message_id: 0,
            exponent: SecretArray::new([0u8; 256]),
            auth_key: SecretArray::new([0u8; 256]),
            aux_hash: [0u8; 8],
        })
    }

    /// Sample the first `b` and build the first
    /// `set_client_DH_params` frame, with `retry_id` zero.
    ///
    /// # Errors
    /// [`DhGenError::InvalidMessageId`] if `message_id` is not a
    /// positive multiple of four; that local misuse consumes no
    /// entropy and leaves the state untouched. Sampling, entropy,
    /// and parameter errors are terminal and wipe the secrets.
    pub fn start(
        &mut self,
        message_id: i64,
        entropy: &mut dyn Entropy,
    ) -> Result<Bytes, DhGenError> {
        if self.state != State::AwaitingStart {
            return Err(DhGenError::Terminal);
        }
        if message_id <= 0 || message_id % 4 != 0 {
            return Err(DhGenError::InvalidMessageId);
        }
        match self.build_attempt([0u8; 8], message_id, entropy) {
            Ok(frame) => {
                self.state = State::AwaitingResponse;
                self.last_outbound_message_id = message_id;
                Ok(frame)
            }
            Err(error) => {
                self.terminate();
                Err(error)
            }
        }
    }

    /// Verify one `dh_gen_*` answer frame.
    ///
    /// `last_message_id` is the last accepted inbound handshake id
    /// and `received_unix` the local wall clock at arrival; the
    /// answer id must exceed the former and sit within the
    /// server-time window of the research contract.
    /// `next_message_id` names the retry frame if one is built; it
    /// must be a positive multiple of four at least four above
    /// the last emitted outbound id, and is validated before the
    /// answer is consumed, so a locally invalid id leaves the
    /// state untouched.
    ///
    /// # Errors
    /// The named [`DhGenError`] for the first violated rule; wire,
    /// hash, sampling, and entropy errors are terminal and wipe
    /// the secrets. A verified `dh_gen_fail` is
    /// [`DhGenError::DhGenFailed`] and a fourth retry is
    /// [`DhGenError::TooManyRetries`].
    pub fn handle_response(
        &mut self,
        frame: &[u8],
        last_message_id: Option<i64>,
        received_unix: Duration,
        next_message_id: i64,
        entropy: &mut dyn Entropy,
    ) -> Result<DhGenStep, DhGenError> {
        if self.state != State::AwaitingResponse {
            return Err(DhGenError::Terminal);
        }
        if next_message_id <= 0
            || next_message_id % 4 != 0
            || next_message_id < self.last_outbound_message_id.saturating_add(4)
        {
            return Err(DhGenError::InvalidMessageId);
        }
        match self.handle_inner(
            frame,
            last_message_id,
            received_unix,
            next_message_id,
            entropy,
        ) {
            Ok(step) => Ok(step),
            Err(error) => {
                self.terminate();
                Err(error)
            }
        }
    }

    fn handle_inner(
        &mut self,
        frame: &[u8],
        last_message_id: Option<i64>,
        received_unix: Duration,
        next_message_id: i64,
        entropy: &mut dyn Entropy,
    ) -> Result<DhGenStep, DhGenError> {
        let inbound =
            classify_inbound(WaitingState::DhGen, frame, last_message_id).map_err(|error| {
                match error {
                    ProtoError::HandshakeRejected404 => DhGenError::HandshakeRejected404,
                    ProtoError::InvalidDcTarget444 => DhGenError::InvalidDcTarget444,
                    ProtoError::InvalidMessageId => DhGenError::InvalidMessageId,
                    _ => DhGenError::InvalidFrame,
                }
            })?;
        self.check_message_id_window(inbound.message_id, received_unix)?;
        let body = inbound.body;
        // classify_inbound proved a 52-byte body in this state:
        // constructor, nonce, server_nonce, new_nonce_hash.
        if !constant_time_eq(&body[4..20], &self.nonce)
            || !constant_time_eq(&body[20..36], &self.server_nonce)
        {
            return Err(DhGenError::NonceMismatch);
        }
        let kind = match inbound.constructor {
            DH_GEN_OK => 1u8,
            DH_GEN_RETRY => 2u8,
            DH_GEN_FAIL => 3u8,
            _ => return Err(DhGenError::InvalidFrame),
        };
        let expected = new_nonce_hash(self.new_nonce.as_slice(), kind, self.aux_hash);
        let hash_ok = constant_time_eq(&body[36..52], &expected);
        let mut expected = expected;
        expected.zeroize();
        if !hash_ok {
            return Err(DhGenError::NewNonceHashMismatch);
        }
        match inbound.constructor {
            DH_GEN_OK => Ok(DhGenStep::Done(self.complete())),
            DH_GEN_FAIL => Err(DhGenError::DhGenFailed),
            DH_GEN_RETRY => {
                if self.retries >= MAX_DH_GEN_RETRIES {
                    return Err(DhGenError::TooManyRetries);
                }
                self.retries += 1;
                // retry_id is the previous attempt's aux hash,
                // first eight SHA1 bytes exactly as they are.
                let retry_id = self.aux_hash;
                let frame = self.build_attempt(retry_id, next_message_id, entropy)?;
                self.last_outbound_message_id = next_message_id;
                Ok(DhGenStep::Send(frame))
            }
            _ => Err(DhGenError::InvalidFrame),
        }
    }

    /// The answer id's seconds must sit within
    /// `[-300, +30]` of inferred server time: local arrival plus
    /// the stored offset.
    fn check_message_id_window(
        &self,
        message_id: i64,
        received_unix: Duration,
    ) -> Result<(), DhGenError> {
        let received_seconds =
            i64::try_from(received_unix.as_secs()).map_err(|_| DhGenError::InvalidMessageId)?;
        let server_now = received_seconds
            .checked_add(self.server_time_offset_seconds)
            .ok_or(DhGenError::InvalidMessageId)?;
        let message_seconds = message_id >> 32;
        // Checked bounds: inferred server time near an i64 edge
        // rejects the answer instead of overflowing.
        let future_bound = server_now
            .checked_add(MAX_MESSAGE_ID_FUTURE_SECONDS)
            .ok_or(DhGenError::InvalidMessageId)?;
        let past_bound = server_now
            .checked_sub(MAX_MESSAGE_ID_PAST_SECONDS)
            .ok_or(DhGenError::InvalidMessageId)?;
        if message_seconds > future_bound || message_seconds < past_bound {
            return Err(DhGenError::InvalidMessageId);
        }
        Ok(())
    }

    /// Sample `b`, derive `g_b`, the candidate `auth_key`, and its
    /// aux hash, then build the encrypted
    /// `set_client_DH_params` frame for this attempt.
    fn build_attempt(
        &mut self,
        retry_id: [u8; 8],
        message_id: i64,
        entropy: &mut dyn Entropy,
    ) -> Result<Bytes, DhGenError> {
        let (exponent, g_b) = sample_exponent(&self.inner, entropy)?;
        let mut auth_key = [0u8; 256];
        let computed = pow_mod_be(
            &self.inner.g_a,
            exponent.as_slice(),
            &self.inner.dh_prime,
            &mut auth_key,
        );
        if computed.is_err() {
            auth_key.zeroize();
            return Err(DhGenError::InvalidDhParams);
        }
        let frame = self.build_frame(&g_b, retry_id, message_id, entropy);
        let frame = match frame {
            Ok(frame) => frame,
            Err(error) => {
                auth_key.zeroize();
                return Err(error);
            }
        };
        // Replace the previous attempt's secrets only once the
        // new frame exists; the old values are wiped by the
        // SecretArray assignment drop and the aux overwrite.
        self.exponent = exponent;
        self.auth_key = SecretArray::new(auth_key);
        self.aux_hash = aux_hash(self.auth_key.as_slice());
        Ok(frame)
    }

    /// Serialize `client_DH_inner_data`, prepend its SHA1, pad
    /// randomly to a multiple of 16, encrypt under the temporary
    /// key and IV, and wrap it in the unencrypted envelope.
    fn build_frame(
        &self,
        g_b: &[u8; 256],
        retry_id: [u8; 8],
        message_id: i64,
        entropy: &mut dyn Entropy,
    ) -> Result<Bytes, DhGenError> {
        let mut data = Vec::with_capacity(304);
        data.extend_from_slice(&CLIENT_DH_INNER_DATA.to_le_bytes());
        data.extend_from_slice(&self.nonce);
        data.extend_from_slice(&self.server_nonce);
        data.extend_from_slice(&retry_id);
        // g_b goes out in shortest big-endian form; the strong
        // bounds already proved 249 to 256 bytes.
        let first = g_b.iter().position(|byte| *byte != 0).unwrap_or(255);
        write_tl_bytes(&mut data, &g_b[first..]);

        let padding_len = (16 - (20 + data.len()) % 16) % 16;
        let mut plaintext = Vec::with_capacity(20 + data.len() + padding_len);
        let mut digest = Sha1::digest(&data);
        plaintext.extend_from_slice(&digest);
        digest.zeroize();
        plaintext.extend_from_slice(&data);
        data.zeroize();
        let padding_start = plaintext.len();
        plaintext.resize(padding_start + padding_len, 0);
        if let Err(error) = entropy.try_fill(&mut plaintext[padding_start..]) {
            plaintext.zeroize();
            return Err(error.into());
        }
        let (mut tmp_key, mut tmp_iv) =
            derive_tmp_key_iv(self.new_nonce.as_slice(), &self.server_nonce);
        ige_encrypt(&tmp_key, &tmp_iv, &mut plaintext);
        tmp_key.zeroize();
        tmp_iv.zeroize();

        let mut body = Vec::with_capacity(36 + 4 + plaintext.len());
        body.extend_from_slice(&SET_CLIENT_DH_PARAMS.to_le_bytes());
        body.extend_from_slice(&self.nonce);
        body.extend_from_slice(&self.server_nonce);
        write_tl_bytes(&mut body, &plaintext);
        plaintext.zeroize();

        let mut frame = Vec::with_capacity(20 + body.len());
        frame.extend_from_slice(&0i64.to_le_bytes());
        frame.extend_from_slice(&message_id.to_le_bytes());
        let body_len = i32::try_from(body.len()).map_err(|_| DhGenError::InvalidFrame)?;
        frame.extend_from_slice(&body_len.to_le_bytes());
        frame.extend_from_slice(&body);
        Ok(Bytes::from(frame))
    }

    /// Verified `dh_gen_ok`: move the candidate key into
    /// [`AuthKeyMaterial`] with the initial salt, then wipe every
    /// temporary secret.
    fn complete(&mut self) -> AuthKeyMaterial {
        let mut salt_bytes = [0u8; 8];
        for index in 0..8 {
            salt_bytes[index] = self.new_nonce.as_slice()[index] ^ self.server_nonce[index];
        }
        let server_salt = i64::from_le_bytes(salt_bytes);
        salt_bytes.zeroize();
        let material = AuthKeyMaterial::new(
            self.target,
            *self.auth_key.as_slice(),
            server_salt,
            self.server_time_offset_seconds,
        );
        self.terminate();
        material
    }

    fn terminate(&mut self) {
        self.state = State::Terminal;
        self.exponent.wipe();
        self.auth_key.wipe();
        self.new_nonce.wipe();
        self.aux_hash.zeroize();
    }
}

impl fmt::Debug for DhCompletion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DhCompletion")
            .field("target", &self.target)
            .field("retries", &self.retries)
            .field("exponent", &"<redacted>")
            .field("auth_key", &"<redacted>")
            .field("new_nonce", &"<redacted>")
            .finish_non_exhaustive()
    }
}

impl Drop for DhCompletion {
    fn drop(&mut self) {
        self.aux_hash.zeroize();
    }
}

impl From<crate::EntropyError> for DhGenError {
    fn from(_: crate::EntropyError) -> Self {
        Self::Entropy
    }
}

/// Sample `b` uniformly from `[2, dh_prime - 2]` by rejection,
/// computing `g_b = g^b mod dh_prime` per candidate and rejecting
/// a `g_b` outside the strong bounds. At most
/// [`MAX_B_CANDIDATES`] candidates per attempt, both rejection
/// kinds included; every rejected candidate is wiped at once and
/// exhaustion is terminal with no modulo fallback.
fn sample_exponent(
    inner: &ServerDhInner,
    entropy: &mut dyn Entropy,
) -> Result<(SecretArray<256>, [u8; 256]), DhGenError> {
    // Upper exclusive bound is dh_prime - 1, so b <= dh_prime - 2.
    let mut upper = inner.dh_prime;
    subtract_one(&mut upper);
    for _ in 0..MAX_B_CANDIDATES {
        let mut candidate = SecretArray::new([0u8; 256]);
        entropy.try_fill(candidate.as_mut_slice())?;
        if !exponent_in_range(candidate.as_slice(), &upper) {
            candidate.wipe();
            continue;
        }
        let mut g_b = [0u8; 256];
        let computed = pow_mod_be(&[inner.g], candidate.as_slice(), &inner.dh_prime, &mut g_b);
        if computed.is_err() {
            candidate.wipe();
            g_b.zeroize();
            return Err(DhGenError::InvalidDhParams);
        }
        if !in_strong_bounds(&g_b, &inner.dh_prime) {
            candidate.wipe();
            g_b.zeroize();
            continue;
        }
        return Ok((candidate, g_b));
    }
    Err(DhGenError::DhExponentSamplingExhausted)
}

/// `2 <= b < dh_prime - 1` on equal-length big-endian bytes.
fn exponent_in_range(candidate: &[u8; 256], upper_exclusive: &[u8; 256]) -> bool {
    let mut two = [0u8; 256];
    two[255] = 2;
    candidate >= &two && candidate < upper_exclusive
}

fn subtract_one(value: &mut [u8; 256]) {
    for byte in value.iter_mut().rev() {
        if *byte == 0 {
            *byte = 0xff;
        } else {
            *byte -= 1;
            break;
        }
    }
}

/// `auth_key_aux_hash`: first eight bytes of `SHA1(auth_key)`,
/// exactly as they are, never reversed.
fn aux_hash(auth_key: &[u8; 256]) -> [u8; 8] {
    let mut digest = Sha1::digest(auth_key);
    let mut aux = [0u8; 8];
    aux.copy_from_slice(&digest[..8]);
    digest.zeroize();
    aux
}

/// `new_nonce_hash{kind}`: last sixteen bytes of
/// `SHA1(new_nonce + kind byte + aux_hash)`, exactly as they are.
/// The kind byte keeps an ok answer from being turned into a
/// retry or a fail.
fn new_nonce_hash(new_nonce: &[u8; 32], kind: u8, aux_hash: [u8; 8]) -> [u8; 16] {
    let mut hasher = Sha1::new();
    hasher.update(new_nonce);
    hasher.update([kind]);
    hasher.update(aux_hash);
    let mut digest = hasher.finalize();
    let mut hash = [0u8; 16];
    hash.copy_from_slice(&digest[4..20]);
    digest.zeroize();
    hash
}

/// Canonical TL `bytes`: short form below 254, long form `254`
/// plus a three-byte little-endian length at 254 and above, zero
/// padding to a multiple of four.
fn write_tl_bytes(out: &mut Vec<u8>, payload: &[u8]) {
    if payload.len() < 254 {
        out.push(u8::try_from(payload.len()).unwrap_or(0));
    } else {
        out.push(254);
        let len = payload.len();
        out.push(u8::try_from(len & 0xff).unwrap_or(0));
        out.push(u8::try_from((len >> 8) & 0xff).unwrap_or(0));
        out.push(u8::try_from((len >> 16) & 0xff).unwrap_or(0));
    }
    out.extend_from_slice(payload);
    while out.len() % 4 != 0 {
        out.push(0);
    }
}

#[cfg(test)]
#[allow(clippy::panic, clippy::unwrap_used)]
mod tests {
    use std::collections::VecDeque;

    use super::*;
    use crate::EntropyError;
    use crate::encryption::ige_decrypt;

    // Official samples-auth_key vectors, read 2026-12-30 from
    // https://core.telegram.org/mtproto/samples-auth_key steps
    // 4, 6, 7, 8, and 9.
    const NONCE: &str = "51a1143fc7a3666be4be54d6890a02dc";
    const SERVER_NONCE: &str = "63248f6748214eab8a2f4cc876e11974";
    const NEW_NONCE: &str = "bf8cb5bd9c5b4fe7cf24d64d281f89311576d53c0da65a83267e57315414c9a6";
    const DH_PRIME: &str = concat!(
        "c71caeb9c6b1c9048e6c522f70f13f73980d40238e3e21c14934d037563d930f",
        "48198a0aa7c14058229493d22530f4dbfa336f6e0ac925139543aed44cce7c372",
        "0fd51f69458705ac68cd4fe6b6b13abdc9746512969328454f18faf8c595f6424",
        "77fe96bb2a941d5bcd1d4ac8cc49880708fa9b378e3c4f3a9060bee67cf9a4a4a",
        "695811051907e162753b56b0f6b410dba74d8a84b2a14b3144e0ef1284754fd17",
        "ed950d5965b4b9dd46582db1178d169c6bc465b0d6ff9ca3928fef5b9ae4e418f",
        "c15e83ebea0f87fa9ff5eed70050ded2849f47bf959d956850ce929851f0d8115",
        "f635b105ee2e4e15d04b2454bf6f4fad f034b10403119cd8e3b92fcc5b"
    );
    const G_A: &str = concat!(
        "8539db1e497692ee8bd112463f5f26699039792151be8b575aa56d8914edb",
        "aa242c2a8096ffab06211b36291fc4994cb0fdfd37389df8886f2c6b634c0d01",
        "b1c8ebd3e9be1f49b4a8bd33c3952ef1cec5e9425cd9c2136ca482a521f9acc86",
        "bea7d8e224f3d6d78a7f734961eed863ea52ec399c58ae94b733e4cb0afc7289",
        "26fb2f457d4ab89576d8067489e323df8702dec6efa2eaf1d85548748d2dfa629",
        "25920563076f143d8ae852bcae61553371beda580febd952ac7c7c1afbb3f1593",
        "4ce815716c6c362f9382be91dc6f964e97c1a308d63fc1e4dfb2b8395a3e7b9a9",
        "96c2dd3086488eb281301beec1ecedd00296d76ac7ef7b786ea82f0fa7896db"
    );
    const B: &str = concat!(
        "96e8d3d298d05aa574b92495f566d0c71c2ca5e1a1fcb18ceff2408cc57f9e5d",
        "5ebd18f3dafb5fa3da41f6a73adb14cf36642882d403a39fd640b9a3b4dead433",
        "db0ffa55262ebc89a44324e6f3bedea1eb9ca19e465e1135b73497b8567ed842d",
        "fcc8f02eb2a8e4c8f923826cdf98d717fbf6f6d55313779163d40e3b18289a7bb",
        "cd9cc2b2280b888dcc36117e342d352be67944cc9c723d928339877e7cb47917a",
        "582ab8dab59a9bffbec88a21eccaf93baef9afb4ee3fb69fff55a1d7efa e03328",
        "c585e39750506d7c795e5737afc3ff6ca79c7c205269a8bcb3f03d74df36ce727",
        "e8e3d52663f208ae31b786ec852f1ba4c36efee2f8528ad1945e2c7ecf"
    );
    const PADDING: &str = "a813b31f76cd0d537283454a";
    const AUTH_KEY: &str = concat!(
        "8e1081a1b5ca1b399a9a9d7e08bb9a9182ab634f8c03f2a49f944e2f944a9c71",
        "edba61a32a70d3dadeb33752ae515b16b2d8e75039c40ebe18136775c3727372a",
        "8df486606d671fd63842df0a44acc31e68b7b1ec6a731a1dc5c748f0cb46ac00f",
        "de363f0520b51d9b59eae519ea511a8e8591fc7010df0b07cdbab04013dd85172",
        "cb54555dc5c982ea0a5dcf4411e798d338b823161fd8c93100b7a426186b4c16f",
        "9113521081c8d2075872f4a0cf238034843dc01f2c26828721a2e2ffd93a9b014",
        "2b8df6355c43d9aef5b448f1cc0d84e0e72a7ff494d4cc3b1650050ddec5dc321",
        "ada68e420f45098280ceab58a1cbfaa60fff3218e56b4741143ac5a6f0"
    );
    const SERVER_TIME: i32 = 1_783_001_185;
    const START_ID: i64 = 0x6a46_7061_0000_0004;
    // SHA1(auth_key) first/last eight bytes and the three
    // new_nonce hashes, computed independently with hashlib from
    // the official auth_key and new_nonce above; hash1 also
    // matches the published dh_gen_ok body byte for byte.
    const AUX_HASH: &str = "0314f29bc8b246fc";
    const NEW_NONCE_HASH1: &str = "aa404b58df404d8f363772b14ce5a56f";
    const NEW_NONCE_HASH2: &str = "3d22465abbb1e7d4108388fc9422029c";
    const NEW_NONCE_HASH3: &str = "dbc41564d2177f5a2f4da44914cc2793";
    const SERVER_SALT: i64 = 5_476_793_676_472_166_620;

    fn unhex(text: &str) -> Vec<u8> {
        let clean: String = text.chars().filter(|c| !c.is_whitespace()).collect();
        (0..clean.len())
            .step_by(2)
            .map(|index| u8::from_str_radix(&clean[index..index + 2], 16).unwrap_or(0))
            .collect()
    }

    fn array<const N: usize>(text: &str) -> [u8; N] {
        let bytes = unhex(text);
        assert_eq!(bytes.len(), N);
        let mut out = [0u8; N];
        out.copy_from_slice(&bytes);
        out
    }

    /// Entropy replaying exact chunks; a length mismatch or an
    /// empty script is a test bug surfaced as entropy failure.
    struct ScriptEntropy {
        chunks: VecDeque<Vec<u8>>,
        fills: usize,
    }

    impl ScriptEntropy {
        fn new(chunks: Vec<Vec<u8>>) -> Self {
            Self {
                chunks: chunks.into(),
                fills: 0,
            }
        }
    }

    impl Entropy for ScriptEntropy {
        fn try_fill(&mut self, buf: &mut [u8]) -> Result<(), EntropyError> {
            self.fills += 1;
            match self.chunks.pop_front() {
                Some(chunk) if chunk.len() == buf.len() => {
                    buf.copy_from_slice(&chunk);
                    Ok(())
                }
                _ => Err(EntropyError),
            }
        }
    }

    /// Entropy returning one repeated candidate, counting fills.
    struct RepeatEntropy {
        candidate: Vec<u8>,
        fills: usize,
        fail_after: Option<usize>,
    }

    impl Entropy for RepeatEntropy {
        fn try_fill(&mut self, buf: &mut [u8]) -> Result<(), EntropyError> {
            self.fills += 1;
            if self.fail_after.is_some_and(|limit| self.fills > limit) {
                return Err(EntropyError);
            }
            if buf.len() != self.candidate.len() {
                return Err(EntropyError);
            }
            buf.copy_from_slice(&self.candidate);
            Ok(())
        }
    }

    fn fixture(received_unix: Duration) -> DhCompletion {
        let inner = ServerDhInner {
            g: 3,
            dh_prime: array(DH_PRIME),
            g_a: array(G_A),
            server_time: SERVER_TIME,
        };
        let target = DcTarget::new(2, false, false).unwrap();
        match DhCompletion::new(
            target,
            array(NONCE),
            array(SERVER_NONCE),
            SecretArray::new(array(NEW_NONCE)),
            inner,
            received_unix,
        ) {
            Ok(completion) => completion,
            Err(error) => panic!("completion fixture failed: {error}"),
        }
    }

    fn sample_entropy() -> ScriptEntropy {
        ScriptEntropy::new(vec![unhex(B), unhex(PADDING)])
    }

    fn started() -> DhCompletion {
        let mut completion = fixture(Duration::from_secs(u64::try_from(SERVER_TIME).unwrap_or(0)));
        let mut entropy = sample_entropy();
        let frame = completion.start(START_ID, &mut entropy);
        assert!(frame.is_ok());
        completion
    }

    fn dh_gen_frame(constructor: u32, hash: &str, message_seconds: i64) -> Vec<u8> {
        let mut body = Vec::new();
        body.extend_from_slice(&constructor.to_le_bytes());
        body.extend_from_slice(&unhex(NONCE));
        body.extend_from_slice(&unhex(SERVER_NONCE));
        body.extend_from_slice(&unhex(hash));
        let mut frame = Vec::new();
        frame.extend_from_slice(&0i64.to_le_bytes());
        frame.extend_from_slice(&((message_seconds << 32) | 1).to_le_bytes());
        frame.extend_from_slice(&52i32.to_le_bytes());
        frame.extend_from_slice(&body);
        frame
    }

    fn now() -> Duration {
        Duration::from_secs(u64::try_from(SERVER_TIME).unwrap_or(0))
    }

    #[test]
    fn official_vector_start_and_ok() {
        let mut completion = fixture(now());
        let mut entropy = sample_entropy();
        // Official step 7.2 message id bytes, little-endian.
        let message_id = i64::from_le_bytes([0xe0, 0x73, 0x0e, 0x00, 0x61, 0x70, 0x46, 0x6a]);
        let frame = completion.start(message_id, &mut entropy);
        let frame = match frame {
            Ok(frame) => frame,
            Err(error) => panic!("start failed: {error}"),
        };
        // Official encrypted_data from step 7.1, byte for byte,
        // inside the step 7.2 envelope.
        let encrypted = unhex(concat!(
            "136ca7e1f58c243372404792d3519f815aa6ec5e0324b2b11d89197ce5ffcdc2",
            "e53c5444a399e9c2111c143d1dfda34932fc5f290ef51e28be6ad31f68fb6ce9",
            "a8273ead64262d78a5e132e5789e2620cd9c6e4c0a259e8b154fb07ba4725e9f",
            "883d2fa8ec59caa7f683586cc35c3231b2023675c2759cb4194f6bbbc46ea478",
            "27cf2b07242357b6fc300ef086af41d98e06c4de2fcc41cd9216af01d30a0dba4",
            "21d928d1d7386eca1d18ca6772466169173425c272a22d78d9e55bea4db25eb9",
            "bd32d31115563ae2bfcd0374ceae f3e42661f9059228bfca3df79f2e77c4aa5c",
            "bcf03963783ce0d6257399f7a4dd644bf1e57f19a9df46172eced9610c4f6a5a",
            "57fa4d08173732b1ba95b992b8b633a474a9d8fd18bdc673077178c5c20506fd",
            "226399c1f87d022c5c395428d92b8e4e39218ea68d3d6e010bbffe839f8d124c5",
            "c458bcd f8fe5f25190f97c0c46c206"
        ));
        assert_eq!(encrypted.len(), 336);
        assert_eq!(&frame[0..8], &[0u8; 8]);
        assert_eq!(&frame[20..24], &SET_CLIENT_DH_PARAMS.to_le_bytes());
        assert_eq!(&frame[56..60], &[254, 0x50, 0x01, 0x00]);
        assert_eq!(&frame[60..60 + 336], encrypted.as_slice());
        assert_eq!(frame.len(), 20 + 376);

        let answer = dh_gen_frame(DH_GEN_OK, NEW_NONCE_HASH1, i64::from(SERVER_TIME));
        let step = completion.handle_response(&answer, None, now(), message_id + 4, &mut entropy);
        match step {
            Ok(DhGenStep::Done(material)) => {
                assert_eq!(material.auth_key(), &array::<256>(AUTH_KEY));
                assert_eq!(material.server_salt(), SERVER_SALT);
                assert_eq!(material.server_time_offset_seconds(), 0);
                assert_eq!(material.target().encoded_dc_id(), 2);
            }
            Ok(DhGenStep::Send(_)) => panic!("expected Done"),
            Err(error) => panic!("handle_response failed: {error}"),
        }
        // Terminal after completion.
        assert_eq!(completion.start(8, &mut entropy), Err(DhGenError::Terminal));
    }

    #[test]
    fn hash_and_salt_byte_order_vectors() {
        let auth_key = array::<256>(AUTH_KEY);
        assert_eq!(aux_hash(&auth_key), array::<8>(AUX_HASH).as_slice());
        let new_nonce = array::<32>(NEW_NONCE);
        assert_eq!(
            new_nonce_hash(&new_nonce, 1, array(AUX_HASH)),
            array::<16>(NEW_NONCE_HASH1).as_slice()
        );
        assert_eq!(
            new_nonce_hash(&new_nonce, 2, array(AUX_HASH)),
            array::<16>(NEW_NONCE_HASH2).as_slice()
        );
        assert_eq!(
            new_nonce_hash(&new_nonce, 3, array(AUX_HASH)),
            array::<16>(NEW_NONCE_HASH3).as_slice()
        );
    }

    #[test]
    fn retry_then_ok_uses_aux_hash_as_retry_id() {
        let mut completion = started();
        let answer = dh_gen_frame(DH_GEN_RETRY, NEW_NONCE_HASH2, i64::from(SERVER_TIME));
        let mut entropy = sample_entropy();
        let step = completion.handle_response(&answer, None, now(), START_ID + 4, &mut entropy);
        let frame = match step {
            Ok(DhGenStep::Send(frame)) => frame,
            Ok(DhGenStep::Done(_)) => panic!("expected retry Send"),
            Err(error) => panic!("retry failed: {error}"),
        };
        // Decrypt the retry inner data and check retry_id is the
        // previous aux hash exactly as it is.
        let (tmp_key, tmp_iv) = derive_tmp_key_iv(&array(NEW_NONCE), &array(SERVER_NONCE));
        let mut plaintext = frame[60..60 + 336].to_vec();
        ige_decrypt(&tmp_key, &tmp_iv, &mut plaintext);
        assert_eq!(&plaintext[20..24], &CLIENT_DH_INNER_DATA.to_le_bytes());
        assert_eq!(&plaintext[20 + 36..20 + 44], unhex(AUX_HASH).as_slice());

        let answer = dh_gen_frame(DH_GEN_OK, NEW_NONCE_HASH1, i64::from(SERVER_TIME) + 1);
        let step = completion.handle_response(&answer, None, now(), START_ID + 8, &mut entropy);
        assert!(matches!(step, Ok(DhGenStep::Done(_))));
    }

    #[test]
    fn fail_and_fourth_retry_are_terminal() {
        let mut completion = started();
        let answer = dh_gen_frame(DH_GEN_FAIL, NEW_NONCE_HASH3, i64::from(SERVER_TIME));
        let mut entropy = sample_entropy();
        assert_eq!(
            completion
                .handle_response(&answer, None, now(), START_ID + 4, &mut entropy)
                .map(|_| ()),
            Err(DhGenError::DhGenFailed)
        );
        assert_eq!(
            completion
                .handle_response(&answer, None, now(), START_ID + 4, &mut entropy)
                .map(|_| ()),
            Err(DhGenError::Terminal)
        );

        let mut completion = started();
        let mut entropy =
            ScriptEntropy::new((0..4).flat_map(|_| [unhex(B), unhex(PADDING)]).collect());
        for round in 0..3 {
            let answer = dh_gen_frame(
                DH_GEN_RETRY,
                NEW_NONCE_HASH2,
                i64::from(SERVER_TIME) + round,
            );
            let step = completion.handle_response(
                &answer,
                None,
                now(),
                START_ID + 4 + round * 4,
                &mut entropy,
            );
            assert!(matches!(step, Ok(DhGenStep::Send(_))), "round {round}");
        }
        let answer = dh_gen_frame(DH_GEN_RETRY, NEW_NONCE_HASH2, i64::from(SERVER_TIME) + 3);
        assert_eq!(
            completion
                .handle_response(&answer, None, now(), START_ID + 16, &mut entropy)
                .map(|_| ()),
            Err(DhGenError::TooManyRetries)
        );
    }

    #[test]
    fn wrong_kind_hash_and_nonce_mismatch_rejected() {
        // A retry answer carrying the ok hash must not verify.
        let mut completion = started();
        let answer = dh_gen_frame(DH_GEN_RETRY, NEW_NONCE_HASH1, i64::from(SERVER_TIME));
        let mut entropy = sample_entropy();
        assert_eq!(
            completion
                .handle_response(&answer, None, now(), START_ID + 4, &mut entropy)
                .map(|_| ()),
            Err(DhGenError::NewNonceHashMismatch)
        );

        let mut completion = started();
        let mut answer = dh_gen_frame(DH_GEN_OK, NEW_NONCE_HASH1, i64::from(SERVER_TIME));
        answer[24] ^= 1;
        assert_eq!(
            completion
                .handle_response(&answer, None, now(), START_ID + 4, &mut entropy)
                .map(|_| ()),
            Err(DhGenError::NonceMismatch)
        );
    }

    #[test]
    fn exponent_sampling_cap_and_bounds() {
        // Always out of range: exactly 128 draws, then terminal.
        let mut completion = fixture(now());
        let mut entropy = RepeatEntropy {
            candidate: vec![0xff; 256],
            fills: 0,
            fail_after: None,
        };
        assert_eq!(
            completion.start(8, &mut entropy),
            Err(DhGenError::DhExponentSamplingExhausted)
        );
        assert_eq!(entropy.fills, 128);

        // In range but g_b below the strong bound (b = 2, g_b = 9)
        // also counts against the same cap.
        let mut small = vec![0u8; 256];
        small[255] = 2;
        let mut completion = fixture(now());
        let mut entropy = RepeatEntropy {
            candidate: small,
            fills: 0,
            fail_after: None,
        };
        assert_eq!(
            completion.start(8, &mut entropy),
            Err(DhGenError::DhExponentSamplingExhausted)
        );
        assert_eq!(entropy.fills, 128);

        // A valid candidate at draw 128 is accepted.
        let mut chunks: Vec<Vec<u8>> = (0..127).map(|_| vec![0xff; 256]).collect();
        chunks.push(unhex(B));
        chunks.push(unhex(PADDING));
        let mut completion = fixture(now());
        let mut entropy = ScriptEntropy::new(chunks);
        assert!(completion.start(8, &mut entropy).is_ok());
        assert_eq!(entropy.fills, 129);
    }

    #[test]
    fn retry_starts_fresh_candidate_counter() {
        let mut completion = started();
        let mut chunks: Vec<Vec<u8>> = (0..127).map(|_| vec![0xff; 256]).collect();
        chunks.push(unhex(B));
        chunks.push(unhex(PADDING));
        let mut entropy = ScriptEntropy::new(chunks);
        let answer = dh_gen_frame(DH_GEN_RETRY, NEW_NONCE_HASH2, i64::from(SERVER_TIME));
        let step = completion.handle_response(&answer, None, now(), START_ID + 4, &mut entropy);
        assert!(matches!(step, Ok(DhGenStep::Send(_))));
    }

    #[test]
    fn entropy_failure_is_named_and_terminal() {
        let mut completion = fixture(now());
        let mut entropy = RepeatEntropy {
            candidate: unhex(B),
            fills: 0,
            fail_after: Some(0),
        };
        assert_eq!(completion.start(8, &mut entropy), Err(DhGenError::Entropy));
        assert_eq!(completion.start(8, &mut entropy), Err(DhGenError::Terminal));

        // Failure at the padding draw, after a valid b.
        let mut completion = fixture(now());
        let mut entropy = ScriptEntropy::new(vec![unhex(B)]);
        assert_eq!(completion.start(8, &mut entropy), Err(DhGenError::Entropy));
    }

    #[test]
    fn message_id_window_ordering_and_transport_errors() {
        // Offset +100: params received 100 s before server_time.
        let received = Duration::from_secs(u64::try_from(SERVER_TIME - 100).unwrap_or(0));
        let mut completion = fixture(received);
        let mut entropy = sample_entropy();
        assert!(completion.start(8, &mut entropy).is_ok());
        // 31 s ahead of inferred server time is rejected.
        let answer = dh_gen_frame(DH_GEN_OK, NEW_NONCE_HASH1, i64::from(SERVER_TIME) + 31);
        assert_eq!(
            completion
                .handle_response(&answer, None, received, 12, &mut entropy)
                .map(|_| ()),
            Err(DhGenError::InvalidMessageId)
        );

        let mut completion = fixture(received);
        let mut entropy = sample_entropy();
        assert!(completion.start(8, &mut entropy).is_ok());
        // Exactly +30 and exactly -300 are inside the window;
        // ordering against the last accepted id still applies.
        let answer = dh_gen_frame(DH_GEN_OK, NEW_NONCE_HASH1, i64::from(SERVER_TIME) + 30);
        let last = (i64::from(SERVER_TIME) << 32) | 1;
        let step = completion.handle_response(&answer, Some(last), received, 12, &mut entropy);
        match step {
            Ok(DhGenStep::Done(material)) => {
                assert_eq!(material.server_time_offset_seconds(), 100);
            }
            _ => panic!("expected Done at window edge"),
        }

        let mut completion = started();
        let answer = dh_gen_frame(DH_GEN_OK, NEW_NONCE_HASH1, i64::from(SERVER_TIME) - 301);
        let mut entropy = sample_entropy();
        assert_eq!(
            completion
                .handle_response(&answer, None, now(), START_ID + 4, &mut entropy)
                .map(|_| ()),
            Err(DhGenError::InvalidMessageId)
        );

        let mut completion = started();
        assert_eq!(
            completion
                .handle_response(
                    &(-404i32).to_le_bytes(),
                    None,
                    now(),
                    START_ID + 4,
                    &mut entropy
                )
                .map(|_| ()),
            Err(DhGenError::HandshakeRejected404)
        );
        let mut completion = started();
        assert_eq!(
            completion
                .handle_response(
                    &(-444i32).to_le_bytes(),
                    None,
                    now(),
                    START_ID + 4,
                    &mut entropy
                )
                .map(|_| ()),
            Err(DhGenError::InvalidDcTarget444)
        );
    }

    #[test]
    fn message_id_window_near_i64_max_is_rejected_not_overflow() {
        // Regression: inferred server time near i64::MAX must
        // not overflow when the +30 s window bound is computed;
        // the answer is rejected with InvalidMessageId instead
        // of panicking (debug) or wrapping (release).
        // Offset +100, arrival 110 s before i64::MAX puts
        // server_now at i64::MAX - 10.
        let received = Duration::from_secs(u64::try_from(SERVER_TIME - 100).unwrap_or(0));
        let mut completion = fixture(received);
        let mut entropy = sample_entropy();
        assert!(completion.start(8, &mut entropy).is_ok());
        let answer = dh_gen_frame(DH_GEN_OK, NEW_NONCE_HASH1, i64::from(SERVER_TIME));
        let near_max = Duration::from_secs(u64::try_from(i64::MAX - 110).unwrap_or(0));
        assert_eq!(
            completion
                .handle_response(&answer, None, near_max, 12, &mut entropy)
                .map(|_| ()),
            Err(DhGenError::InvalidMessageId)
        );
    }

    #[test]
    fn local_message_id_misuse_consumes_nothing() {
        let mut completion = fixture(now());
        let mut entropy = sample_entropy();
        assert_eq!(
            completion.start(6, &mut entropy),
            Err(DhGenError::InvalidMessageId)
        );
        assert_eq!(entropy.fills, 0);
        assert!(completion.start(8, &mut entropy).is_ok());

        let answer = dh_gen_frame(DH_GEN_OK, NEW_NONCE_HASH1, i64::from(SERVER_TIME));
        assert_eq!(
            completion
                .handle_response(&answer, None, now(), 6, &mut entropy)
                .map(|_| ()),
            Err(DhGenError::InvalidMessageId)
        );
        // The same answer is still accepted with a valid id.
        let step = completion.handle_response(&answer, None, now(), START_ID + 4, &mut entropy);
        assert!(matches!(step, Ok(DhGenStep::Done(_))));
    }

    #[test]
    fn retry_message_id_must_advance() {
        // Regression: a retry frame must not reuse or go below
        // the last emitted outbound message id.
        let mut completion = started();
        let answer = dh_gen_frame(DH_GEN_RETRY, NEW_NONCE_HASH2, i64::from(SERVER_TIME));
        let mut entropy = sample_entropy();
        for stale in [START_ID, START_ID - 4] {
            assert_eq!(
                completion
                    .handle_response(&answer, None, now(), stale, &mut entropy)
                    .map(|_| ()),
                Err(DhGenError::InvalidMessageId)
            );
        }
        assert_eq!(entropy.fills, 0);
        // The same answer is still accepted with an advancing id.
        let step = completion.handle_response(&answer, None, now(), START_ID + 4, &mut entropy);
        assert!(matches!(step, Ok(DhGenStep::Send(_))));
    }

    #[test]
    fn invalid_params_and_server_time_rejected() {
        let mut inner = ServerDhInner {
            g: 8,
            dh_prime: array(DH_PRIME),
            g_a: array(G_A),
            server_time: SERVER_TIME,
        };
        let target = DcTarget::new(2, false, false).unwrap();
        let result = DhCompletion::new(
            target,
            array(NONCE),
            array(SERVER_NONCE),
            SecretArray::new(array(NEW_NONCE)),
            inner.clone(),
            now(),
        );
        assert_eq!(result.map(|_| ()), Err(DhGenError::InvalidDhParams));

        inner.g = 3;
        inner.g_a = [0u8; 256];
        inner.g_a[255] = 1;
        let result = DhCompletion::new(
            target,
            array(NONCE),
            array(SERVER_NONCE),
            SecretArray::new(array(NEW_NONCE)),
            inner,
            now(),
        );
        assert_eq!(result.map(|_| ()), Err(DhGenError::InvalidDhParams));

        let inner = ServerDhInner {
            g: 3,
            dh_prime: array(DH_PRIME),
            g_a: array(G_A),
            server_time: SERVER_TIME,
        };
        let result = DhCompletion::new(
            target,
            array(NONCE),
            array(SERVER_NONCE),
            SecretArray::new(array(NEW_NONCE)),
            inner,
            Duration::from_secs(u64::MAX),
        );
        assert_eq!(result.map(|_| ()), Err(DhGenError::InvalidServerTime));
    }

    #[test]
    fn debug_is_redacted() {
        let completion = started();
        let text = format!("{completion:?}");
        assert!(text.contains("<redacted>"));
        assert!(!text.contains(&NEW_NONCE[..16]));
        assert!(!text.contains(&AUTH_KEY[..16]));
        assert!(!text.contains(&B[..16]));
    }

    #[test]
    fn tl_bytes_forms() {
        for (len, header) in [(249usize, 1usize), (253, 1), (254, 4), (256, 4)] {
            let mut out = Vec::new();
            write_tl_bytes(&mut out, &vec![0xaa; len]);
            assert_eq!(out.len() % 4, 0);
            if header == 1 {
                assert_eq!(out[0], u8::try_from(len).unwrap_or(0));
            } else {
                assert_eq!(out[0], 254);
                assert_eq!(usize::from(out[1]) | usize::from(out[2]) << 8, len);
            }
            assert!(out[header + len..].iter().all(|byte| *byte == 0));
        }
    }
}
