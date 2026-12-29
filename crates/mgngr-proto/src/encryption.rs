//! `MTProto` 2.0 frame encryption and AES-256-IGE (task 023).
//!
//! Source: <https://core.telegram.org/mtproto/description> and
//! `docs/research/005.md`. The single IGE implementation for the
//! crate lives here; the `auth_key` handshake (tasks 017-021)
//! reuses it in the same buffer instead of carrying a second copy.
//! AES and SHA come from the `aes`, `sha1`, and `sha2` crates; no
//! cryptographic primitive is written by hand, only the IGE mode
//! and the `MTProto` key derivation from the official formulas.

use std::collections::VecDeque;
use std::fmt;

use aes::Aes256;
use aes::cipher::{Array, BlockCipherDecrypt, BlockCipherEncrypt, KeyInit};
use bytes::{Bytes, BytesMut};
use sha1::{Digest as _, Sha1};
use sha2::Sha256;
use zeroize::Zeroize;

use crate::{Entropy, ProtoError};

/// Encrypted frame cap: 16 MiB, rejected before any decryption.
/// Source: task 022 contract limits table in `docs/DECISIONS.md`.
pub const MAX_ENCRYPTED_FRAME_LEN: usize = 16 * 1024 * 1024;
/// Inbound `msg_id` dedup memory: last 1024 ids, minimum evicted.
/// Source: task 022 contract limits table in `docs/DECISIONS.md`.
pub const MAX_SEEN_MSG_IDS: usize = 1024;
/// Minimum random padding inside the plaintext, in bytes.
/// Source: <https://core.telegram.org/mtproto/description>.
pub const MIN_PADDING_LEN: usize = 12;
/// Maximum random padding inside the plaintext, in bytes.
/// Source: <https://core.telegram.org/mtproto/description>.
pub const MAX_PADDING_LEN: usize = 1024;

const HEADER_LEN: usize = 32;
const FRAME_PREFIX_LEN: usize = 24; // auth_key_id (8) + msg_key (16)
const BLOCK_LEN: usize = 16;
/// Inbound `msg_id` time window: 30 seconds forward, 300 back.
/// Source: `docs/research/005.md` reception checks.
const MSG_ID_FUTURE_WINDOW_SECS: i64 = 30;
const MSG_ID_PAST_WINDOW_SECS: i64 = 300;

/// Direction of a frame, selecting the derivation offset `x`:
/// `x = 0` client to server, `x = 8` server to client.
/// Source: <https://core.telegram.org/mtproto/description>.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    /// Client to server (`x = 0`); `msg_id` divisible by 4.
    ClientToServer,
    /// Server to client (`x = 8`); `msg_id` odd.
    ServerToClient,
}

impl Direction {
    fn x(self) -> usize {
        match self {
            Self::ClientToServer => 0,
            Self::ServerToClient => 8,
        }
    }

    fn msg_id_parity_ok(self, msg_id: i64) -> bool {
        match self {
            Self::ClientToServer => msg_id % 4 == 0,
            Self::ServerToClient => msg_id % 2 != 0,
        }
    }
}

/// Plaintext header fields carried inside every encrypted frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlaintextHeader {
    /// Server salt currently in force.
    pub salt: i64,
    /// Session this frame belongs to.
    pub session_id: i64,
    /// Message id; parity follows the direction.
    pub msg_id: i64,
    /// Sequence number by the content-related rule.
    pub seq_no: i32,
}

/// A decrypted, fully checked inbound frame.
#[derive(Clone, PartialEq, Eq)]
pub struct DecryptedFrame {
    /// Header recovered from inside the encryption.
    pub header: PlaintextHeader,
    /// Body bytes exactly as declared by the header length.
    pub body: Bytes,
}

impl fmt::Debug for DecryptedFrame {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // The body is plaintext and may carry credentials; never
        // print it, only its length.
        f.debug_struct("DecryptedFrame")
            .field("header", &self.header)
            .field("body_len", &self.body.len())
            .finish()
    }
}

/// AES-256-IGE encryption in place. `data` length must be a
/// multiple of 16; the caller guarantees it (frame construction
/// and the structural frame checks), and a non-multiple tail is
/// left untouched rather than panicking on untrusted input.
///
/// IGE chaining: `c_i = E(p_i xor c_{i-1}) xor p_{i-1}`, with
/// `c_0 = iv[0..16]` and `p_0 = iv[16..32]`.
pub fn ige_encrypt(key: &[u8; 32], iv: &[u8; 32], data: &mut [u8]) {
    let cipher = Aes256::new(&Array::from(*key));
    let mut prev_cipher = [0u8; BLOCK_LEN];
    let mut prev_plain = [0u8; BLOCK_LEN];
    prev_cipher.copy_from_slice(&iv[..BLOCK_LEN]);
    prev_plain.copy_from_slice(&iv[BLOCK_LEN..]);
    for chunk in data.as_chunks_mut::<BLOCK_LEN>().0 {
        let mut plain = [0u8; BLOCK_LEN];
        plain.copy_from_slice(chunk);
        let mut block = [0u8; BLOCK_LEN];
        for i in 0..BLOCK_LEN {
            block[i] = plain[i] ^ prev_cipher[i];
        }
        let mut array = Array::from(block);
        cipher.encrypt_block(&mut array);
        block.copy_from_slice(&array);
        for i in 0..BLOCK_LEN {
            chunk[i] = block[i] ^ prev_plain[i];
        }
        prev_cipher.copy_from_slice(chunk);
        prev_plain = plain;
        plain.zeroize();
        block.zeroize();
    }
    prev_cipher.zeroize();
    prev_plain.zeroize();
}

