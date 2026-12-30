//! Task 019: `server_DH_params_ok` decryption and DH checks.
//!
//! Implements the `docs/research/004.md` contract for the third
//! handshake step: derive the temporary AES key and IV from
//! `new_nonce` and `server_nonce` exactly as in step 6 of
//! <https://core.telegram.org/mtproto/auth_key>, decrypt
//! `encrypted_answer` in place inside the owned frame with the
//! single IGE implementation in [`crate::encryption`], verify the
//! SHA1 prefix in constant time before any inner field is read,
//! match both nonces, verify `dh_prime` is a safe 2048-bit prime
//! with 64 fresh Miller-Rabin bases per number drawn from the
//! external [`Entropy`], check the published `g` condition from
//! <https://core.telegram.org/mtproto/security_guidelines>, and
//! enforce the strong `g_a` bounds. The whole frame is wiped on
//! every return path. Computing `g_b` and completing the DH
//! exchange is task 020, out of scope here.

use std::fmt;

use sha1::{Digest, Sha1};
use zeroize::Zeroize;

use crate::encryption::ige_decrypt;
use crate::{Entropy, ProtoError, WaitingState, classify_inbound, pow_mod_be};

/// Minimum `encrypted_answer` length, rejected before decryption.
/// Source: `docs/research/004.md` size-cap table.
pub const MIN_ENCRYPTED_ANSWER_LEN: usize = 576;
/// Maximum `encrypted_answer` length, rejected before decryption.
/// Source: `docs/research/004.md` size-cap table.
pub const MAX_ENCRYPTED_ANSWER_LEN: usize = 592;
/// Miller-Rabin bases drawn per number (`dh_prime` and its half).
/// Source: `docs/research/004.md`; error bound `4^-64 = 2^-128`.
pub const MILLER_RABIN_ROUNDS: usize = 64;
/// Maximum complete successful `(g, dh_prime)` results a
/// caller-owned [`DhPrimeCache`] may hold.
/// Source: `docs/research/004.md` cache contract.
pub const MAX_DH_PRIME_CACHE_ENTRIES: usize = 4;

/// `server_DH_params_ok` constructor id from the official schema.
const SERVER_DH_PARAMS_OK: u32 = 0xd0e8_075c;
/// `server_DH_inner_data` constructor id from the official schema.
const SERVER_DH_INNER_DATA: u32 = 0xb589_0dba;
/// Rejected base candidates tolerated per Miller-Rabin base before
/// the entropy source is declared failed. Acceptance probability
/// per draw is above one half, so exhaustion is unreachable with a
/// working CSPRNG; the bound only stops an open loop.
const MAX_BASE_DRAWS: usize = 128;
/// Small primes for trial division before Miller-Rabin.
const SMALL_PRIMES: [u32; 25] = [
    2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53, 59, 61, 67, 71, 73, 79, 83, 89, 97,
];

/// Named task 019 errors. No variant carries secret bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ServerDhError {
    /// Transport payload `-404`: restart the whole handshake.
    HandshakeRejected404,
    /// Transport payload `-444`: correct target or endpoint first.
    InvalidDcTarget444,
    /// Envelope, outer TL structure, or `encrypted_answer` size
    /// outside the contract, rejected before decryption.
    InvalidFrame,
    /// Outer or inner nonce does not match the handshake nonces.
    NonceMismatch,
    /// SHA1 prefix matches no padding length in `0..=15`, or more
    /// than one; no inner field was read.
    Sha1Mismatch,
    /// Inner TL structure is malformed or non-canonical.
    InvalidInnerData,
    /// `dh_prime` is short, even, or not a safe 2048-bit prime.
    UnsafeDhPrime,
    /// `g` outside `2..=7` or failing its published condition.
    InvalidG,
    /// `g_a` outside the strong bounds.
    GaOutOfRange,
    /// External entropy failed; no partial result was accepted.
    Entropy,
}

impl fmt::Display for ServerDhError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            Self::HandshakeRejected404 => "handshake rejected by transport payload -404",
            Self::InvalidDcTarget444 => "invalid DC target reported by transport payload -444",
            Self::InvalidFrame => "invalid server_DH_params_ok frame",
            Self::NonceMismatch => "server DH nonce mismatch",
            Self::Sha1Mismatch => "server DH answer SHA1 mismatch",
            Self::InvalidInnerData => "invalid server_DH_inner_data",
            Self::UnsafeDhPrime => "unsafe dh_prime",
            Self::InvalidG => "invalid DH generator g",
            Self::GaOutOfRange => "g_a outside strong bounds",
            Self::Entropy => "external entropy failed",
        };
        f.write_str(text)
    }
}

impl std::error::Error for ServerDhError {}

/// A fully verified `server_DH_inner_data`. `dh_prime` and `g_a`
/// are public server values, normalized to exactly 256 big-endian
/// bytes; `Debug` still prints lengths only.
#[derive(Clone, PartialEq, Eq)]
pub struct ServerDhInner {
    /// Generator, `2..=7`, condition verified against `dh_prime`.
    pub g: u8,
    /// Safe 2048-bit prime, exactly 256 big-endian bytes.
    pub dh_prime: [u8; 256],
    /// Server DH public value, left-padded to 256 big-endian bytes,
    /// inside the strong bounds.
    pub g_a: [u8; 256],
    /// Server unix time in seconds, positive; the offset against
    /// local time is task 020 state, not computed here.
    pub server_time: i32,
}

impl fmt::Debug for ServerDhInner {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ServerDhInner")
            .field("g", &self.g)
            .field("dh_prime_len", &self.dh_prime.len())
            .field("g_a_len", &self.g_a.len())
            .field("server_time", &self.server_time)
            .finish()
    }
}

/// Caller-owned cache of complete successful `(g, dh_prime)`
/// verifications, at most [`MAX_DH_PRIME_CACHE_ENTRIES`] entries
/// keyed by the exact bytes. Only
/// [`parse_server_dh_params_ok`] inserts, and only after the whole
/// answer verifies, so a partial or failed result can never enter.
/// A hit skips the Miller-Rabin work only; SHA1, nonces, the `g`
/// condition, and the `g_a` bounds are still checked every time.
#[derive(Default)]
pub struct DhPrimeCache {
    entries: Vec<(u8, [u8; 256])>,
}

impl DhPrimeCache {
    /// An empty cache.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Number of cached complete verifications, at most
    /// [`MAX_DH_PRIME_CACHE_ENTRIES`].
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether the cache holds no verification yet.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    fn contains(&self, g: u8, dh_prime: &[u8; 256]) -> bool {
        self.entries
            .iter()
            .any(|(cached_g, cached_prime)| *cached_g == g && cached_prime == dh_prime)
    }

