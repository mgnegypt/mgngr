//! Task 018: `pq` factoring, RSA selection, and `RSA_PAD`.
//!
//! Implements the `docs/research/004.md` contract for the second
//! handshake step: `req_pq_multi` framing, `resPQ` parsing with
//! caps checked before allocation, deterministic Pollard-Brent
//! factoring of the public `pq`, trusted-key selection by
//! fingerprint, `p_q_inner_data_dc` serialization, and `RSA_PAD`
//! on the single IGE implementation in [`crate::encryption`]
//! (task 023); there is no second IGE here. No production keys
//! live here; trusted keys are supplied by the caller.

use std::fmt;

use bytes::Bytes;
use sha2::{Digest, Sha256};
use zeroize::Zeroize;

use crate::encryption::ige_encrypt;
use crate::{
    DcTarget, Entropy, MAX_FINGERPRINTS, PQ_FACTOR_BUDGET, PQ_FACTOR_RESTARTS, ProtoError,
    RsaPublicKey, pow_mod_be, validate_server_keys,
};

/// `req_pq_multi` constructor id from the official `MTProto` schema.
const REQ_PQ_MULTI: u32 = 0xbe7e_8ef1;
/// `resPQ` constructor id from the official `MTProto` schema.
const RES_PQ: u32 = 0x0516_2463;
/// `p_q_inner_data_dc` constructor id from the official schema.
const P_Q_INNER_DATA_DC: u32 = 0xa9f5_5f95;
/// TL `Vector` constructor id.
const VECTOR: u32 = 0x1cb5_c415;
/// Maximum `resPQ` body length, per the research 004 cap table.
const MAX_RES_PQ_BODY: usize = 568;
/// Maximum protocol `pq` value, `2^63 - 1`.
const MAX_PQ: u64 = (1u64 << 63) - 1;
/// Maximum `RSA_PAD` input length, per the research 004 contract.
pub const MAX_RSA_PAD_DATA_LEN: usize = 144;
/// Maximum `temp_key` attempts before a named terminal error.
pub const MAX_RSA_PAD_ATTEMPTS: u16 = 128;

/// Named task 018 errors. No variant carries secret bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PqRsaError {
    /// `resPQ` body is structurally or canonically invalid.
    InvalidResPq,
    /// `resPQ` nonce does not match the query nonce.
    NonceMismatch,
    /// `pq` is not a product of two distinct odd primes.
    InvalidPq,
    /// Pollard-Brent budget or restarts exhausted.
    PqFactorizationExhausted,
    /// Trusted key list invalid, or no fingerprint matches it.
    NoMatchingRsaKey,
    /// Inner-data fields do not form a valid `p < q` proof.
    InvalidInnerData,
    /// Outbound `message_id` is not a positive multiple of four.
    InvalidMessageId,
    /// `RSA_PAD` data longer than 144 bytes.
    RsaPadDataTooLong,
    /// External entropy failed; no partial secret was used.
    Entropy,
    /// Every `temp_key` candidate reached or exceeded the modulus.
    RsaPadAttemptsExhausted,
    /// Trusted RSA key rejected by the fixed-size exponentiation.
    InvalidRsaKey,
}

impl fmt::Display for PqRsaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            Self::InvalidResPq => "invalid resPQ body",
            Self::NonceMismatch => "resPQ nonce mismatch",
            Self::InvalidPq => "pq is not a product of two distinct odd primes",
            Self::PqFactorizationExhausted => "pq factorization budget exhausted",
            Self::NoMatchingRsaKey => "no trusted RSA key matches resPQ fingerprints",
            Self::InvalidInnerData => "invalid p_q_inner_data_dc fields",
            Self::InvalidMessageId => "invalid outbound message_id",
            Self::RsaPadDataTooLong => "RSA_PAD data longer than 144 bytes",
            Self::Entropy => "external entropy failed",
            Self::RsaPadAttemptsExhausted => "RSA_PAD temp_key attempts exhausted",
            Self::InvalidRsaKey => "invalid trusted RSA key",
        };
        f.write_str(text)
    }
}

impl std::error::Error for PqRsaError {}

impl From<ProtoError> for PqRsaError {
    fn from(error: ProtoError) -> Self {
        match error {
            ProtoError::Entropy => Self::Entropy,
            _ => Self::NoMatchingRsaKey,
        }
    }
}

/// Build the unencrypted `req_pq_multi` frame for `nonce`.
///
/// The frame is `auth_key_id = 0`, `message_id`, body length, the
/// constructor, and the nonce exactly as generated. Retransmission
/// resends these bytes identically; a new attempt uses a new nonce.
///
/// # Errors
/// [`PqRsaError::InvalidMessageId`] unless `message_id` is a
/// positive multiple of four, as required for outbound `MTProto` ids.
pub fn build_req_pq_multi(nonce: &[u8; 16], message_id: i64) -> Result<Bytes, PqRsaError> {
    if message_id <= 0 || message_id % 4 != 0 {
        return Err(PqRsaError::InvalidMessageId);
    }
    let mut frame = Vec::with_capacity(40);
    frame.extend_from_slice(&0i64.to_le_bytes());
    frame.extend_from_slice(&message_id.to_le_bytes());
    frame.extend_from_slice(&20i32.to_le_bytes());
    frame.extend_from_slice(&REQ_PQ_MULTI.to_le_bytes());
    frame.extend_from_slice(nonce);
    Ok(Bytes::from(frame))
}

/// A validated `resPQ` body. `pq` is public; fingerprints name
/// trusted keys only and never carry key material from the wire.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResPq {
    /// Server nonce, exactly as received.
    pub server_nonce: [u8; 16],
    /// The public semiprime to factor, `15 <= pq <= 2^63 - 1`.
    pub pq: u64,
    /// 1 to [`MAX_FINGERPRINTS`] server key fingerprints.
    pub fingerprints: Vec<i64>,
}