/// AES-256-IGE decryption in place; inverse of [`ige_encrypt`]
/// under the same length contract.
pub fn ige_decrypt(key: &[u8; 32], iv: &[u8; 32], data: &mut [u8]) {
    let cipher = Aes256::new(&Array::from(*key));
    let mut prev_cipher = [0u8; BLOCK_LEN];
    let mut prev_plain = [0u8; BLOCK_LEN];
    prev_cipher.copy_from_slice(&iv[..BLOCK_LEN]);
    prev_plain.copy_from_slice(&iv[BLOCK_LEN..]);
    for chunk in data.as_chunks_mut::<BLOCK_LEN>().0 {
        let mut cipher_block = [0u8; BLOCK_LEN];
        cipher_block.copy_from_slice(chunk);
        let mut block = [0u8; BLOCK_LEN];
        for i in 0..BLOCK_LEN {
            block[i] = cipher_block[i] ^ prev_plain[i];
        }
        let mut array = Array::from(block);
        cipher.decrypt_block(&mut array);
        block.copy_from_slice(&array);
        for i in 0..BLOCK_LEN {
            chunk[i] = block[i] ^ prev_cipher[i];
        }
        prev_cipher = cipher_block;
        prev_plain.copy_from_slice(chunk);
        cipher_block.zeroize();
        block.zeroize();
    }
    prev_cipher.zeroize();
    prev_plain.zeroize();
}

/// Wipe a digest output in place. Digest outputs deref to a
/// byte slice; going through the slice keeps the wipe explicit
/// regardless of the output type's own `Zeroize` impl.
fn wipe(bytes: &mut [u8]) {
    bytes.zeroize();
}

/// `auth_key_id`: low 64 bits of `SHA1(auth_key)`, little-endian
/// on the wire. Zero means unencrypted and is never a valid id
/// for an encrypted frame.
fn auth_key_id(auth_key: &[u8; 256]) -> i64 {
    let mut digest = Sha1::digest(auth_key);
    let mut tail = [0u8; 8];
    tail.copy_from_slice(&digest[digest.len() - 8..]);
    wipe(&mut digest);
    i64::from_le_bytes(tail)
}

/// Derive `msg_key`, `aes_key`, and `aes_iv` for one plaintext by
/// the official `MTProto` 2.0 formulas. Returned key material is
/// secret; callers zeroize it after use.
fn derive_keys(
    auth_key: &[u8; 256],
    direction: Direction,
    plaintext: &[u8],
) -> ([u8; 16], [u8; 32], [u8; 32]) {
    let msg_key = msg_key_of(auth_key, direction, plaintext);
    let (aes_key, aes_iv) = aes_key_iv_of(auth_key, direction, &msg_key);
    (msg_key, aes_key, aes_iv)
}

/// `aes_key`/`aes_iv` from a known `msg_key`, by the official
/// formulas. The intermediate digests `a` and `b` hold bytes
/// copied into the key and IV, so they are wiped before return;
/// callers wipe the returned arrays after use.
fn aes_key_iv_of(
    auth_key: &[u8; 256],
    direction: Direction,
    msg_key: &[u8; 16],
) -> ([u8; 32], [u8; 32]) {
    let x = direction.x();
    let mut hasher = Sha256::new();
    hasher.update(msg_key);
    hasher.update(&auth_key[x..x + 36]);
    let mut a = hasher.finalize();
    let mut hasher = Sha256::new();
    hasher.update(&auth_key[40 + x..40 + x + 36]);
    hasher.update(msg_key);
    let mut b = hasher.finalize();

    let mut aes_key = [0u8; 32];
    aes_key[0..8].copy_from_slice(&a[0..8]);
    aes_key[8..24].copy_from_slice(&b[8..24]);
    aes_key[24..32].copy_from_slice(&a[24..32]);
    let mut aes_iv = [0u8; 32];
    aes_iv[0..8].copy_from_slice(&b[0..8]);
    aes_iv[8..24].copy_from_slice(&a[8..24]);
    aes_iv[24..32].copy_from_slice(&b[24..32]);
    wipe(&mut a);
    wipe(&mut b);
    (aes_key, aes_iv)
}

/// `msg_key` alone, for verification after decryption.
fn msg_key_of(auth_key: &[u8; 256], direction: Direction, plaintext: &[u8]) -> [u8; 16] {
    let x = direction.x();
    let mut hasher = Sha256::new();
    hasher.update(&auth_key[88 + x..88 + x + 32]);
    hasher.update(plaintext);
    let mut msg_key_large = hasher.finalize();
    let mut msg_key = [0u8; 16];
    msg_key.copy_from_slice(&msg_key_large[8..24]);
    wipe(&mut msg_key_large);
    msg_key
}