    fn insert(&mut self, g: u8, dh_prime: [u8; 256]) {
        if self.contains(g, &dh_prime) {
            return;
        }
        if self.entries.len() >= MAX_DH_PRIME_CACHE_ENTRIES {
            self.entries.remove(0);
        }
        self.entries.push((g, dh_prime));
    }
}

impl fmt::Debug for DhPrimeCache {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DhPrimeCache")
            .field("entries", &self.entries.len())
            .finish()
    }
}

/// Verify one `server_DH_params_ok` frame end to end.
///
/// `frame` is the whole owned inbound payload (envelope included)
/// already ordered by the handshake state machine; it is wiped
/// completely on every return path, success included, after the
/// verified fields are copied out. `encrypted_answer` is decrypted
/// in place inside `frame`; no plaintext copy is allocated.
/// `new_nonce` stays the caller's secret to wipe.
///
/// # Errors
/// The named [`ServerDhError`] for the first violated rule; every
/// error is terminal for the handshake attempt and nothing partial
/// is returned or cached.
pub fn parse_server_dh_params_ok(
    frame: &mut [u8],
    nonce: &[u8; 16],
    server_nonce: &[u8; 16],
    new_nonce: &[u8; 32],
    entropy: &mut dyn Entropy,
    cache: &mut DhPrimeCache,
) -> Result<ServerDhInner, ServerDhError> {
    let result = parse_inner(frame, nonce, server_nonce, new_nonce, entropy, cache);
    frame.zeroize();
    result
}

fn parse_inner(
    frame: &mut [u8],
    nonce: &[u8; 16],
    server_nonce: &[u8; 16],
    new_nonce: &[u8; 32],
    entropy: &mut dyn Entropy,
    cache: &mut DhPrimeCache,
) -> Result<ServerDhInner, ServerDhError> {
    classify_inbound(WaitingState::ServerDhParams, frame, None).map_err(|error| match error {
        ProtoError::HandshakeRejected404 => ServerDhError::HandshakeRejected404,
        ProtoError::InvalidDcTarget444 => ServerDhError::InvalidDcTarget444,
        _ => ServerDhError::InvalidFrame,
    })?;
    // Envelope (20) + constructor (4) + nonce (16) + server_nonce
    // (16); classify_inbound proved the body cap, so the outer
    // fields fit whenever the TL bytes field below does.
    if frame.len() < 56 || frame[20..24] != SERVER_DH_PARAMS_OK.to_le_bytes() {
        return Err(ServerDhError::InvalidFrame);
    }
    if !constant_time_eq(&frame[24..40], nonce) || !constant_time_eq(&frame[40..56], server_nonce) {
        return Err(ServerDhError::NonceMismatch);
    }
    let (answer_start, answer_len, next) = read_tl_bytes(frame, 56)?;
    if next != frame.len()
        || !(MIN_ENCRYPTED_ANSWER_LEN..=MAX_ENCRYPTED_ANSWER_LEN).contains(&answer_len)
        || answer_len % 16 != 0
    {
        return Err(ServerDhError::InvalidFrame);
    }
    let (mut tmp_key, mut tmp_iv) = derive_tmp_key_iv(new_nonce, server_nonce);
    ige_decrypt(
        &tmp_key,
        &tmp_iv,
        &mut frame[answer_start..answer_start + answer_len],
    );
    tmp_key.zeroize();
    tmp_iv.zeroize();
    let plaintext = &frame[answer_start..answer_start + answer_len];
    let answer = verify_sha1_prefix(plaintext)?;
    let inner = parse_inner_data(answer)?;
    if !constant_time_eq(&inner.nonce, nonce)
        || !constant_time_eq(&inner.server_nonce, server_nonce)
    {
        return Err(ServerDhError::NonceMismatch);
    }
    let g = u8::try_from(inner.g).map_err(|_| ServerDhError::InvalidG)?;
    if !(2..=7).contains(&g) {
        return Err(ServerDhError::InvalidG);
    }
    // Cheap structural prime rejection (even, small factor)
    // precedes the g condition, so an obviously unsafe prime is
    // named as such; the expensive Miller-Rabin runs only after
    // every cheap check passes.
    if has_small_factor(&inner.dh_prime) {
        return Err(ServerDhError::UnsafeDhPrime);
    }
    if !g_condition_ok(g, &inner.dh_prime) {
        return Err(ServerDhError::InvalidG);
    }
    if !in_strong_bounds(&inner.g_a, &inner.dh_prime) {
        return Err(ServerDhError::GaOutOfRange);
    }
    if !cache.contains(g, &inner.dh_prime) {
        verify_safe_prime(&inner.dh_prime, entropy)?;
    }
    // Only a complete successful verification enters the cache.
    cache.insert(g, inner.dh_prime);
    Ok(ServerDhInner {
        g,
        dh_prime: inner.dh_prime,
        g_a: inner.g_a,
        server_time: inner.server_time,
    })
}

/// Temporary AES key and IV from step 6 of the official
/// `auth_key` page, literally:
/// `tmp_aes_key = SHA1(new_nonce + server_nonce) +
/// SHA1(server_nonce + new_nonce)[0..12]`,
/// `tmp_aes_iv = SHA1(server_nonce + new_nonce)[12..20] +
/// SHA1(new_nonce + new_nonce) + new_nonce[0..4]`.
pub(crate) fn derive_tmp_key_iv(
    new_nonce: &[u8; 32],
    server_nonce: &[u8; 16],
) -> ([u8; 32], [u8; 32]) {
    let mut hash1 = Sha1::new();
    hash1.update(new_nonce);
    hash1.update(server_nonce);
    let mut hash1 = hash1.finalize();
    let mut hash2 = Sha1::new();
    hash2.update(server_nonce);
    hash2.update(new_nonce);
    let mut hash2 = hash2.finalize();
    let mut hash3 = Sha1::new();
    hash3.update(new_nonce);
    hash3.update(new_nonce);
    let mut hash3 = hash3.finalize();
    let mut key = [0u8; 32];
    key[..20].copy_from_slice(&hash1);
    key[20..].copy_from_slice(&hash2[..12]);
    let mut iv = [0u8; 32];
    iv[..8].copy_from_slice(&hash2[12..20]);
    iv[8..28].copy_from_slice(&hash3);
    iv[28..].copy_from_slice(&new_nonce[..4]);
    hash1.zeroize();
    hash2.zeroize();
    hash3.zeroize();
    (key, iv)
}

/// `answer_with_hash = SHA1(answer) + answer + padding`, padding
/// 0 to 15 random bytes to a multiple of 16. The padding length is
/// unknown, so every length in `0..=15` is tried and compared in
/// constant time; exactly one must match. No inner field is read
/// before this succeeds, and excess padding matches nothing.
fn verify_sha1_prefix(plaintext: &[u8]) -> Result<&[u8], ServerDhError> {
    if plaintext.len() < 20 {
        return Err(ServerDhError::Sha1Mismatch);
    }
    let mut matches = 0usize;
    let mut answer_len = 0usize;
    for padding in 0..=15usize {
        if plaintext.len() < 20 + padding {
            break;
        }
        let candidate_len = plaintext.len() - 20 - padding;
        let mut digest = Sha1::digest(&plaintext[20..20 + candidate_len]);
        if constant_time_eq(&digest, &plaintext[..20]) {
            matches += 1;
            answer_len = candidate_len;
        }
        digest.zeroize();
    }
    if matches != 1 {
        return Err(ServerDhError::Sha1Mismatch);
    }
    Ok(&plaintext[20..20 + answer_len])
}