/// Parse one `resPQ` TL body (constructor included) against the
/// query `nonce`. Every cap and canonical-form rule is checked
/// before the fingerprint list is allocated, and the body must be
/// consumed exactly with no trailing bytes.
///
/// # Errors
/// [`PqRsaError::NonceMismatch`] on nonce mismatch,
/// [`PqRsaError::InvalidPq`] on a non-canonical or out-of-range
/// `pq`, and [`PqRsaError::InvalidResPq`] on any other violation.
pub fn parse_res_pq(body: &[u8], expected_nonce: &[u8; 16]) -> Result<ResPq, PqRsaError> {
    if body.len() > MAX_RES_PQ_BODY || body.len() < 4 + 16 + 16 {
        return Err(PqRsaError::InvalidResPq);
    }
    let constructor = read_u32(body, 0)?;
    if constructor != RES_PQ {
        return Err(PqRsaError::InvalidResPq);
    }
    if &body[4..20] != expected_nonce {
        return Err(PqRsaError::NonceMismatch);
    }
    let mut server_nonce = [0u8; 16];
    server_nonce.copy_from_slice(&body[20..36]);
    let (pq_bytes, mut offset) = read_tl_bytes(body, 36, 8).map_err(|_| PqRsaError::InvalidPq)?;
    let pq = parse_pq_value(pq_bytes)?;
    if read_u32(body, offset)? != VECTOR {
        return Err(PqRsaError::InvalidResPq);
    }
    offset += 4;
    let count = read_i32(body, offset)?;
    offset += 4;
    let count = usize::try_from(count).map_err(|_| PqRsaError::InvalidResPq)?;
    if count == 0 || count > MAX_FINGERPRINTS {
        return Err(PqRsaError::InvalidResPq);
    }
    // Exact remaining length is proven before allocating the list.
    if body.len() - offset != count * 8 {
        return Err(PqRsaError::InvalidResPq);
    }
    let mut fingerprints = Vec::with_capacity(count);
    for index in 0..count {
        let at = offset + index * 8;
        let raw: [u8; 8] = body[at..at + 8]
            .try_into()
            .map_err(|_| PqRsaError::InvalidResPq)?;
        fingerprints.push(i64::from_le_bytes(raw));
    }
    Ok(ResPq {
        server_nonce,
        pq,
        fingerprints,
    })
}

/// Validate the canonical `pq` byte form and value range.
fn parse_pq_value(bytes: &[u8]) -> Result<u64, PqRsaError> {
    if bytes.is_empty() || bytes.len() > 8 || bytes[0] == 0 {
        return Err(PqRsaError::InvalidPq);
    }
    let mut value = 0u64;
    for byte in bytes {
        value = (value << 8) | u64::from(*byte);
    }
    if !(15..=MAX_PQ).contains(&value) || value % 2 == 0 {
        return Err(PqRsaError::InvalidPq);
    }
    Ok(value)
}

/// Read one canonical TL `bytes` field of at most `max_len` bytes.
/// The long form is rejected at these lengths, padding must be
/// zero, and bounds are checked before any copy.
fn read_tl_bytes(body: &[u8], offset: usize, max_len: usize) -> Result<(&[u8], usize), PqRsaError> {
    let first = *body.get(offset).ok_or(PqRsaError::InvalidResPq)?;
    if first >= 254 {
        // 254 is the long form, non-canonical at or below 253
        // bytes; 255 is never valid.
        return Err(PqRsaError::InvalidResPq);
    }
    let len = usize::from(first);
    if len > max_len {
        return Err(PqRsaError::InvalidResPq);
    }
    let padded = (1 + len).div_ceil(4) * 4;
    let end = offset.checked_add(padded).ok_or(PqRsaError::InvalidResPq)?;
    if end > body.len() {
        return Err(PqRsaError::InvalidResPq);
    }
    if body[offset + 1 + len..end].iter().any(|byte| *byte != 0) {
        return Err(PqRsaError::InvalidResPq);
    }
    Ok((&body[offset + 1..offset + 1 + len], end))
}

fn read_u32(body: &[u8], offset: usize) -> Result<u32, PqRsaError> {
    let raw: [u8; 4] = body
        .get(offset..offset + 4)
        .ok_or(PqRsaError::InvalidResPq)?
        .try_into()
        .map_err(|_| PqRsaError::InvalidResPq)?;
    Ok(u32::from_le_bytes(raw))
}

fn read_i32(body: &[u8], offset: usize) -> Result<i32, PqRsaError> {
    let raw: [u8; 4] = body
        .get(offset..offset + 4)
        .ok_or(PqRsaError::InvalidResPq)?
        .try_into()
        .map_err(|_| PqRsaError::InvalidResPq)?;
    Ok(i32::from_le_bytes(raw))
}

/// Select the trusted key named by the first matching fingerprint.
///
/// The trusted list is validated first (1 to 16 keys, no duplicate
/// fingerprints); a fingerprint with no trusted key is never
/// accepted from the wire.
///
/// # Errors
/// [`PqRsaError::NoMatchingRsaKey`] when the list is invalid, the
/// fingerprint list is empty or oversized, or nothing matches.
pub fn select_rsa_key<'a>(
    keys: &'a [RsaPublicKey],
    fingerprints: &[i64],
) -> Result<&'a RsaPublicKey, PqRsaError> {
    validate_server_keys(keys)?;
    if fingerprints.is_empty() || fingerprints.len() > MAX_FINGERPRINTS {
        return Err(PqRsaError::NoMatchingRsaKey);
    }
    for fingerprint in fingerprints {
        if let Some(key) = keys.iter().find(|key| key.fingerprint() == *fingerprint) {
            return Ok(key);
        }
    }
    Err(PqRsaError::NoMatchingRsaKey)
}