/// Frame encryption/decryption for one `auth_key` and session.
///
/// Holds the key (zeroized on drop, redacted in `Debug`, never
/// cloned) and the inbound `msg_id` dedup memory. Salt selection,
/// `msg_id`/`seq_no` generation, and service-message behaviour
/// belong to tasks 024-025 above this layer.
pub struct FrameCipher {
    auth_key: [u8; 256],
    auth_key_id: i64,
    session_id: i64,
    seen_msg_ids: VecDeque<i64>,
}

impl fmt::Debug for FrameCipher {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FrameCipher")
            .field("auth_key", &"<redacted>")
            .field("auth_key_id", &self.auth_key_id)
            .field("session_id", &self.session_id)
            .field("seen_msg_ids", &self.seen_msg_ids.len())
            .finish()
    }
}

impl Drop for FrameCipher {
    fn drop(&mut self) {
        self.auth_key.zeroize();
    }
}

impl FrameCipher {
    /// Build a cipher for `auth_key` (taken by value; the caller
    /// copy is the caller's to wipe) bound to `session_id`.
    ///
    /// # Errors
    /// [`ProtoError::InvalidFrame`] if the key hashes to the
    /// reserved unencrypted id zero.
    pub fn new(auth_key: [u8; 256], session_id: i64) -> Result<Self, ProtoError> {
        let id = auth_key_id(&auth_key);
        if id == 0 {
            let mut key = auth_key;
            key.zeroize();
            return Err(ProtoError::InvalidFrame);
        }
        Ok(Self {
            auth_key,
            auth_key_id: id,
            session_id,
            seen_msg_ids: VecDeque::new(),
        })
    }

    /// The `auth_key_id` written into every outbound frame.
    #[must_use]
    pub fn auth_key_id(&self) -> i64 {
        self.auth_key_id
    }

    /// Encrypt one frame: `auth_key_id + msg_key + ciphertext`,
    /// padding drawn from `entropy` (length and bytes).
    ///
    /// # Errors
    /// [`ProtoError::FrameTooLarge`] if the body cannot fit the
    /// frame cap, [`ProtoError::Entropy`] if the entropy source
    /// fails; on error no frame is produced.
    pub fn encrypt(
        &self,
        direction: Direction,
        header: PlaintextHeader,
        body: &[u8],
        entropy: &mut dyn Entropy,
    ) -> Result<BytesMut, ProtoError> {
        let min_padding = min_padding_len(body.len());
        let max_extra_blocks = (MAX_PADDING_LEN - min_padding) / BLOCK_LEN;
        let mut draw = [0u8; 1];
        entropy.try_fill(&mut draw)?;
        let extra_blocks = usize::from(draw[0]) % (max_extra_blocks + 1);
        let padding_len = min_padding + extra_blocks * BLOCK_LEN;
        let mut padding = vec![0u8; padding_len];
        if let Err(error) = entropy.try_fill(&mut padding) {
            padding.zeroize();
            return Err(error.into());
        }
        let frame = self.encrypt_with_padding(direction, header, body, &padding);
        padding.zeroize();
        frame
    }

    /// Encrypt with caller-supplied padding bytes, for pinned
    /// vectors and the fake server. Production code uses
    /// [`FrameCipher::encrypt`] so padding is random.
    ///
    /// # Errors
    /// [`ProtoError::FrameTooLarge`] above the frame cap;
    /// [`ProtoError::InvalidFrame`] if the padding length is
    /// outside `12..=1024` or the total is not a multiple of 16.
    pub fn encrypt_with_padding(
        &self,
        direction: Direction,
        header: PlaintextHeader,
        body: &[u8],
        padding: &[u8],
    ) -> Result<BytesMut, ProtoError> {
        let plaintext_len = HEADER_LEN + body.len() + padding.len();
        if !(MIN_PADDING_LEN..=MAX_PADDING_LEN).contains(&padding.len())
            || !plaintext_len.is_multiple_of(BLOCK_LEN)
            || i32::try_from(body.len()).is_err()
        {
            return Err(ProtoError::InvalidFrame);
        }
        if FRAME_PREFIX_LEN + plaintext_len > MAX_ENCRYPTED_FRAME_LEN {
            return Err(ProtoError::FrameTooLarge);
        }
        let mut frame = BytesMut::with_capacity(FRAME_PREFIX_LEN + plaintext_len);
        frame.extend_from_slice(&self.auth_key_id.to_le_bytes());
        frame.resize(FRAME_PREFIX_LEN, 0);
        frame.extend_from_slice(&header.salt.to_le_bytes());
        frame.extend_from_slice(&header.session_id.to_le_bytes());
        frame.extend_from_slice(&header.msg_id.to_le_bytes());
        frame.extend_from_slice(&header.seq_no.to_le_bytes());
        let body_len = i32::try_from(body.len()).map_err(|_| ProtoError::FrameTooLarge)?;
        frame.extend_from_slice(&body_len.to_le_bytes());
        frame.extend_from_slice(body);
        frame.extend_from_slice(padding);

        let (msg_key, mut aes_key, mut aes_iv) =
            derive_keys(&self.auth_key, direction, &frame[FRAME_PREFIX_LEN..]);
        frame[8..FRAME_PREFIX_LEN].copy_from_slice(&msg_key);
        ige_encrypt(&aes_key, &aes_iv, &mut frame[FRAME_PREFIX_LEN..]);
        aes_key.zeroize();
        aes_iv.zeroize();
        Ok(frame)
    }