struct RawInner {
    nonce: [u8; 16],
    server_nonce: [u8; 16],
    g: i32,
    dh_prime: [u8; 256],
    g_a: [u8; 256],
    server_time: i32,
}

/// Parse `server_DH_inner_data` exactly: constructor, nonces, `g`,
/// `dh_prime` string, `g_a` string, `server_time`, no trailing
/// bytes. Canonical TL bytes only; size caps are checked before
/// any copy.
fn parse_inner_data(answer: &[u8]) -> Result<RawInner, ServerDhError> {
    if answer.len() < 40
        || u32::from_le_bytes(
            answer[0..4]
                .try_into()
                .map_err(|_| ServerDhError::InvalidInnerData)?,
        ) != SERVER_DH_INNER_DATA
    {
        return Err(ServerDhError::InvalidInnerData);
    }
    let mut nonce = [0u8; 16];
    nonce.copy_from_slice(&answer[4..20]);
    let mut server_nonce = [0u8; 16];
    server_nonce.copy_from_slice(&answer[20..36]);
    let g = i32::from_le_bytes(
        answer[36..40]
            .try_into()
            .map_err(|_| ServerDhError::InvalidInnerData)?,
    );
    let (prime_start, prime_len, next) =
        read_tl_bytes(answer, 40).map_err(|_| ServerDhError::InvalidInnerData)?;
    if prime_len != 256 || answer[prime_start] & 0x80 == 0 {
        return Err(ServerDhError::UnsafeDhPrime);
    }
    let mut dh_prime = [0u8; 256];
    dh_prime.copy_from_slice(&answer[prime_start..prime_start + 256]);
    let (ga_start, ga_len, next) =
        read_tl_bytes(answer, next).map_err(|_| ServerDhError::InvalidInnerData)?;
    if !(249..=256).contains(&ga_len) {
        return Err(ServerDhError::GaOutOfRange);
    }
    if answer[ga_start] == 0 {
        return Err(ServerDhError::InvalidInnerData);
    }
    let mut g_a = [0u8; 256];
    g_a[256 - ga_len..].copy_from_slice(&answer[ga_start..ga_start + ga_len]);
    if answer.len() != next + 4 {
        return Err(ServerDhError::InvalidInnerData);
    }
    let server_time = i32::from_le_bytes(
        answer[next..next + 4]
            .try_into()
            .map_err(|_| ServerDhError::InvalidInnerData)?,
    );
    if server_time <= 0 {
        return Err(ServerDhError::InvalidInnerData);
    }
    Ok(RawInner {
        nonce,
        server_nonce,
        g,
        dh_prime,
        g_a,
        server_time,
    })
}

/// Read one canonical TL `bytes` field at `offset`: short form
/// below 254, long form `254` plus 3-byte little-endian length at
/// 254 and above, zero padding to a multiple of four. Returns the
/// payload start, payload length, and the offset after padding.
fn read_tl_bytes(buffer: &[u8], offset: usize) -> Result<(usize, usize, usize), ServerDhError> {
    let first = *buffer.get(offset).ok_or(ServerDhError::InvalidFrame)?;
    let (header_len, len) = match first {
        0..=253 => (1, usize::from(first)),
        254 => {
            let bytes = buffer
                .get(offset + 1..offset + 4)
                .ok_or(ServerDhError::InvalidFrame)?;
            let len =
                usize::from(bytes[0]) | usize::from(bytes[1]) << 8 | usize::from(bytes[2]) << 16;
            if len < 254 {
                return Err(ServerDhError::InvalidFrame);
            }
            (4, len)
        }
        255 => return Err(ServerDhError::InvalidFrame),
    };
    let start = offset + header_len;
    let end = start.checked_add(len).ok_or(ServerDhError::InvalidFrame)?;
    let padded_end = offset + (header_len + len).div_ceil(4) * 4;
    if padded_end > buffer.len() || buffer[end..padded_end].iter().any(|byte| *byte != 0) {
        return Err(ServerDhError::InvalidFrame);
    }
    Ok((start, len, padded_end))
}

pub(crate) fn constant_time_eq(left: &[u8], right: &[u8]) -> bool {
    if left.len() != right.len() {
        return false;
    }
    let mut diff = 0u8;
    for (a, b) in left.iter().zip(right) {
        diff |= a ^ b;
    }
    diff == 0
}

/// The published condition for `g` to generate the prime-order
/// subgroup, from the official security guidelines: `p mod 8 = 7`
/// for `g = 2`; `p mod 3 = 2` for `g = 3`; no condition for
/// `g = 4`; `p mod 5 = 1 or 4` for `g = 5`; `p mod 24 = 19 or
/// 23` for `g = 6`; `p mod 7 = 3, 5 or 6` for `g = 7`.
fn g_condition_ok(g: u8, dh_prime: &[u8; 256]) -> bool {
    match g {
        2 => mod_small(dh_prime, 8) == 7,
        3 => mod_small(dh_prime, 3) == 2,
        4 => true,
        5 => matches!(mod_small(dh_prime, 5), 1 | 4),
        6 => matches!(mod_small(dh_prime, 24), 19 | 23),
        7 => matches!(mod_small(dh_prime, 7), 3 | 5 | 6),
        _ => false,
    }
}

fn mod_small(value: &[u8], modulus: u32) -> u32 {
    let mut remainder = 0u32;
    for byte in value {
        remainder = (remainder * 256 + u32::from(*byte)) % modulus;
    }
    remainder
}

/// Strong bounds, inclusive: `2^(2048-64) <= value <=
/// dh_prime - 2^(2048-64)`, which also implies
/// `1 < value < dh_prime - 1`. Applies to `g_a` here and to
/// `g_b` in task 020.
pub(crate) fn in_strong_bounds(g_a: &[u8; 256], dh_prime: &[u8; 256]) -> bool {
    let mut low = [0u8; 256];
    low[7] = 1; // 2^1984 in 256 big-endian bytes.
    if g_a < &low {
        return false;
    }
    let mut upper = *dh_prime;
    subtract(&mut upper, &low);
    g_a <= &upper
}