/// Factor `pq` into distinct odd primes `p < q`.
///
/// Deterministic Pollard-Brent with public fixed seeds and `u128`
/// modular multiplication; `pq` is public, so no entropy is used
/// and replays give identical results. The total budget is
/// [`PQ_FACTOR_BUDGET`] polynomial evaluations and
/// [`PQ_FACTOR_RESTARTS`] restarts.
///
/// # Errors
/// [`PqRsaError::InvalidPq`] when `pq` is out of range or not a
/// product of exactly two distinct odd primes, and
/// [`PqRsaError::PqFactorizationExhausted`] when the budget or
/// restart cap is exhausted.
pub fn factor_pq(pq: u64) -> Result<(u64, u64), PqRsaError> {
    let (p, q, _evaluations) = factor_pq_counted(pq, PQ_FACTOR_BUDGET, PQ_FACTOR_RESTARTS)?;
    Ok((p, q))
}

/// [`factor_pq`] with an explicit budget, returning the evaluation
/// count so tests can prove valid cases stay far from the cap.
fn factor_pq_counted(
    pq: u64,
    budget: u32,
    max_restarts: u16,
) -> Result<(u64, u64, u32), PqRsaError> {
    if !(15..=MAX_PQ).contains(&pq) || pq % 2 == 0 {
        return Err(PqRsaError::InvalidPq);
    }
    let mut state = FactorState {
        evaluations: 0,
        budget,
        restarts: 0,
        max_restarts,
    };
    let mut factors = Vec::new();
    let mut stack = vec![pq];
    while let Some(n) = stack.pop() {
        if factors.len() + stack.len() > 8 {
            return Err(PqRsaError::InvalidPq);
        }
        factor_one(n, &mut state, &mut factors, &mut stack)?;
        if factors.len() > 2 {
            return Err(PqRsaError::InvalidPq);
        }
    }
    if factors.len() != 2 {
        return Err(PqRsaError::InvalidPq);
    }
    factors.sort_unstable();
    let (p, q) = (factors[0], factors[1]);
    if p == q || p % 2 == 0 || q % 2 == 0 || p.checked_mul(q) != Some(pq) {
        return Err(PqRsaError::InvalidPq);
    }
    Ok((p, q, state.evaluations))
}

struct FactorState {
    evaluations: u32,
    budget: u32,
    restarts: u16,
    max_restarts: u16,
}

/// Reduce one stack entry: trial division by primes up to 1000,
/// then primality, then one Pollard-Brent split pushed back.
fn factor_one(
    mut n: u64,
    state: &mut FactorState,
    factors: &mut Vec<u64>,
    stack: &mut Vec<u64>,
) -> Result<(), PqRsaError> {
    for prime in small_primes() {
        if prime * prime > n {
            break;
        }
        while n.is_multiple_of(prime) {
            factors.push(prime);
            n /= prime;
            if factors.len() > 2 {
                return Err(PqRsaError::InvalidPq);
            }
        }
    }
    if n == 1 {
        return Ok(());
    }
    if is_prime_u64(n) {
        factors.push(n);
        return Ok(());
    }
    let divisor = pollard_brent(n, state)?;
    stack.push(divisor);
    stack.push(n / divisor);
    Ok(())
}

/// Primes up to 1000 by a fixed sieve; deterministic and public.
fn small_primes() -> Vec<u64> {
    let mut sieve = [true; 1001];
    sieve[0] = false;
    sieve[1] = false;
    for i in 2..=31 {
        if sieve[i] {
            let mut multiple = i * i;
            while multiple <= 1000 {
                sieve[multiple] = false;
                multiple += i;
            }
        }
    }
    (2..=1000usize)
        .filter(|&n| sieve[n])
        .map(|n| n as u64)
        .collect()
}

/// Deterministic Miller-Rabin for the full 64-bit range: the
/// first twelve prime bases are exact below 3.3e23, above 2^64.
/// This is public primality checking, not a crypto primitive.
fn is_prime_u64(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    for prime in [2u64, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37] {
        if n.is_multiple_of(prime) {
            return n == prime;
        }
    }
    let mut d = n - 1;
    let mut rounds = 0u32;
    while d % 2 == 0 {
        d /= 2;
        rounds += 1;
    }
    'bases: for base in [2u64, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37] {
        let mut x = pow_mod_u64(base, d, n);
        if x == 1 || x == n - 1 {
            continue;
        }
        for _ in 1..rounds {
            x = mul_mod_u64(x, x, n);
            if x == n - 1 {
                continue 'bases;
            }
        }
        return false;
    }
    true
}

fn mul_mod_u64(a: u64, b: u64, modulus: u64) -> u64 {
    // Callers keep modulus below 2^63, so the product fits u128.
    u64::try_from((u128::from(a) * u128::from(b)) % u128::from(modulus)).unwrap_or(0)
}

fn pow_mod_u64(mut base: u64, mut exponent: u64, modulus: u64) -> u64 {
    let mut result = 1u64;
    while exponent > 0 {
        if exponent % 2 == 1 {
            result = mul_mod_u64(result, base, modulus);
        }
        base = mul_mod_u64(base, base, modulus);
        exponent /= 2;
    }
    result
}

fn gcd_u64(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        let rest = a % b;
        a = b;
        b = rest;
    }
    a
}