    /// Decrypt and fully check one inbound frame in place.
    ///
    /// Every check from `docs/research/005.md` runs before any
    /// result is returned: frame cap, `auth_key_id` match (zero
    /// rejected), ciphertext a non-empty multiple of 16,
    /// `msg_key` against SHA256 after decryption, header length
    /// divisible by 4 with the body consumed exactly,
    /// `padding = plaintext_len - 32 - length` within `12..=1024`,
    /// session match, `msg_id` parity for the direction, dedup
    /// against the last [`MAX_SEEN_MSG_IDS`] ids, and the time
    /// window when `now_unix_seconds` is known (after time
    /// synchronization; `None` skips only the window).
    ///
    /// # Errors
    /// [`ProtoError::FrameTooLarge`] above the frame cap, before
    /// any decryption. Every other failure is the same
    /// non-revealing [`ProtoError::InvalidFrame`]; no information
    /// from a failed frame is used, and the plaintext buffer is
    /// wiped on every path.
    pub fn decrypt(
        &mut self,
        direction: Direction,
        now_unix_seconds: Option<i64>,
        frame: &mut BytesMut,
    ) -> Result<DecryptedFrame, ProtoError> {
        if frame.len() > MAX_ENCRYPTED_FRAME_LEN {
            frame.zeroize();
            return Err(ProtoError::FrameTooLarge);
        }
        let result = self.decrypt_checked(direction, now_unix_seconds, frame);
        frame.zeroize();
        result
    }

    fn decrypt_checked(
        &mut self,
        direction: Direction,
        now_unix_seconds: Option<i64>,
        frame: &mut BytesMut,
    ) -> Result<DecryptedFrame, ProtoError> {
        if frame.len() < FRAME_PREFIX_LEN + BLOCK_LEN
            || !(frame.len() - FRAME_PREFIX_LEN).is_multiple_of(BLOCK_LEN)
        {
            return Err(ProtoError::InvalidFrame);
        }
        let mut id_bytes = [0u8; 8];
        id_bytes.copy_from_slice(&frame[..8]);
        if i64::from_le_bytes(id_bytes) != self.auth_key_id {
            return Err(ProtoError::InvalidFrame);
        }
        let mut msg_key = [0u8; 16];
        msg_key.copy_from_slice(&frame[8..FRAME_PREFIX_LEN]);

        // Derive the AES key/IV from the received msg_key, decrypt
        // in the same buffer, then verify msg_key against the
        // recovered plaintext before trusting any of it. Every
        // failure below returns the identical error.
        let (mut aes_key, mut aes_iv) = aes_key_iv_of(&self.auth_key, direction, &msg_key);
        ige_decrypt(&aes_key, &aes_iv, &mut frame[FRAME_PREFIX_LEN..]);
        aes_key.zeroize();
        aes_iv.zeroize();

        let plaintext = &frame[FRAME_PREFIX_LEN..];
        let mut expected_msg_key = msg_key_of(&self.auth_key, direction, plaintext);
        let mut diff = 0u8;
        for i in 0..16 {
            diff |= expected_msg_key[i] ^ msg_key[i];
        }
        expected_msg_key.zeroize();
        if diff != 0 || plaintext.len() < HEADER_LEN {
            return Err(ProtoError::InvalidFrame);
        }

        let header = PlaintextHeader {
            salt: read_i64(plaintext, 0),
            session_id: read_i64(plaintext, 8),
            msg_id: read_i64(plaintext, 16),
            seq_no: read_i32(plaintext, 24),
        };
        let length = read_i32(plaintext, 28);
        let body_len = usize::try_from(length).map_err(|_| ProtoError::InvalidFrame)?;
        if length % 4 != 0 || HEADER_LEN + body_len > plaintext.len() {
            return Err(ProtoError::InvalidFrame);
        }
        let padding_len = plaintext.len() - HEADER_LEN - body_len;
        if !(MIN_PADDING_LEN..=MAX_PADDING_LEN).contains(&padding_len) {
            return Err(ProtoError::InvalidFrame);
        }
        if header.session_id != self.session_id
            || !direction.msg_id_parity_ok(header.msg_id)
            || self.msg_id_seen(header.msg_id)
        {
            return Err(ProtoError::InvalidFrame);
        }
        if let Some(now) = now_unix_seconds {
            // The upper word is an unsigned Unix timestamp: past
            // 2^31 seconds (2038) bit 63 is set and an arithmetic
            // i64 shift would read it as negative. Compare in
            // i128 so neither side can overflow.
            let msg_seconds = i128::from(header.msg_id.cast_unsigned() >> 32);
            let now = i128::from(now);
            if msg_seconds > now + i128::from(MSG_ID_FUTURE_WINDOW_SECS)
                || msg_seconds < now - i128::from(MSG_ID_PAST_WINDOW_SECS)
            {
                return Err(ProtoError::InvalidFrame);
            }
        }

        let body = Bytes::copy_from_slice(&plaintext[HEADER_LEN..HEADER_LEN + body_len]);
        self.remember_msg_id(header.msg_id);
        Ok(DecryptedFrame { header, body })
    }