/// `value -= subtrahend` on equal-length big-endian bytes; the
/// caller guarantees `value >= subtrahend`.
fn subtract(value: &mut [u8; 256], subtrahend: &[u8; 256]) {
    let mut borrow = 0i16;
    for i in (0..256).rev() {
        let diff = i16::from(value[i]) - i16::from(subtrahend[i]) - borrow;
        if diff < 0 {
            value[i] = u8::try_from(diff + 256).unwrap_or(0);
            borrow = 1;
        } else {
            value[i] = u8::try_from(diff).unwrap_or(0);
            borrow = 0;
        }
    }
}

/// Safe-prime verification: `dh_prime` and `(dh_prime - 1) / 2`
/// both prime, each with [`MILLER_RABIN_ROUNDS`] fresh bases.
/// The 256-byte top-bit form already proved
/// `2^2047 < dh_prime < 2^2048` once evenness is excluded.
fn verify_safe_prime(dh_prime: &[u8; 256], entropy: &mut dyn Entropy) -> Result<(), ServerDhError> {
    if dh_prime[255] % 2 == 0 {
        return Err(ServerDhError::UnsafeDhPrime);
    }
    if !is_probable_prime(dh_prime, entropy)? {
        return Err(ServerDhError::UnsafeDhPrime);
    }
    let mut half = *dh_prime;
    subtract(&mut half, &{
        let mut one = [0u8; 256];
        one[255] = 1;
        one
    });
    shift_right_one(&mut half);
    let result = is_probable_prime(&half, entropy);
    half.zeroize();
    if !result? {
        return Err(ServerDhError::UnsafeDhPrime);
    }
    Ok(())
}

fn shift_right_one(value: &mut [u8; 256]) {
    let mut carry = 0u8;
    for byte in value.iter_mut() {
        let next_carry = *byte & 1;
        *byte = (*byte >> 1) | (carry << 7);
        carry = next_carry;
    }
}

/// Miller-Rabin for one odd 256-byte candidate: trial division by
/// small primes first, then [`MILLER_RABIN_ROUNDS`] independent
/// bases uniform in `[2, n - 2]`, rejection-sampled from the
/// external entropy after the candidate arrived. Bases are never
/// deterministic, input-derived, or reused across numbers. The
/// modular exponentiation is the shared constant-time ladder
/// [`pow_mod_be`]; squarings use the same library Montgomery
/// multiplication the ladder is built on.
fn is_probable_prime(n: &[u8; 256], entropy: &mut dyn Entropy) -> Result<bool, ServerDhError> {
    if has_small_factor(n) {
        return Ok(false);
    }
    let mut n_minus_one = *n;
    subtract(&mut n_minus_one, &{
        let mut one = [0u8; 256];
        one[255] = 1;
        one
    });
    // n - 1 = d * 2^s with d odd.
    let mut s = 0usize;
    let mut d = n_minus_one;
    while d[255] % 2 == 0 {
        shift_right_one(&mut d);
        s += 1;
    }
    let square_params = if s > 1 { Some(monty_params(n)?) } else { None };
    let mut prime = true;
    for _ in 0..MILLER_RABIN_ROUNDS {
        let mut base = [0u8; 256];
        if let Err(error) = draw_base(n, entropy, &mut base) {
            base.zeroize();
            d.zeroize();
            n_minus_one.zeroize();
            return Err(error);
        }
        let mut x = [0u8; 256];
        let pow_result = pow_mod_be(&base, &d, n, &mut x);
        base.zeroize();
        if pow_result.is_err() {
            x.zeroize();
            d.zeroize();
            n_minus_one.zeroize();
            return Err(ServerDhError::UnsafeDhPrime);
        }
        let mut passes = is_one(&x) || x == n_minus_one;
        let mut squarings = 1;
        while !passes && squarings < s {
            match square_mod(&x, n, square_params.as_ref()) {
                Ok(squared) => {
                    x.zeroize();
                    x = squared;
                }
                Err(error) => {
                    x.zeroize();
                    d.zeroize();
                    n_minus_one.zeroize();
                    return Err(error);
                }
            }
            if x == n_minus_one {
                passes = true;
            } else if is_one(&x) {
                break;
            }
            squarings += 1;
        }
        x.zeroize();
        if !passes {
            prime = false;
            break;
        }
    }
    // Montgomery params hold only the public modulus; dropping
    // them needs no wipe.
    drop(square_params);
    d.zeroize();
    n_minus_one.zeroize();
    Ok(prime)
}

fn has_small_factor(n: &[u8; 256]) -> bool {
    SMALL_PRIMES.iter().any(|prime| mod_small(n, *prime) == 0)
}

fn is_one(value: &[u8; 256]) -> bool {
    value[..255].iter().all(|byte| *byte == 0) && value[255] == 1
}

/// Draw one base uniform in `[2, n - 2]` by rejection sampling
/// 256-byte candidates; rejected candidates are wiped.
fn draw_base(
    n: &[u8; 256],
    entropy: &mut dyn Entropy,
    out: &mut [u8; 256],
) -> Result<(), ServerDhError> {
    let mut high = *n;
    subtract(&mut high, &{
        let mut two = [0u8; 256];
        two[255] = 2;
        two
    });
    for _ in 0..MAX_BASE_DRAWS {
        out.zeroize();
        entropy.try_fill(out).map_err(|_| ServerDhError::Entropy)?;
        let mut low = [0u8; 256];
        low[255] = 2;
        if *out >= low && *out <= high {
            high.zeroize();
            return Ok(());
        }
    }
    out.zeroize();
    high.zeroize();
    Err(ServerDhError::Entropy)
}

type MontyParams = crypto_bigint::modular::BoxedMontyParams;

fn monty_params(n: &[u8; 256]) -> Result<MontyParams, ServerDhError> {
    use crypto_bigint::{BoxedUint, Odd};

    let modulus = BoxedUint::from_be_slice(n, 2048).map_err(|_| ServerDhError::UnsafeDhPrime)?;
    let modulus = Odd::new(modulus)
        .into_option()
        .ok_or(ServerDhError::UnsafeDhPrime)?;
    Ok(MontyParams::new(modulus))
}