/// One Pollard-Brent split of composite `n`. Seeds are public and
/// fixed (`y = 2`, `c = 1, 2, ...` per restart); a `gcd = n`
/// outcome backtracks step by step inside the same budget, then
/// moves to the next `c`.
fn pollard_brent(n: u64, state: &mut FactorState) -> Result<u64, PqRsaError> {
    loop {
        if state.restarts >= state.max_restarts {
            return Err(PqRsaError::PqFactorizationExhausted);
        }
        let c = u64::from(state.restarts) + 1;
        state.restarts += 1;
        if let Some(divisor) = brent_attempt(n, c, state)? {
            return Ok(divisor);
        }
    }
}

/// One Brent attempt; `Ok(None)` means restart with the next `c`.
fn brent_attempt(
    modulus: u64,
    constant: u64,
    state: &mut FactorState,
) -> Result<Option<u64>, PqRsaError> {
    let step = |anchor: u64, state: &mut FactorState| -> Result<u64, PqRsaError> {
        state.evaluations += 1;
        if state.evaluations > state.budget {
            return Err(PqRsaError::PqFactorizationExhausted);
        }
        Ok((mul_mod_u64(anchor, anchor, modulus) + constant) % modulus)
    };
    let mut current = 2u64;
    let mut range = 1u64;
    let mut product = 1u64;
    let mut divisor = 1u64;
    let mut anchor = 0u64;
    let mut saved = 0u64;
    while divisor == 1 {
        anchor = current;
        for _ in 0..range {
            current = step(current, state)?;
        }
        let mut k = 0u64;
        while k < range && divisor == 1 {
            saved = current;
            let batch = 128u64.min(range - k);
            for _ in 0..batch {
                current = step(current, state)?;
                product = mul_mod_u64(product, anchor.abs_diff(current), modulus);
            }
            divisor = gcd_u64(product, modulus);
            k += 128;
        }
        range = range.saturating_mul(2);
    }
    if divisor == modulus {
        // Backtrack one step at a time inside the same budget.
        loop {
            saved = step(saved, state)?;
            divisor = gcd_u64(anchor.abs_diff(saved), modulus);
            if divisor > 1 {
                break;
            }
        }
    }
    if divisor == modulus || divisor == 1 {
        return Ok(None);
    }
    Ok(Some(divisor))
}

/// Serialized `p_q_inner_data_dc` in a fixed wiped buffer. The
/// `new_nonce` inside is secret until the server answers, so the
/// buffer is redacted in `Debug` and zeroized on drop.
pub struct PqInnerData {
    buffer: [u8; 108],
    len: usize,
}

impl PqInnerData {
    /// The serialized bytes, at most 108 and always within the
    /// 144-byte `RSA_PAD` limit.
    #[must_use]
    pub fn as_slice(&self) -> &[u8] {
        &self.buffer[..self.len]
    }
}

impl fmt::Debug for PqInnerData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "PqInnerData({} bytes, <redacted>)", self.len)
    }
}

impl Drop for PqInnerData {
    fn drop(&mut self) {
        self.buffer.zeroize();
    }
}

/// Serialize `p_q_inner_data_dc`. The `dc` field comes only from
/// [`DcTarget::encoded_dc_id`]; a raw caller-supplied id is never
/// accepted. `p` and `q` are re-proven distinct odd primes with
/// `p < q` and `p * q == pq` before any byte is written.
///
/// # Errors
/// [`PqRsaError::InvalidInnerData`] on any field violation.
#[allow(clippy::many_single_char_names)] // pq, p, q are the spec names
pub fn build_p_q_inner_data_dc(
    pq: u64,
    p: u64,
    q: u64,
    nonce: &[u8; 16],
    server_nonce: &[u8; 16],
    new_nonce: &[u8; 32],
    target: DcTarget,
) -> Result<PqInnerData, PqRsaError> {
    if pq > MAX_PQ
        || p >= q
        || p.checked_mul(q) != Some(pq)
        || !is_prime_u64(p)
        || !is_prime_u64(q)
        || p % 2 == 0
        || q % 2 == 0
    {
        return Err(PqRsaError::InvalidInnerData);
    }
    let mut data = PqInnerData {
        buffer: [0u8; 108],
        len: 0,
    };
    let mut offset = 0usize;
    offset += write_u32(&mut data.buffer, offset, P_Q_INNER_DATA_DC);
    offset += write_tl_u64(&mut data.buffer, offset, pq);
    offset += write_tl_u64(&mut data.buffer, offset, p);
    offset += write_tl_u64(&mut data.buffer, offset, q);
    data.buffer[offset..offset + 16].copy_from_slice(nonce);
    offset += 16;
    data.buffer[offset..offset + 16].copy_from_slice(server_nonce);
    offset += 16;
    data.buffer[offset..offset + 32].copy_from_slice(new_nonce);
    offset += 32;
    let dc = target.encoded_dc_id().to_le_bytes();
    data.buffer[offset..offset + 4].copy_from_slice(&dc);
    offset += 4;
    data.len = offset;
    Ok(data)
}