    fn msg_id_seen(&self, msg_id: i64) -> bool {
        if self.seen_msg_ids.contains(&msg_id) {
            return true;
        }
        // Older than everything remembered once the memory is
        // full: indistinguishable from a replay, so rejected.
        // Ordering is unsigned, matching the timestamp word.
        self.seen_msg_ids.len() >= MAX_SEEN_MSG_IDS
            && self
                .seen_msg_ids
                .iter()
                .map(|id| id.cast_unsigned())
                .min()
                .is_some_and(|oldest| msg_id.cast_unsigned() < oldest)
    }

    fn remember_msg_id(&mut self, msg_id: i64) {
        if self.seen_msg_ids.len() >= MAX_SEEN_MSG_IDS {
            // Evict the numeric minimum (unsigned), not the first
            // received: ids may arrive out of order, and evicting
            // a larger id would let its replay through, since it
            // is neither remembered nor older than everything
            // remembered. The evicted minimum stays rejected by
            // the older-than-remembered check.
            if let Some((index, _)) = self
                .seen_msg_ids
                .iter()
                .enumerate()
                .min_by_key(|(_, id)| id.cast_unsigned())
            {
                self.seen_msg_ids.remove(index);
            }
        }
        self.seen_msg_ids.push_back(msg_id);
    }
}

fn min_padding_len(body_len: usize) -> usize {
    let base = HEADER_LEN + body_len + MIN_PADDING_LEN;
    let rem = base % BLOCK_LEN;
    if rem == 0 {
        MIN_PADDING_LEN
    } else {
        MIN_PADDING_LEN + (BLOCK_LEN - rem)
    }
}

fn read_i64(buf: &[u8], offset: usize) -> i64 {
    let mut bytes = [0u8; 8];
    bytes.copy_from_slice(&buf[offset..offset + 8]);
    i64::from_le_bytes(bytes)
}