/// One Montgomery squaring modulo `n`, intermediates wiped.
fn square_mod(
    x: &[u8; 256],
    n: &[u8; 256],
    params: Option<&MontyParams>,
) -> Result<[u8; 256], ServerDhError> {
    use crypto_bigint::BoxedUint;
    use crypto_bigint::modular::BoxedMontyForm;

    let owned_params;
    let params = if let Some(params) = params {
        params
    } else {
        owned_params = monty_params(n)?;
        &owned_params
    };
    let value = BoxedUint::from_be_slice(x, 2048).map_err(|_| ServerDhError::UnsafeDhPrime)?;
    let mut form = BoxedMontyForm::new(value, params);
    let squared = form.square();
    form.zeroize();
    let mut result = squared.retrieve();
    let mut encoded = result.to_be_bytes();
    result.zeroize();
    if encoded.len() != 256 {
        encoded.zeroize();
        return Err(ServerDhError::UnsafeDhPrime);
    }
    let mut out = [0u8; 256];
    out.copy_from_slice(&encoded);
    encoded.zeroize();
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::EntropyError;
    use crate::encryption::ige_encrypt;

    fn unhex(text: &str) -> Vec<u8> {
        (0..text.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&text[i..i + 2], 16).unwrap_or(0))
            .collect()
    }

    // Current dh_prime published in the official security
    // guidelines (read 2026-12-30): a safe 2048-bit prime with
    // p mod 3 = 2, p mod 7 = 6, p mod 8 = 3, p mod 5 = 3,
    // p mod 24 = 11, so g = 3, 4, 7 pass and g = 2, 5, 6 fail.
    const DH_PRIME_HEX: &str = concat!(
        "c71caeb9c6b1c9048e6c522f70f13f73980d40238e3e21c14934d037563d930f",
        "48198a0aa7c14058229493d22530f4dbfa336f6e0ac925139543aed44cce7c3720",
        "fd51f69458705ac68cd4fe6b6b13abdc9746512969328454f18faf8c595f642477",
        "fe96bb2a941d5bcd1d4ac8cc49880708fa9b378e3c4f3a9060bee67cf9a4a4a695",
        "811051907e162753b56b0f6b410dba74d8a84b2a14b3144e0ef1284754fd17ed95",
        "0d5965b4b9dd46582db1178d169c6bc465b0d6ff9ca3928fef5b9ae4e418fc15e8",
        "3ebea0f87fa9ff5eed70050ded2849f47bf959d956850ce929851f0d8115f635b1",
        "05ee2e4e15d04b2454bf6f4fadf034b10403119cd8e3b92fcc5b"
    );

    fn dh_prime() -> [u8; 256] {
        unhex(DH_PRIME_HEX).try_into().unwrap_or([0; 256])
    }

    const NONCE: [u8; 16] = [0x11; 16];
    const SERVER_NONCE: [u8; 16] = [0x22; 16];
    const NEW_NONCE: [u8; 32] = [0x33; 32];

    struct TestEntropy {
        state: u64,
        draws: usize,
        fail_on_draw: Option<usize>,
        recorded: Vec<u8>,
    }

    impl TestEntropy {
        fn new(seed: u64) -> Self {
            Self {
                state: seed | 1,
                draws: 0,
                fail_on_draw: None,
                recorded: Vec::new(),
            }
        }
    }

    impl Entropy for TestEntropy {
        fn try_fill(&mut self, buf: &mut [u8]) -> Result<(), EntropyError> {
            self.draws += 1;
            if self.fail_on_draw == Some(self.draws) {
                return Err(EntropyError);
            }
            for byte in buf.iter_mut() {
                // xorshift64, deterministic test entropy only.
                self.state ^= self.state << 13;
                self.state ^= self.state >> 7;
                self.state ^= self.state << 17;
                *byte = u8::try_from((self.state >> 32) & 0xff).unwrap_or(0);
            }
            self.recorded.extend_from_slice(buf);
            Ok(())
        }
    }

    fn write_tl_bytes(out: &mut Vec<u8>, payload: &[u8]) {
        if payload.len() < 254 {
            out.push(u8::try_from(payload.len()).unwrap_or(0));
            out.extend_from_slice(payload);
            while out.len() % 4 != 0 {
                out.push(0);
            }
        } else {
            out.push(254);
            let len = payload.len();
            out.push(u8::try_from(len & 0xff).unwrap_or(0));
            out.push(u8::try_from((len >> 8) & 0xff).unwrap_or(0));
            out.push(u8::try_from((len >> 16) & 0xff).unwrap_or(0));
            out.extend_from_slice(payload);
            while out.len() % 4 != 0 {
                out.push(0);
            }
        }
    }

    fn build_answer(
        nonce: &[u8; 16],
        server_nonce: &[u8; 16],
        g: i32,
        prime: &[u8],
        g_a: &[u8],
        server_time: i32,
    ) -> Vec<u8> {
        let mut answer = Vec::new();
        answer.extend_from_slice(&SERVER_DH_INNER_DATA.to_le_bytes());
        answer.extend_from_slice(nonce);
        answer.extend_from_slice(server_nonce);
        answer.extend_from_slice(&g.to_le_bytes());
        write_tl_bytes(&mut answer, prime);
        write_tl_bytes(&mut answer, g_a);
        answer.extend_from_slice(&server_time.to_le_bytes());
        answer
    }

    fn build_frame(plaintext: &[u8], nonce: &[u8; 16], server_nonce: &[u8; 16]) -> Vec<u8> {
        let (key, iv) = derive_tmp_key_iv(&NEW_NONCE, server_nonce);
        let mut encrypted = plaintext.to_vec();
        ige_encrypt(&key, &iv, &mut encrypted);
        let mut body = Vec::new();
        body.extend_from_slice(&SERVER_DH_PARAMS_OK.to_le_bytes());
        body.extend_from_slice(nonce);
        body.extend_from_slice(server_nonce);
        write_tl_bytes(&mut body, &encrypted);
        let mut frame = Vec::new();
        frame.extend_from_slice(&0i64.to_le_bytes());
        frame.extend_from_slice(&0x6a46_7061_0004_f481i64.to_le_bytes());
        frame.extend_from_slice(&i32::try_from(body.len()).unwrap_or(0).to_le_bytes());
        frame.extend_from_slice(&body);
        frame
    }

    fn frame_for_answer(answer: &[u8], padding: usize) -> Vec<u8> {
        let mut plaintext = Vec::new();
        plaintext.extend_from_slice(&Sha1::digest(answer));
        plaintext.extend_from_slice(answer);
        plaintext.extend_from_slice(&vec![0xa5; padding]);
        build_frame(&plaintext, &NONCE, &SERVER_NONCE)
    }

    fn valid_answer(g: i32) -> Vec<u8> {
        build_answer(
            &NONCE,
            &SERVER_NONCE,
            g,
            &dh_prime(),
            &[0x5a; 256],
            1_700_000_000,
        )
    }

    fn valid_frame(g: i32) -> Vec<u8> {
        // Answer is 564 bytes; 20 + 564 + 8 padding = 592.
        frame_for_answer(&valid_answer(g), 8)
    }

    fn parse(
        frame: &mut [u8],
        entropy: &mut dyn Entropy,
        cache: &mut DhPrimeCache,
    ) -> Result<ServerDhInner, ServerDhError> {
        parse_server_dh_params_ok(frame, &NONCE, &SERVER_NONCE, &NEW_NONCE, entropy, cache)
    }

    #[test]
    fn valid_answer_verifies_and_frame_is_wiped() {
        let mut frame = valid_frame(3);
        let mut entropy = TestEntropy::new(0x1234_5678);
        let mut cache = DhPrimeCache::new();
        let inner = parse(&mut frame, &mut entropy, &mut cache);
        assert_eq!(inner.as_ref().map(|value| value.g), Ok(3));
        assert_eq!(inner.as_ref().map(|value| value.dh_prime), Ok(dh_prime()));
        assert_eq!(inner.map(|value| value.server_time), Ok(1_700_000_000));
        assert!(frame.iter().all(|byte| *byte == 0), "frame must be wiped");
        assert_eq!(cache.len(), 1);
        // 64 bases for dh_prime and 64 for its half, plus rejects.
        assert!(
            entropy.draws >= 2 * MILLER_RABIN_ROUNDS,
            "draws {} below 128 bases",
            entropy.draws
        );
    }

    #[test]
    fn official_sample_server_dh_params_ok() {
        // Official samples-auth_key example, step 6 (read
        // 2026-12-30): published frame, nonces, tmp key/IV, and
        // inner values, verified end to end including Miller-Rabin.
        let nonce: [u8; 16] = unhex("51A1143FC7A3666BE4BE54D6890A02DC")
            .try_into()
            .unwrap_or([0; 16]);
        let server_nonce: [u8; 16] = unhex("63248F6748214EAB8A2F4CC876E11974")
            .try_into()
            .unwrap_or([0; 16]);
        let new_nonce: [u8; 32] = unhex(concat!(
            "BF8CB5BD9C5B4FE7CF24D64D281F8931",
            "1576D53C0DA65A83267E57315414C9A6"
        ))
        .try_into()
        .unwrap_or([0; 32]);
        let (key, iv) = derive_tmp_key_iv(&new_nonce, &server_nonce);
        assert_eq!(
            key.to_vec(),
            unhex("16F548177058E8D39C41CBAD4D419446BEB12EB9B8F5AD28EA824B8015F17D81")
        );
        assert_eq!(
            iv.to_vec(),
            unhex("C4D14166C1378E35C698460047DBB6075441BE9984611C28837357EBBF8CB5BD")
        );
        let mut frame = unhex(concat!(
            "0000000000000000",
            "01C863F46170466A",
            "78020000",
            "5C07E8D0",
            "51A1143FC7A3666BE4BE54D6890A02DC",
            "63248F6748214EAB8A2F4CC876E11974",
            "FE500200"
        ));
        frame.extend_from_slice(&unhex(concat!(
            "C334D313064174F443CE90E13C835FAEA6AE9677089A0781CC8C17ADC8FF5B50",
            "72934C1DFB1F2B9222197DE806186E6612E0CFA2593809B4B91B49F006FFBBD9",
            "EAAADE1EEDCA046F500A77BB538E3C2F02A4A6814DF0BC77993E493B7F2C9834",
            "4F674455A90A541070740F4B811FFF4B80B161737E0E867FF20D03BE6B52BA66",
            "F7319D03B621732E1C880202EAF61DF31DE831E7AC97B0FFDBFFFFA7019D3995",
            "53F37B645913238443F4C560A59A5BA6AA6BFAEB159FD2291FCDA49A23E80091",
            "96B8062DD424F45D3B43538C68B2C070A845C260052DD3C266659FA6C0C6A8FF",
            "36FBFF8DAB36E06BEB5E18AFE38027FDA45E65884A503402840E21C1869101F4",
            "C613E9EDA61C2EB0AA987046F8069C2C002EE48A95844DD62E0E4B612257391B",
            "014D3B043D7C193F936352F9D799CC4017CA544896BB09B3B5B8B70C2C5E4829",
            "5A82CF13BCF5FB0BA52991EC5C25188AB783CBCED3573BABB255E82741EAF494",
            "1609AEFF960A4F2B41F92E78595141EBC73677E09104B8690D3E3C30FCA78BB0",
            "F97B4336E925BCB0C85A805458EE7B8DAD7599388C338394FB317C0C6BD5EC2C",
            "D564177EC059E9705EFAF2048ED0B014EA89C60EE48CC547FE51CE4D0F13DEA2",
            "ABEA9F2425B3FA2987D960EDEF619B67921B2E92219C81F709C2924414932257",
            "D5F3EEB12D0AAF2B29511988DACC966792D7E26F04EF5F78CC18F8A9C620668F",
            "D76A668AC6E6D43474BFB5CFC927C15B5D1FD531F50B7EDFFCD50F6F04A08845",
            "66CC858D05A2B846D69A8799D36022112ACCCA567D6B5EFE799AC93DE439A7D1",
            "6CE61C16B02F89AD9ACBD045111BC5F1"
        )));
        let mut entropy = TestEntropy::new(0x5555);
        let mut cache = DhPrimeCache::new();
        let inner = parse_server_dh_params_ok(
            &mut frame,
            &nonce,
            &server_nonce,
            &new_nonce,
            &mut entropy,
            &mut cache,
        );
        assert_eq!(inner.as_ref().map(|value| value.g), Ok(3));
        assert_eq!(inner.as_ref().map(|value| value.dh_prime), Ok(dh_prime()));
        assert_eq!(
            inner.as_ref().map(|value| value.g_a.to_vec()),
            Ok(unhex(concat!(
                "8539DB1E497692EE8BD112463F5F26699039792151BE8B575AA56D8914EDBAA2",
                "42C2A8096FFAB06211B36291FC4994CB0FDFD37389DF8886F2C6B634C0D01B1C",
                "8EBD3E9BE1F49B4A8BD33C3952EF1CEC5E9425CD9C2136CA482A521F9ACC86BE",
                "A7D8E224F3D6D78A7F734961EED863EA52EC399C58AE94B733E4CB0AFC728926",
                "FB2F457D4AB89576D8067489E323DF8702DEC6EFA2EAF1D85548748D2DFA6292",
                "5920563076F143D8AE852BCAE61553371BEDA580FEBD952AC7C7C1AFBB3F1593",
                "4CE815716C6C362F9382BE91DC6F964E97C1A308D63FC1E4DFB2B8395A3E7B9A9",
                "96C2DD3086488EB281301BEEC1ECEDD00296D76AC7EF7B786EA82F0FA7896DB"
            )))
        );
        assert_eq!(inner.map(|value| value.server_time), Ok(1_783_001_185));
        assert!(frame.iter().all(|byte| *byte == 0));
    }

    #[test]
    fn cache_hit_skips_miller_rabin_but_not_other_checks() {
        let mut cache = DhPrimeCache::new();
        cache.insert(3, dh_prime());
        // Entropy that always fails: a hit must not draw at all.
        let mut entropy = TestEntropy::new(7);
        entropy.fail_on_draw = Some(1);
        let mut frame = valid_frame(3);
        assert!(parse(&mut frame, &mut entropy, &mut cache).is_ok());
        assert_eq!(entropy.draws, 0);
        // Same prime under a different g is a different key: full
        // verification runs and the failing entropy is named.
        let mut frame = valid_frame(4);
        assert_eq!(
            parse(&mut frame, &mut entropy, &mut cache).err(),
            Some(ServerDhError::Entropy)
        );
        assert_eq!(cache.len(), 1, "failed result must not enter cache");
        // A hit does not skip the g_a bounds.
        let answer = build_answer(&NONCE, &SERVER_NONCE, 3, &dh_prime(), &[0xff; 256], 1);
        let mut frame = frame_for_answer(&answer, 8);
        assert_eq!(
            parse(&mut frame, &mut entropy, &mut cache).err(),
            Some(ServerDhError::GaOutOfRange)
        );
    }

    #[test]
    fn cache_holds_at_most_four_complete_results() {
        let mut cache = DhPrimeCache::new();
        for g in 2..=7u8 {
            let mut prime = [0u8; 256];
            prime[0] = 0x80;
            prime[255] = g;
            cache.insert(g, prime);
        }
        assert_eq!(cache.len(), MAX_DH_PRIME_CACHE_ENTRIES);
        assert!(!cache.contains(2, &{
            let mut prime = [0u8; 256];
            prime[0] = 0x80;
            prime[255] = 2;
            prime
        }));
    }

    #[test]
    fn g_conditions_for_every_value() {
        let prime = dh_prime();
        // Published prime residues: 3, 4, 7 pass; 2, 5, 6 fail.
        let expected = [false, true, true, false, false, true];
        for (index, g) in (2..=7u8).enumerate() {
            assert_eq!(g_condition_ok(g, &prime), expected[index], "g {g}");
        }
        assert!(!g_condition_ok(1, &prime));
        assert!(!g_condition_ok(8, &prime));
        // Each condition both ways on synthetic residues: a value
        // carried in the last byte has that residue modulo small m.
        let with_residue = |value: u8| {
            let mut bytes = [0u8; 256];
            bytes[255] = value;
            bytes
        };
        assert!(g_condition_ok(2, &with_residue(7)));
        assert!(!g_condition_ok(2, &with_residue(14)));
        assert!(g_condition_ok(3, &with_residue(2)));
        assert!(!g_condition_ok(3, &with_residue(1)));
        assert!(g_condition_ok(4, &with_residue(0)));
        assert!(g_condition_ok(5, &with_residue(4)));
        assert!(!g_condition_ok(5, &with_residue(3)));
        assert!(g_condition_ok(6, &with_residue(19)));
        assert!(g_condition_ok(6, &with_residue(23)));
        assert!(!g_condition_ok(6, &with_residue(11)));
        assert!(g_condition_ok(7, &with_residue(5)));
        assert!(!g_condition_ok(7, &with_residue(2)));
        // Integration: condition failure and out-of-range g are
        // rejected before any entropy is drawn.
        let mut cache = DhPrimeCache::new();
        for g in [2, 5, 6, 1, 8, -3] {
            let mut entropy = TestEntropy::new(9);
            let mut frame = valid_frame(g);
            assert_eq!(
                parse(&mut frame, &mut entropy, &mut cache).err(),
                Some(ServerDhError::InvalidG),
                "g {g}"
            );
            assert_eq!(entropy.draws, 0);
            assert!(frame.iter().all(|byte| *byte == 0));
        }
        assert!(cache.is_empty());
    }

    #[test]
    fn unsafe_or_short_prime_rejected() {
        let mut cache = DhPrimeCache::new();
        // Short prime: 255 bytes.
        let answer = build_answer(&NONCE, &SERVER_NONCE, 3, &dh_prime()[1..], &[0x5a; 256], 1);
        let mut entropy = TestEntropy::new(3);
        let mut frame = frame_for_answer(&answer, 8);
        assert_eq!(
            parse(&mut frame, &mut entropy, &mut cache).err(),
            Some(ServerDhError::UnsafeDhPrime)
        );
        // Even prime.
        let mut even = dh_prime();
        even[255] = 0x5a;
        let answer = build_answer(&NONCE, &SERVER_NONCE, 3, &even, &[0x5a; 256], 1);
        let mut frame = frame_for_answer(&answer, 8);
        assert_eq!(
            parse(&mut frame, &mut entropy, &mut cache).err(),
            Some(ServerDhError::UnsafeDhPrime)
        );
        assert_eq!(entropy.draws, 0);
        // Divisible by 3: trial division rejects before entropy.
        let mut divisible = dh_prime();
        divisible[255] -= 2;
        let answer = build_answer(&NONCE, &SERVER_NONCE, 3, &divisible, &[0x5a; 256], 1);
        let mut frame = frame_for_answer(&answer, 8);
        assert_eq!(
            parse(&mut frame, &mut entropy, &mut cache).err(),
            Some(ServerDhError::UnsafeDhPrime)
        );
        assert_eq!(entropy.draws, 0);
        assert!(cache.is_empty());
    }

    #[test]
    fn composite_without_small_factor_fails_miller_rabin() {
        // dh_prime - 12 keeps g = 3 valid and has no prime factor
        // below 100, so only Miller-Rabin can reject it.
        let mut composite = dh_prime();
        composite[255] -= 12;
        let answer = build_answer(&NONCE, &SERVER_NONCE, 3, &composite, &[0x5a; 256], 1);
        let mut frame = frame_for_answer(&answer, 8);
        let mut entropy = TestEntropy::new(0xabcd);
        let mut cache = DhPrimeCache::new();
        assert_eq!(
            parse(&mut frame, &mut entropy, &mut cache).err(),
            Some(ServerDhError::UnsafeDhPrime)
        );
        assert!(entropy.draws >= 1);
        assert!(cache.is_empty());
    }

    #[test]
    fn sha1_and_nonce_failures() {
        let mut cache = DhPrimeCache::new();
        let mut entropy = TestEntropy::new(5);
        // Corrupt SHA1 prefix.
        let answer = valid_answer(3);
        let mut plaintext = Vec::new();
        let mut digest = Sha1::digest(&answer);
        digest[0] ^= 1;
        plaintext.extend_from_slice(&digest);
        plaintext.extend_from_slice(&answer);
        plaintext.extend_from_slice(&[0xa5; 8]);
        let mut frame = build_frame(&plaintext, &NONCE, &SERVER_NONCE);
        assert_eq!(
            parse(&mut frame, &mut entropy, &mut cache).err(),
            Some(ServerDhError::Sha1Mismatch)
        );
        assert!(frame.iter().all(|byte| *byte == 0));
        // Excess padding: hash covers the 556-byte answer, then
        // 16 padding bytes inside a 592-byte plaintext; no padding
        // length in 0..=15 matches.
        let mut ga_bytes = [0x5a; 249];
        ga_bytes[0] = 0x5a;
        let short_answer = build_answer(&NONCE, &SERVER_NONCE, 3, &dh_prime(), &ga_bytes, 1);
        let mut frame = frame_for_answer(&short_answer, 16);
        assert_eq!(
            parse(&mut frame, &mut entropy, &mut cache).err(),
            Some(ServerDhError::Sha1Mismatch)
        );
        // Outer nonce mismatch.
        let mut frame = valid_frame(3);
        frame[24] ^= 1;
        assert_eq!(
            parse(&mut frame, &mut entropy, &mut cache).err(),
            Some(ServerDhError::NonceMismatch)
        );
        // Inner nonce mismatch under a valid SHA1.
        let answer = build_answer(&[0x99; 16], &SERVER_NONCE, 3, &dh_prime(), &[0x5a; 256], 1);
        let mut frame = frame_for_answer(&answer, 8);
        assert_eq!(
            parse(&mut frame, &mut entropy, &mut cache).err(),
            Some(ServerDhError::NonceMismatch)
        );
        assert_eq!(entropy.draws, 0);
        assert!(cache.is_empty());
    }

    #[test]
    fn encrypted_answer_size_limits() {
        let mut cache = DhPrimeCache::new();
        let mut entropy = TestEntropy::new(11);
        // 576 bytes passes the size gate: SHA1 verifies over a
        // truncated answer, then inner parsing rejects it.
        let truncated = &valid_answer(3)[..552];
        let mut frame = frame_for_answer(truncated, 4);
        assert_eq!(
            parse(&mut frame, &mut entropy, &mut cache).err(),
            Some(ServerDhError::InvalidInnerData)
        );
        // Above the cap: 608 encrypted bytes, rejected before
        // decryption.
        let mut frame = build_frame(&[0u8; 608], &NONCE, &SERVER_NONCE);
        assert_eq!(
            parse(&mut frame, &mut entropy, &mut cache).err(),
            Some(ServerDhError::InvalidFrame)
        );
        assert!(frame.iter().all(|byte| *byte == 0));
        // Not a multiple of 16.
        let mut frame = build_frame(&[0u8; 580], &NONCE, &SERVER_NONCE);
        assert_eq!(
            parse(&mut frame, &mut entropy, &mut cache).err(),
            Some(ServerDhError::InvalidFrame)
        );
        assert_eq!(entropy.draws, 0);
    }

    #[test]
    fn ga_strong_boundaries() {
        let prime = dh_prime();
        let mut low = [0u8; 256];
        low[7] = 1; // 2^1984
        assert!(in_strong_bounds(&low, &prime));
        let mut below_low = low;
        subtract(&mut below_low, &{
            let mut one = [0u8; 256];
            one[255] = 1;
            one
        });
        assert!(!in_strong_bounds(&below_low, &prime));
        let mut upper = prime;
        subtract(&mut upper, &low);
        assert!(in_strong_bounds(&upper, &prime));
        let mut above_upper = upper;
        above_upper[255] += 1;
        assert!(!in_strong_bounds(&above_upper, &prime));
        let mut one = [0u8; 256];
        one[255] = 1;
        assert!(!in_strong_bounds(&one, &prime));
        let mut prime_minus_one = prime;
        subtract(&mut prime_minus_one, &one);
        assert!(!in_strong_bounds(&prime_minus_one, &prime));
        // Integration at the exact lower boundary through a cache
        // hit: g_a = 2^1984 as 249 shortest-form bytes.
        let mut cache = DhPrimeCache::new();
        cache.insert(3, prime);
        let mut entropy = TestEntropy::new(13);
        let mut ga_bytes = [0u8; 249];
        ga_bytes[0] = 1;
        let answer = build_answer(&NONCE, &SERVER_NONCE, 3, &prime, &ga_bytes, 1);
        // Answer 556 bytes; 20 + 556 + 0 padding = 576, the
        // lower size limit exactly.
        let mut frame = frame_for_answer(&answer, 0);
        let inner = parse(&mut frame, &mut entropy, &mut cache);
        assert_eq!(inner.map(|value| value.g_a), Ok(low));
        // g_a = dh_prime - 1 is rejected before Miller-Rabin.
        let answer = build_answer(&NONCE, &SERVER_NONCE, 3, &prime, &prime_minus_one, 1);
        let mut frame = frame_for_answer(&answer, 8);
        assert_eq!(
            parse(&mut frame, &mut entropy, &mut cache).err(),
            Some(ServerDhError::GaOutOfRange)
        );
        assert_eq!(entropy.draws, 0);
    }

    #[test]
    fn bases_come_from_entropy_not_from_input() {
        let prime = dh_prime();
        let mut first = TestEntropy::new(0x1111);
        let mut second = TestEntropy::new(0x2222);
        let mut base_a = [0u8; 256];
        let mut base_b = [0u8; 256];
        assert!(draw_base(&prime, &mut first, &mut base_a).is_ok());
        assert!(draw_base(&prime, &mut second, &mut base_b).is_ok());
        assert_ne!(
            base_a, base_b,
            "same input, different entropy, different base"
        );
        assert_ne!(&base_a, &prime);
        // Bases stay inside [2, n - 2].
        let mut low = [0u8; 256];
        low[255] = 2;
        assert!(base_a >= low && base_b >= low);
        // Entropy failure mid-verification is named, never a
        // partial acceptance, and nothing is cached.
        let mut entropy = TestEntropy::new(0x3333);
        entropy.fail_on_draw = Some(10);
        let mut cache = DhPrimeCache::new();
        let mut frame = valid_frame(3);
        assert_eq!(
            parse(&mut frame, &mut entropy, &mut cache).err(),
            Some(ServerDhError::Entropy)
        );
        assert!(cache.is_empty());
        assert!(frame.iter().all(|byte| *byte == 0));
    }

    #[test]
    fn debug_never_prints_prime_or_ga() {
        let inner = ServerDhInner {
            g: 3,
            dh_prime: dh_prime(),
            g_a: [0x5a; 256],
            server_time: 1,
        };
        let text = format!("{inner:?}");
        assert!(text.contains("dh_prime_len: 256"));
        assert!(!text.contains("c7"));
        let cache = DhPrimeCache::new();
        assert_eq!(format!("{cache:?}"), "DhPrimeCache { entries: 0 }");
    }

    /// Measurement proving the cache need (task 019): full
    /// verification against a cache hit on the published prime.
    /// Run with `cargo test --release -- --ignored --nocapture`.
    #[test]
    #[ignore = "timing measurement, run manually in release"]
    fn measure_full_verification_vs_cache() {
        use std::time::Instant;

        let mut cache = DhPrimeCache::new();
        let mut entropy = TestEntropy::new(0x4444);
        let mut frame = valid_frame(3);
        let start = Instant::now();
        assert!(parse(&mut frame, &mut entropy, &mut cache).is_ok());
        let full = start.elapsed();
        let mut frame = valid_frame(3);
        let start = Instant::now();
        assert!(parse(&mut frame, &mut entropy, &mut cache).is_ok());
        let cached = start.elapsed();
        println!("full verification: {full:?}; cache hit: {cached:?}");
    }
}