fn write_u32(buffer: &mut [u8], offset: usize, value: u32) -> usize {
    buffer[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
    4
}

/// Write a positive integer as canonical TL `bytes`: shortest
/// big-endian form, one length byte, zero padding to a multiple
/// of four. Returns bytes written.
fn write_tl_u64(buffer: &mut [u8], offset: usize, value: u64) -> usize {
    let bytes = value.to_be_bytes();
    let first = bytes.iter().position(|byte| *byte != 0).unwrap_or(7);
    let payload = &bytes[first..];
    buffer[offset] = u8::try_from(payload.len()).unwrap_or(0);
    buffer[offset + 1..offset + 1 + payload.len()].copy_from_slice(payload);
    let padded = (1 + payload.len()).div_ceil(4) * 4;
    for byte in &mut buffer[offset + 1 + payload.len()..offset + padded] {
        *byte = 0;
    }
    padded
}

/// `RSA_PAD(data, key)` from the official `auth_key` page, step
/// 4.1, as fixed by `docs/research/004.md`: reject data over 144
/// bytes, pad randomly to 192, reverse, append
/// `SHA256(temp_key + padded)` for 224, AES-256-IGE encrypt with
/// `temp_key` and a zero IV on the single IGE implementation in
/// [`crate::encryption`], prepend `temp_key XOR SHA256(encrypted)`
/// for 256, retry with a fresh `temp_key` while the candidate is
/// at or above the modulus, then raise to the public exponent.
/// Output is exactly 256 big-endian bytes, left-padded with zeroes
/// by the fixed-size exponentiation. Every intermediate lives in a
/// fixed buffer wiped on every path; randomness comes only from
/// the external fallible [`Entropy`].
///
/// # Errors
/// [`PqRsaError::RsaPadDataTooLong`] before any entropy is drawn,
/// [`PqRsaError::Entropy`] when the source fails,
/// [`PqRsaError::RsaPadAttemptsExhausted`] after
/// [`MAX_RSA_PAD_ATTEMPTS`] candidates at or above the modulus,
/// and [`PqRsaError::InvalidRsaKey`] if exponentiation rejects the
/// already-validated key.
pub fn rsa_pad(
    data: &[u8],
    key: &RsaPublicKey,
    entropy: &mut dyn Entropy,
) -> Result<[u8; 256], PqRsaError> {
    rsa_pad_with_attempts(data, key, entropy, MAX_RSA_PAD_ATTEMPTS)
}

fn rsa_pad_with_attempts(
    data: &[u8],
    key: &RsaPublicKey,
    entropy: &mut dyn Entropy,
    max_attempts: u16,
) -> Result<[u8; 256], PqRsaError> {
    if data.len() > MAX_RSA_PAD_DATA_LEN {
        return Err(PqRsaError::RsaPadDataTooLong);
    }
    let mut padded = [0u8; 192];
    padded[..data.len()].copy_from_slice(data);
    if entropy.try_fill(&mut padded[data.len()..]).is_err() {
        padded.zeroize();
        return Err(PqRsaError::Entropy);
    }
    padded.reverse();
    let mut output = [0u8; 256];
    for _ in 0..max_attempts {
        let mut temp_key = [0u8; 32];
        if entropy.try_fill(&mut temp_key).is_err() {
            temp_key.zeroize();
            padded.zeroize();
            return Err(PqRsaError::Entropy);
        }
        let mut block = [0u8; 224];
        block[..192].copy_from_slice(&padded);
        let mut hasher = Sha256::new();
        hasher.update(temp_key);
        hasher.update(padded);
        let mut digest = hasher.finalize();
        block[192..].copy_from_slice(&digest);
        digest.zeroize();
        ige_encrypt(&temp_key, &[0u8; 32], &mut block);
        let mut mask = Sha256::digest(block);
        let mut candidate = [0u8; 256];
        for i in 0..32 {
            candidate[i] = temp_key[i] ^ mask[i];
        }
        candidate[32..].copy_from_slice(&block);
        mask.zeroize();
        temp_key.zeroize();
        block.zeroize();
        if candidate.as_slice() < key.modulus().as_slice() {
            let result = pow_mod_be(&candidate, key.exponent(), key.modulus(), &mut output);
            candidate.zeroize();
            padded.zeroize();
            if result.is_ok() {
                return Ok(output);
            }
            output.zeroize();
            return Err(PqRsaError::InvalidRsaKey);
        }
        candidate.zeroize();
    }
    padded.zeroize();
    Err(PqRsaError::RsaPadAttemptsExhausted)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unhex(text: &str) -> Vec<u8> {
        (0..text.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&text[i..i + 2], 16).unwrap_or(0))
            .collect()
    }

    // Official sample values (samples-auth_key, read 2026-12-30).
    const SAMPLE_NONCE: &str = "51A1143FC7A3666BE4BE54D6890A02DC";
    const SAMPLE_SERVER_NONCE: &str = "63248F6748214EAB8A2F4CC876E11974";
    const SAMPLE_NEW_NONCE: &str =
        "BF8CB5BD9C5B4FE7CF24D64D281F89311576D53C0DA65A83267E57315414C9A6";
    const SAMPLE_PQ: u64 = 3_358_800_871_349_344_843;
    const SAMPLE_P: u64 = 1_786_331_737;
    const SAMPLE_Q: u64 = 1_880_278_339;

    fn sample_res_pq_body() -> Vec<u8> {
        unhex(concat!(
            "63241605",
            "51A1143FC7A3666BE4BE54D6890A02DC",
            "63248F6748214EAB8A2F4CC876E11974",
            "082E9CDB98C80CDA4B000000",
            "15C4B51C",
            "03000000",
            "85FD64DE851D9DD0",
            "A5B7F709355FC30B",
            "216BE86C022BB4C3"
        ))
    }

    #[test]
    fn official_sample_req_pq_and_res_pq() {
        let nonce: [u8; 16] = unhex(SAMPLE_NONCE).try_into().unwrap_or([0; 16]);
        let frame = build_req_pq_multi(&nonce, 0x6a46_7061_0004_f478);
        assert_eq!(
            frame.map(|bytes| bytes.to_vec()),
            Ok(unhex(concat!(
                "0000000000000000",
                "78F404006170466A",
                "14000000",
                "F18E7EBE",
                "51A1143FC7A3666BE4BE54D6890A02DC"
            )))
        );
        let parsed = parse_res_pq(&sample_res_pq_body(), &nonce);
        assert_eq!(parsed.as_ref().map(|res| res.pq), Ok(SAMPLE_PQ));
        assert_eq!(
            parsed.as_ref().map(|res| res.server_nonce),
            Ok(unhex(SAMPLE_SERVER_NONCE).try_into().unwrap_or([0; 16]))
        );
        assert_eq!(parsed.map(|res| res.fingerprints.len()), Ok(3));
        assert_eq!(factor_pq(SAMPLE_PQ), Ok((SAMPLE_P, SAMPLE_Q)));
    }

    #[test]
    fn req_pq_rejects_invalid_outbound_message_ids() {
        let nonce = [7u8; 16];
        for message_id in [i64::MIN, -4, 0, 1, 2, 3] {
            assert_eq!(
                build_req_pq_multi(&nonce, message_id).err(),
                Some(PqRsaError::InvalidMessageId),
                "message_id {message_id} must be rejected"
            );
        }
        assert!(build_req_pq_multi(&nonce, 4).is_ok());
    }

    #[test]
    fn official_sample_inner_data_byte_for_byte() {
        let nonce: [u8; 16] = unhex(SAMPLE_NONCE).try_into().unwrap_or([0; 16]);
        let server_nonce: [u8; 16] = unhex(SAMPLE_SERVER_NONCE).try_into().unwrap_or([0; 16]);
        let new_nonce: [u8; 32] = unhex(SAMPLE_NEW_NONCE).try_into().unwrap_or([0; 32]);
        let target = DcTarget::new(2, false, false).unwrap_or_else(|_| {
            DcTarget::new(1, false, false).unwrap_or_else(|_| unreachable_target())
        });
        let data = build_p_q_inner_data_dc(
            SAMPLE_PQ,
            SAMPLE_P,
            SAMPLE_Q,
            &nonce,
            &server_nonce,
            &new_nonce,
            target,
        );
        assert_eq!(
            data.as_ref().map(|inner| inner.as_slice().to_vec()),
            Ok(unhex(concat!(
                "955FF5A9",
                "082E9CDB98C80CDA4B000000",
                "046A794259000000",
                "047012C543000000",
                "51A1143FC7A3666BE4BE54D6890A02DC",
                "63248F6748214EAB8A2F4CC876E11974",
                "BF8CB5BD9C5B4FE7CF24D64D281F8931",
                "1576D53C0DA65A83267E57315414C9A6",
                "02000000"
            )))
        );
        // dc comes only from DcTarget: test media encodes -(2+10000).
        let media = DcTarget::new(2, true, true);
        assert_eq!(media.map(DcTarget::encoded_dc_id), Ok(-10_002));
    }

    fn unreachable_target() -> DcTarget {
        // DcTarget::new(1, ..) cannot fail; this keeps tests free
        // of unwrap while staying unreachable.
        match DcTarget::new(1, false, false) {
            Ok(target) => target,
            Err(_) => std::process::abort(),
        }
    }

    #[test]
    fn res_pq_rejections() {
        let nonce: [u8; 16] = unhex(SAMPLE_NONCE).try_into().unwrap_or([0; 16]);
        let body = sample_res_pq_body();
        // Nonce mismatch.
        assert_eq!(
            parse_res_pq(&body, &[0u8; 16]).err(),
            Some(PqRsaError::NonceMismatch)
        );
        // Trailing bytes.
        let mut trailing = body.clone();
        trailing.extend_from_slice(&[0, 0, 0, 0]);
        assert_eq!(
            parse_res_pq(&trailing, &nonce).err(),
            Some(PqRsaError::InvalidResPq)
        );
        // Non-zero pq padding.
        let mut bad_padding = body.clone();
        bad_padding[36 + 9] = 1;
        assert_eq!(
            parse_res_pq(&bad_padding, &nonce).err(),
            Some(PqRsaError::InvalidPq)
        );
        // Leading zero in pq.
        let mut leading = body.clone();
        leading[36 + 1] = 0;
        assert_eq!(
            parse_res_pq(&leading, &nonce).err(),
            Some(PqRsaError::InvalidPq)
        );
        // Long-form pq length is non-canonical at 8 bytes.
        let mut long_form = body.clone();
        long_form[36] = 254;
        assert_eq!(
            parse_res_pq(&long_form, &nonce).err(),
            Some(PqRsaError::InvalidPq)
        );
        // Fingerprint count above the cap, checked before alloc.
        let mut many = body.clone();
        many[52..56].copy_from_slice(&65i32.to_le_bytes());
        assert_eq!(
            parse_res_pq(&many, &nonce).err(),
            Some(PqRsaError::InvalidResPq)
        );
        // Zero fingerprints.
        let mut zero_count = body;
        zero_count[52..56].copy_from_slice(&0i32.to_le_bytes());
        assert_eq!(
            parse_res_pq(&zero_count, &nonce).err(),
            Some(PqRsaError::InvalidResPq)
        );
    }

    #[test]
    fn factor_pq_rejections_and_budget() {
        // Prime, square, equal factors, three factors, even, small.
        assert_eq!(factor_pq(1_786_331_737), Err(PqRsaError::InvalidPq));
        assert_eq!(factor_pq(1013 * 1013), Err(PqRsaError::InvalidPq));
        assert_eq!(factor_pq(1013 * 1013 * 1013), Err(PqRsaError::InvalidPq));
        assert_eq!(factor_pq(15 * 17 * 19), Err(PqRsaError::InvalidPq));
        assert_eq!(factor_pq(2 * 1013), Err(PqRsaError::InvalidPq));
        assert_eq!(factor_pq(14), Err(PqRsaError::InvalidPq));
        assert_eq!(factor_pq(1 << 63), Err(PqRsaError::InvalidPq));
        // gcd = pq on c = 1 restarts to c = 2 within budget.
        assert_eq!(factor_pq(1013 * 1109), Ok((1013, 1109)));
        // Semiprime near 2^63 with factors near 2^31.
        let pq = 2_147_483_647u64 * 4_294_967_291u64;
        let counted = factor_pq_counted(pq, PQ_FACTOR_BUDGET, PQ_FACTOR_RESTARTS);
        assert_eq!(
            counted.map(|(p, q, _)| (p, q)),
            Ok((2_147_483_647, 4_294_967_291))
        );
        let evaluations = counted.map_or(u32::MAX, |(_, _, evals)| evals);
        assert!(
            evaluations < PQ_FACTOR_BUDGET / 4,
            "evaluations {evaluations} too close to budget"
        );
        // A shrunk budget exhausts with the named error.
        assert_eq!(
            factor_pq_counted(pq, 10, PQ_FACTOR_RESTARTS).err(),
            Some(PqRsaError::PqFactorizationExhausted)
        );
        assert_eq!(
            factor_pq_counted(pq, PQ_FACTOR_BUDGET, 0).err(),
            Some(PqRsaError::PqFactorizationExhausted)
        );
    }

    fn test_key(modulus_first: u8) -> RsaPublicKey {
        let mut modulus = [0u8; 256];
        modulus[0] = modulus_first;
        modulus[255] = 1;
        RsaPublicKey::new(modulus, &[3]).unwrap_or_else(|_| {
            let mut fallback = [0xffu8; 256];
            fallback[255] = 1;
            RsaPublicKey::new(fallback, &[3]).unwrap_or_else(|_| unreachable_key())
        })
    }

    fn unreachable_key() -> RsaPublicKey {
        match RsaPublicKey::new([0xffu8; 256], &[3]) {
            Ok(key) => key,
            Err(_) => std::process::abort(),
        }
    }

    #[test]
    fn select_rsa_key_by_fingerprint() {
        let key = test_key(0xc0);
        let fingerprint = key.fingerprint();
        let keys = [key];
        assert_eq!(
            select_rsa_key(&keys, &[1, fingerprint]).map(RsaPublicKey::fingerprint),
            Ok(fingerprint)
        );
        assert_eq!(
            select_rsa_key(&keys, &[1, 2]).err(),
            Some(PqRsaError::NoMatchingRsaKey)
        );
        assert_eq!(
            select_rsa_key(&keys, &[]).err(),
            Some(PqRsaError::NoMatchingRsaKey)
        );
        assert_eq!(
            select_rsa_key(&[], &[fingerprint]).err(),
            Some(PqRsaError::NoMatchingRsaKey)
        );
        let too_many = vec![0i64; MAX_FINGERPRINTS + 1];
        assert_eq!(
            select_rsa_key(&keys, &too_many).err(),
            Some(PqRsaError::NoMatchingRsaKey)
        );
    }

    #[test]
    fn inner_data_rejections() {
        let nonce = [1u8; 16];
        let server_nonce = [2u8; 16];
        let new_nonce = [3u8; 32];
        let target = DcTarget::new(2, false, false).unwrap_or_else(|_| unreachable_target());
        // p >= q, wrong product, composite factor.
        assert_eq!(
            build_p_q_inner_data_dc(
                SAMPLE_PQ,
                SAMPLE_Q,
                SAMPLE_P,
                &nonce,
                &server_nonce,
                &new_nonce,
                target,
            )
            .err(),
            Some(PqRsaError::InvalidInnerData)
        );
        assert_eq!(
            build_p_q_inner_data_dc(
                SAMPLE_PQ,
                1013,
                1109,
                &nonce,
                &server_nonce,
                &new_nonce,
                target,
            )
            .err(),
            Some(PqRsaError::InvalidInnerData)
        );
        assert_eq!(
            build_p_q_inner_data_dc(
                15 * 1013,
                15,
                1013,
                &nonce,
                &server_nonce,
                &new_nonce,
                target,
            )
            .err(),
            Some(PqRsaError::InvalidInnerData)
        );
        // Distinct odd primes whose product exceeds 2^63 - 1.
        let over_cap_p = 2_147_483_647u64;
        let over_cap_q = 4_294_967_311u64;
        assert!(over_cap_p * over_cap_q > MAX_PQ);
        assert_eq!(
            build_p_q_inner_data_dc(
                over_cap_p * over_cap_q,
                over_cap_p,
                over_cap_q,
                &nonce,
                &server_nonce,
                &new_nonce,
                target,
            )
            .err(),
            Some(PqRsaError::InvalidInnerData)
        );
    }

    struct ScriptEntropy {
        chunks: Vec<Vec<u8>>,
        calls: usize,
        fail_on: Option<usize>,
    }

    impl ScriptEntropy {
        fn new(chunks: Vec<Vec<u8>>) -> Self {
            Self {
                chunks,
                calls: 0,
                fail_on: None,
            }
        }
    }

    impl Entropy for ScriptEntropy {
        fn try_fill(&mut self, buf: &mut [u8]) -> Result<(), crate::EntropyError> {
            let call = self.calls;
            self.calls += 1;
            if self.fail_on == Some(call) {
                return Err(crate::EntropyError);
            }
            let chunk = self.chunks.get(call).ok_or(crate::EntropyError)?;
            if chunk.len() != buf.len() {
                return Err(crate::EntropyError);
            }
            buf.copy_from_slice(chunk);
            Ok(())
        }
    }

    #[test]
    fn rsa_pad_pinned_vector() {
        // Official sample inner data; the sample page publishes
        // neither temp_key nor the modulus, so padding, temp_key,
        // and key are fixed here and the expected output was
        // computed independently (openssl AES-256-ECB blocks under
        // the IGE chaining formula, hashlib SHA256, Python pow).
        let data = unhex(concat!(
            "955FF5A9082E9CDB98C80CDA4B000000046A794259000000",
            "047012C54300000051A1143FC7A3666BE4BE54D6890A02DC",
            "63248F6748214EAB8A2F4CC876E11974BF8CB5BD9C5B4FE7",
            "CF24D64D281F89311576D53C0DA65A83267E57315414C9A6",
            "02000000"
        ));
        assert_eq!(data.len(), 100);
        let padding: Vec<u8> = (0xa0u8..0xa0 + 92).collect();
        let temp_key: Vec<u8> = (0u8..32).collect();
        let mut entropy = ScriptEntropy::new(vec![padding, temp_key]);
        let output = rsa_pad(&data, &test_key(0xf0), &mut entropy);
        assert_eq!(entropy.calls, 2);
        assert_eq!(
            output.map(|bytes| bytes.to_vec()),
            Ok(unhex(concat!(
                "7bb6ce2f7dc0610877f0e55a84b4a38a9b601e60050f0940e4cf82a29e5384a9",
                "a73b3f793139c28b82415b007946f20de185b161fbc312231a3ff4a37cafb565",
                "d99cad63fd8a7a7d69ca1fd16242e945cf2ce3317d168bfbfb5079a11fc4685a",
                "aa801945bea11bd6c6f670dac1b0bb0a2e4461f561c98ac38c97f795a034fcc8",
                "006fb3230fb7b96036bb7075ae4a2a874766c4e1d3d74aabd3eb3bf86789f361",
                "3a151cb780e231a470898952b20feb19c5158dbdd97c948f24838ede8455e429",
                "930d28098b1fbb35a4a8d3635be6aa11a604e5206a680c753474fc29b8f567b7",
                "6d7c6abedf4fdd719965842d19a625026861bb18f42973659f86d4562203b1da"
            )))
        );
    }

    #[test]
    fn rsa_pad_retries_then_succeeds_and_exhausts() {
        // Modulus 0x80..01: temp_key 0x00.. and 0x01.. give
        // candidates at or above it, 0x04.. gives one below
        // (verified by the same independent computation).
        let data = b"rsa-pad-retry";
        let padding = vec![0x50u8; 192 - data.len()];
        let mut entropy = ScriptEntropy::new(vec![padding.clone(), vec![0u8; 32], vec![4u8; 32]]);
        let output = rsa_pad(data, &test_key(0x80), &mut entropy);
        assert_eq!(entropy.calls, 3);
        assert_eq!(
            output.map(|bytes| bytes.to_vec()),
            Ok(unhex(concat!(
                "0d0c8ba3720009c1c221f6791e096524348867e313197da9256862db445e4c74",
                "9d357c7b8f7429dd97d0e68b9984bd35f13322f3e11c22b31ed021323fa98d78",
                "1f50f7b489f281f35ad3013501c155e36b9d612c8a9d0c32f788b36644688177",
                "97b79a22ada0dec73b46377b04bc3c5086b6b530e9dd4706613a55a4ad8870d7",
                "1a8f5afea2caccb12f2ca0894d8fb748a3e5322e440253b017afce4eefb341fd",
                "6396444c09e5c56e56460fc37a4e8d855b90bac42666c688e56df065d5dc934d",
                "660ef801d5286b844169d4b0a992e898cf9e985e161f5edec25fb9c7749e23c7",
                "d850d09bac88a98903f96bd66ebbde62886481253c4721572a70ec9de583f8a5"
            )))
        );
        // Two failing candidates exhaust a two-attempt cap with
        // the named error; the public cap is 128.
        assert_eq!(MAX_RSA_PAD_ATTEMPTS, 128);
        let mut entropy = ScriptEntropy::new(vec![padding, vec![0u8; 32], vec![1u8; 32]]);
        assert_eq!(
            rsa_pad_with_attempts(data, &test_key(0x80), &mut entropy, 2).err(),
            Some(PqRsaError::RsaPadAttemptsExhausted)
        );
        assert_eq!(entropy.calls, 3);
    }

    #[test]
    fn rsa_pad_length_and_entropy_failures() {
        let key = test_key(0xf0);
        // 145 bytes rejected before any entropy is drawn.
        let mut entropy = ScriptEntropy::new(vec![]);
        assert_eq!(
            rsa_pad(&[7u8; 145], &key, &mut entropy).err(),
            Some(PqRsaError::RsaPadDataTooLong)
        );
        assert_eq!(entropy.calls, 0);
        // Exactly 144 bytes succeeds with 48 padding bytes.
        let mut entropy = ScriptEntropy::new(vec![vec![0x5au8; 48], (0u8..32).collect()]);
        let output = rsa_pad(&[7u8; 144], &key, &mut entropy);
        assert_eq!(output.map(|bytes| bytes.len()), Ok(256));
        // Entropy failure while padding, then while drawing
        // temp_key: named error, no partial secret used.
        let mut entropy = ScriptEntropy::new(vec![vec![0u8; 92], vec![0u8; 32]]);
        entropy.fail_on = Some(0);
        assert_eq!(
            rsa_pad(&[7u8; 100], &key, &mut entropy).err(),
            Some(PqRsaError::Entropy)
        );
        let mut entropy = ScriptEntropy::new(vec![vec![0u8; 92], vec![0u8; 32]]);
        entropy.fail_on = Some(1);
        assert_eq!(
            rsa_pad(&[7u8; 100], &key, &mut entropy).err(),
            Some(PqRsaError::Entropy)
        );
    }
}