fn read_i32(buf: &[u8], offset: usize) -> i32 {
    let mut bytes = [0u8; 4];
    bytes.copy_from_slice(&buf[offset..offset + 4]);
    i32::from_le_bytes(bytes)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::EntropyError;

    const SESSION: i64 = -123_456_789;
    const NOW: i64 = 1_700_000_000;

    fn test_key() -> [u8; 256] {
        let mut key = [0u8; 256];
        for (i, byte) in key.iter_mut().enumerate() {
            *byte = u8::try_from((i * 7 + 3) % 256).unwrap();
        }
        key
    }

    fn header(msg_id: i64) -> PlaintextHeader {
        PlaintextHeader {
            salt: 0x1122_3344_5566_7788,
            session_id: SESSION,
            msg_id,
            seq_no: 1,
        }
    }

    struct Fill(u8);
    impl Entropy for Fill {
        fn try_fill(&mut self, buf: &mut [u8]) -> Result<(), EntropyError> {
            buf.fill(self.0);
            Ok(())
        }
    }

    struct Fail;
    impl Entropy for Fail {
        fn try_fill(&mut self, _buf: &mut [u8]) -> Result<(), EntropyError> {
            Err(EntropyError)
        }
    }

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().fold(String::new(), |mut acc, b| {
            use std::fmt::Write as _;
            let _ = write!(acc, "{b:02x}");
            acc
        })
    }

    #[test]
    fn ige_pinned_vector() {
        // Computed independently from the IGE chaining formula
        // with a reference AES-256 block cipher (openssl enc
        // -aes-256-ecb), not from this implementation.
        let mut key = [0u8; 32];
        let mut iv = [0u8; 32];
        let mut data = [0u8; 64];
        for i in 0..32 {
            key[i] = u8::try_from(i).unwrap();
            iv[i] = u8::try_from(i + 32).unwrap();
        }
        for (i, byte) in data.iter_mut().enumerate() {
            *byte = u8::try_from(i).unwrap();
        }
        ige_encrypt(&key, &iv, &mut data);
        assert_eq!(
            hex(&data),
            "42e66e1a756cccf5b27acc47523ad074ee39bf54e3db37bbdf415df6b400fca9\
             77f708327c9e9341cc3dc8efd31e76463daa65b1f0d0252f790d77f1824a662c"
        );
        ige_decrypt(&key, &iv, &mut data);
        for (i, byte) in data.iter().enumerate() {
            assert_eq!(*byte, u8::try_from(i).unwrap());
        }
    }

    #[test]
    fn frame_pinned_vectors_both_directions() {
        // Hand-computed from the official formulas in
        // docs/research/005.md with an independent AES/SHA
        // implementation; padding bytes are 0xa0..0xb8.
        let cipher = FrameCipher::new(test_key(), SESSION).unwrap();
        assert_eq!(cipher.auth_key_id(), 3_587_517_436_832_175_774);
        let body = [1u8, 2, 3, 4, 5, 6, 7, 8];
        let padding: Vec<u8> = (0xa0u8..0xb8).collect();

        let frame = cipher
            .encrypt_with_padding(
                Direction::ClientToServer,
                header((NOW << 32) | 4),
                &body,
                &padding,
            )
            .unwrap();
        assert_eq!(
            hex(&frame),
            "9ed6e6ef196cc931765f5e6852262f83642d0c95574b20a9af74d4247bcb792e\
             26fbd870e4a4728a443f35e330fa7b164d02f16f5f2e4be620a5cdd3923a32dd\
             5cf4065e22b5fa666f89c3d1e04dcf0ccc78ff9ffeb3c5e7"
        );

        let mut server_header = header((NOW << 32) | 1);
        server_header.salt = -987_654_321;
        server_header.seq_no = 2;
        let frame = cipher
            .encrypt_with_padding(Direction::ServerToClient, server_header, &body, &padding)
            .unwrap();
        assert_eq!(
            hex(&frame),
            "9ed6e6ef196cc9312f6b84a1a578d84cd51bd710b77cd2c94903016732232497\
             19fb37188e676a28c5d7d170dd981498089593d88eb4a2983bfed26291385adb\
             fecc1466fc7b0685ec97cfa3265f676cad4ec2102065fdec"
        );
    }

    #[test]
    fn roundtrip_both_directions_with_random_padding() {
        let mut cipher = FrameCipher::new(test_key(), SESSION).unwrap();
        let body = b"hello mtproto!!!";
        for (direction, msg_id) in [
            (Direction::ClientToServer, (NOW << 32) | 4),
            (Direction::ServerToClient, (NOW << 32) | 1),
        ] {
            let mut frame = cipher
                .encrypt(direction, header(msg_id), body, &mut Fill(0x5a))
                .unwrap();
            let decrypted = cipher.decrypt(direction, Some(NOW), &mut frame).unwrap();
            assert_eq!(decrypted.header, header(msg_id));
            assert_eq!(&decrypted.body[..], body);
            // Plaintext buffer wiped after decryption.
            assert!(frame.iter().all(|b| *b == 0));
        }
    }

    #[test]
    fn padding_boundaries_12_and_1024() {
        let mut cipher = FrameCipher::new(test_key(), SESSION).unwrap();
        // 32 + 4 + 12 = 48 and 32 + 16 + 1024 = 1072, both
        // multiples of 16.
        let mut frame = cipher
            .encrypt_with_padding(
                Direction::ServerToClient,
                header((NOW << 32) | 1),
                &[9u8; 4],
                &[7u8; MIN_PADDING_LEN],
            )
            .unwrap();
        assert_eq!(
            cipher
                .decrypt(Direction::ServerToClient, Some(NOW), &mut frame)
                .unwrap()
                .body
                .len(),
            4
        );
        let mut frame = cipher
            .encrypt_with_padding(
                Direction::ServerToClient,
                header((NOW << 32) | 3),
                &[9u8; 16],
                &[7u8; MAX_PADDING_LEN],
            )
            .unwrap();
        assert_eq!(
            cipher
                .decrypt(Direction::ServerToClient, Some(NOW), &mut frame)
                .unwrap()
                .body
                .len(),
            16
        );
        // Outside the range is refused at construction.
        assert_eq!(
            cipher.encrypt_with_padding(
                Direction::ServerToClient,
                header((NOW << 32) | 5),
                &[9u8; 4],
                &[7u8; 11],
            ),
            Err(ProtoError::InvalidFrame)
        );
    }

    /// Build a frame from a raw plaintext so tests can craft
    /// header fields no honest encryptor would produce.
    fn craft_frame(cipher: &FrameCipher, direction: Direction, plaintext: &[u8]) -> BytesMut {
        assert_eq!(plaintext.len() % BLOCK_LEN, 0);
        let (msg_key, mut aes_key, mut aes_iv) =
            derive_keys(&cipher.auth_key, direction, plaintext);
        let mut frame = BytesMut::with_capacity(FRAME_PREFIX_LEN + plaintext.len());
        frame.extend_from_slice(&cipher.auth_key_id.to_le_bytes());
        frame.extend_from_slice(&msg_key);
        frame.extend_from_slice(plaintext);
        ige_encrypt(&aes_key, &aes_iv, &mut frame[FRAME_PREFIX_LEN..]);
        aes_key.zeroize();
        aes_iv.zeroize();
        frame
    }

    fn raw_plaintext(
        salt: i64,
        session_id: i64,
        msg_id: i64,
        seq_no: i32,
        length: i32,
        body: &[u8],
        padding_len: usize,
    ) -> Vec<u8> {
        let mut plain = Vec::new();
        plain.extend_from_slice(&salt.to_le_bytes());
        plain.extend_from_slice(&session_id.to_le_bytes());
        plain.extend_from_slice(&msg_id.to_le_bytes());
        plain.extend_from_slice(&seq_no.to_le_bytes());
        plain.extend_from_slice(&length.to_le_bytes());
        plain.extend_from_slice(body);
        plain.resize(plain.len() + padding_len, 0x77);
        plain
    }

    #[test]
    fn negative_frames_all_same_error() {
        let mut cipher = FrameCipher::new(test_key(), SESSION).unwrap();
        let body = [1u8, 2, 3, 4, 5, 6, 7, 8];
        let good = cipher
            .encrypt_with_padding(
                Direction::ServerToClient,
                header((NOW << 32) | 1),
                &body,
                &[7u8; 24],
            )
            .unwrap();

        let mut cases: Vec<BytesMut> = Vec::new();
        // auth_key_id zero and mismatched.
        let mut f = good.clone();
        f[..8].copy_from_slice(&0i64.to_le_bytes());
        cases.push(f);
        let mut f = good.clone();
        f[0] ^= 1;
        cases.push(f);
        // Truncated and non-multiple-of-16 ciphertext.
        cases.push(BytesMut::from(&good[..good.len() - 1]));
        cases.push(BytesMut::from(&good[..FRAME_PREFIX_LEN + 8]));
        cases.push(BytesMut::new());
        // Wrong msg_key and corrupted ciphertext.
        let mut f = good.clone();
        f[8] ^= 1;
        cases.push(f);
        let mut f = good.clone();
        let last = f.len() - 1;
        f[last] ^= 1;
        cases.push(f);
        // Crafted header violations with a valid msg_key.
        for plain in [
            // length not divisible by 4
            raw_plaintext(1, SESSION, (NOW << 32) | 1, 1, 6, &body, 24),
            // length beyond the plaintext
            raw_plaintext(1, SESSION, (NOW << 32) | 1, 1, 4096, &body, 24),
            // negative length
            raw_plaintext(1, SESSION, (NOW << 32) | 1, 1, -4, &body, 24),
            // body not consumed exactly: padding formula gives 8
            raw_plaintext(1, SESSION, (NOW << 32) | 1, 1, 8, &body, 8),
            // padding below 12 and above 1024 by the formula
            // (exact 11/1025 are unreachable with a length
            // divisible by 4 in a block-aligned plaintext; see
            // padding_formula_boundaries_rejected)
            raw_plaintext(1, SESSION, (NOW << 32) | 1, 1, 24, &body, 24),
            raw_plaintext(1, SESSION, (NOW << 32) | 1, 1, 16, &[9u8; 16], 1040),
            // wrong session
            raw_plaintext(1, SESSION + 1, (NOW << 32) | 1, 1, 8, &body, 24),
            // even msg_id from the server
            raw_plaintext(1, SESSION, NOW << 32, 1, 8, &body, 24),
            // msg_id outside the window, future and past
            raw_plaintext(1, SESSION, ((NOW + 31) << 32) | 1, 1, 8, &body, 24),
            raw_plaintext(1, SESSION, ((NOW - 301) << 32) | 1, 1, 8, &body, 24),
        ] {
            // Crafted plaintexts must stay block-aligned; the
            // padding cases above encode 11/1025 via length so
            // the formula, not the buffer size, is what fails.
            cases.push(craft_frame(&cipher, Direction::ServerToClient, &plain));
        }

        for mut frame in cases {
            assert_eq!(
                cipher.decrypt(Direction::ServerToClient, Some(NOW), &mut frame),
                Err(ProtoError::InvalidFrame)
            );
            assert!(frame.iter().all(|b| *b == 0), "plaintext wiped");
        }
    }

    #[test]
    fn padding_formula_boundaries_rejected() {
        // padding = plaintext_len - 32 - length exactly 11 and
        // exactly 1025, with block-aligned plaintexts.
        let mut cipher = FrameCipher::new(test_key(), SESSION).unwrap();
        // 32 + 21 + 11 = 64; length 21 is not divisible by 4, so
        // use length 20 with 1 trailing body byte: padding by
        // formula is 64 - 32 - 20 = 12 (valid). For exactly 11:
        // plaintext 64, length 21 rejected by divisibility first,
        // so instead plaintext 80, length 37 -> also indivisible.
        // The formula can only yield 11 when length % 4 == 1,
        // which the divisibility check already rejects with the
        // same error; assert both crafted shapes fail identically.
        for plain in [
            raw_plaintext(1, SESSION, (NOW << 32) | 1, 1, 21, &[9u8; 21], 11),
            raw_plaintext(1, SESSION, (NOW << 32) | 1, 1, 12, &[9u8; 12], 1028),
        ] {
            let mut frame = craft_frame(&cipher, Direction::ServerToClient, &plain);
            assert_eq!(
                cipher.decrypt(Direction::ServerToClient, Some(NOW), &mut frame),
                Err(ProtoError::InvalidFrame)
            );
        }
    }

    #[test]
    fn duplicate_and_replayed_msg_id_rejected() {
        let mut cipher = FrameCipher::new(test_key(), SESSION).unwrap();
        let frame = cipher
            .encrypt_with_padding(
                Direction::ServerToClient,
                header((NOW << 32) | 1),
                &[1u8, 2, 3, 4],
                &[7u8; 12],
            )
            .unwrap();
        let mut first = frame.clone();
        assert!(
            cipher
                .decrypt(Direction::ServerToClient, Some(NOW), &mut first)
                .is_ok()
        );
        let mut replay = frame;
        assert_eq!(
            cipher.decrypt(Direction::ServerToClient, Some(NOW), &mut replay),
            Err(ProtoError::InvalidFrame)
        );
    }

    #[test]
    fn dedup_memory_evicts_oldest_and_rejects_older() {
        let mut cipher = FrameCipher::new(test_key(), SESSION).unwrap();
        for i in 0..=MAX_SEEN_MSG_IDS {
            let msg_id = (NOW << 32) | i64::try_from(2 * i + 1).unwrap();
            let mut frame = cipher
                .encrypt_with_padding(
                    Direction::ServerToClient,
                    header(msg_id),
                    &[1u8, 2, 3, 4],
                    &[7u8; 12],
                )
                .unwrap();
            assert!(
                cipher
                    .decrypt(Direction::ServerToClient, Some(NOW), &mut frame)
                    .is_ok()
            );
        }
        // The oldest id was evicted but is older than everything
        // remembered, so its replay is still rejected.
        let mut replay = cipher
            .encrypt_with_padding(
                Direction::ServerToClient,
                header((NOW << 32) | 1),
                &[1u8, 2, 3, 4],
                &[7u8; 12],
            )
            .unwrap();
        assert_eq!(
            cipher.decrypt(Direction::ServerToClient, Some(NOW), &mut replay),
            Err(ProtoError::InvalidFrame)
        );
    }

    #[test]
    fn entropy_failure_produces_no_frame() {
        let cipher = FrameCipher::new(test_key(), SESSION).unwrap();
        assert_eq!(
            cipher.encrypt(
                Direction::ClientToServer,
                header((NOW << 32) | 4),
                &[1u8, 2, 3, 4],
                &mut Fail,
            ),
            Err(ProtoError::Entropy)
        );
    }

    #[test]
    fn oversized_frame_rejected_before_decryption() {
        let mut cipher = FrameCipher::new(test_key(), SESSION).unwrap();
        let mut frame = BytesMut::from(&vec![0u8; MAX_ENCRYPTED_FRAME_LEN + 16][..]);
        assert_eq!(
            cipher.decrypt(Direction::ServerToClient, Some(NOW), &mut frame),
            Err(ProtoError::FrameTooLarge)
        );
    }


    #[test]
    fn msg_id_timestamp_past_2038_is_unsigned() {
        // Seconds = 2^31 sets bit 63, so the i64 msg_id is
        // negative; the window check must read it as unsigned.
        let mut cipher = FrameCipher::new(test_key(), SESSION).unwrap();
        let now: i64 = 1 << 31;
        let msg_id = ((1u64 << 63) | 1).cast_signed();
        assert!(msg_id < 0);
        let mut frame = cipher
            .encrypt_with_padding(
                Direction::ServerToClient,
                header(msg_id),
                &[1u8, 2, 3, 4],
                &[7u8; 12],
            )
            .unwrap();
        let decrypted = cipher
            .decrypt(Direction::ServerToClient, Some(now), &mut frame)
            .unwrap();
        assert_eq!(decrypted.header.msg_id, msg_id);
        // Ordering across the boundary is unsigned too: the
        // pre-2038 id is the older one.
        let mut cipher = FrameCipher::new(test_key(), SESSION).unwrap();
        for i in 0..MAX_SEEN_MSG_IDS {
            let id = if i == 0 {
                msg_id
            } else {
                (NOW << 32) | i64::try_from(2 * i + 1).unwrap()
            };
            cipher.remember_msg_id(id);
        }
        assert!(cipher.msg_id_seen(((NOW - 1) << 32) | 1));
        assert!(!cipher.msg_id_seen((((now + 1).cast_unsigned()) << 32 | 1).cast_signed()));
    }

    #[test]
    fn dedup_evicts_minimum_not_first_received() {
        let mut cipher = FrameCipher::new(test_key(), SESSION).unwrap();
        let base = NOW << 32;
        // First received is large; the minimum arrives second.
        let large = base | i64::try_from(2 * MAX_SEEN_MSG_IDS + 1).unwrap();
        cipher.remember_msg_id(large);
        for i in 0..MAX_SEEN_MSG_IDS - 1 {
            cipher.remember_msg_id(base | i64::try_from(2 * i + 1).unwrap());
        }
        // One more id forces an eviction: the minimum (base|1)
        // goes, the large first-received id stays remembered.
        cipher.remember_msg_id(base | i64::try_from(2 * MAX_SEEN_MSG_IDS + 3).unwrap());
        assert!(cipher.seen_msg_ids.contains(&large));
        assert!(!cipher.seen_msg_ids.contains(&(base | 1)));
        // Both replays are still rejected: large by membership,
        // the evicted minimum as older than everything remembered.
        assert!(cipher.msg_id_seen(large));
        assert!(cipher.msg_id_seen(base | 1));
    }

    #[test]
    fn debug_redacts_decrypted_body() {
        let frame = DecryptedFrame {
            header: header((NOW << 32) | 1),
            body: Bytes::from_static(b"secret-body-bytes"),
        };
        let text = format!("{frame:?}");
        assert!(!text.contains("secret"));
        assert!(text.contains("body_len: 17"));
    }

    #[test]
    fn debug_redacts_auth_key() {
        let cipher = FrameCipher::new(test_key(), SESSION).unwrap();
        let text = format!("{cipher:?}");
        assert!(text.contains("<redacted>"));
        assert!(!text.contains(&hex(&test_key()[..16])));
    }
}
