//! Generated Telegram TL types plus the wire runtime they use.
//!
//! Types are generated from the official schema in `schema/` by
//! `cargo xtask gen`; see `docs/research/002.md`. Serialization
//! follows <https://core.telegram.org/mtproto/serialize>: boxed
//! values start with the constructor number, bare values do not,
//! and everything is little-endian.
#![forbid(unsafe_code)]

pub use bytes::{Bytes, BytesMut};
pub use bytestring::ByteString;

/// Maximum nesting depth accepted while decoding untrusted input.
pub const MAX_DEPTH: usize = 128;
/// Maximum elements accepted in one vector while decoding.
pub const MAX_VECTOR_LEN: usize = 1_000_000;
/// Maximum bytes accepted in one string or bytes field while decoding.
pub const MAX_FIELD_LEN: usize = 64 * 1024 * 1024;

/// Decoding failure. Never a panic, whatever the input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// Input ended before the value was complete.
    UnexpectedEof,
    /// Constructor number not part of the expected type.
    UnknownConstructor(u32),
    /// A length or count exceeded the decoding limits.
    TooLarge,
    /// Nesting exceeded [`MAX_DEPTH`].
    TooDeep,
    /// Extra bytes remained after a complete value.
    TrailingBytes(usize),
    /// Invalid padding or length prefix in a string or bytes field.
    InvalidLength,
    /// Flag bits set that the pinned schema does not know; their
    /// field lengths are unknown, so they cannot be skipped safely.
    UnknownFlagBits(u32),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnexpectedEof => write!(f, "unexpected end of TL input"),
            Self::UnknownConstructor(id) => write!(f, "unknown TL constructor {id:#010x}"),
            Self::TooLarge => write!(f, "TL field exceeds decoding limits"),
            Self::TooDeep => write!(f, "TL nesting exceeds decoding limits"),
            Self::TrailingBytes(n) => write!(f, "{n} trailing bytes after TL value"),
            Self::InvalidLength => write!(f, "invalid TL length prefix or padding"),
            Self::UnknownFlagBits(bits) => write!(f, "unknown TL flag bits {bits:#010x}"),
        }
    }
}

impl std::error::Error for Error {}

/// A value that can be written to the TL wire format.
pub trait Serialize {
    /// Append the boxed form (with constructor number where applicable).
    fn serialize(&self, out: &mut BytesMut);
    /// Append the bare form (without constructor number).
    fn serialize_bare(&self, out: &mut BytesMut) {
        self.serialize(out);
    }
}

/// A value that can be read from the TL wire format.
pub trait Deserialize: Sized {
    /// Read the boxed form from `input`, advancing it.
    ///
    /// # Errors
    /// Returns [`Error`] on truncated, oversized or unknown input.
    fn deserialize(input: &mut &[u8]) -> Result<Self, Error> {
        Self::deserialize_depth(input, 0)
    }
    /// Read with an explicit nesting depth, for generated code.
    ///
    /// # Errors
    /// Returns [`Error`] on truncated, oversized or unknown input.
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, Error>;
    /// Read the bare form (without constructor number).
    ///
    /// # Errors
    /// Returns [`Error`] on truncated, oversized or unknown input.
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, Error> {
        Self::deserialize_depth(input, depth)
    }
}

/// A raw boxed TL object whose type is not known statically
/// (`Object` and `!X` in the schema). Bytes are preserved exactly.
#[derive(Clone, PartialEq, Eq, Default)]
pub struct RawObject {
    /// Complete boxed bytes of the object.
    pub bytes: Bytes,
}

impl std::fmt::Debug for RawObject {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Length only: raw bytes may carry secrets (contract fix 2).
        f.debug_struct("RawObject")
            .field("bytes_len", &self.bytes.len())
            .finish()
    }
}

impl Serialize for RawObject {
    fn serialize(&self, out: &mut BytesMut) {
        out.extend_from_slice(&self.bytes);
    }
}

impl Deserialize for RawObject {
    fn deserialize_depth(input: &mut &[u8], _depth: usize) -> Result<Self, Error> {
        let bytes = Bytes::copy_from_slice(input);
        *input = &[];
        Ok(Self { bytes })
    }
}

/// Read exactly `n` bytes.
///
/// # Errors
/// Returns [`Error::UnexpectedEof`] when input is shorter than `n`.
pub fn take<'a>(input: &mut &'a [u8], n: usize) -> Result<&'a [u8], Error> {
    if input.len() < n {
        return Err(Error::UnexpectedEof);
    }
    let (head, rest) = input.split_at(n);
    *input = rest;
    Ok(head)
}

/// Read a little-endian u32 constructor number.
///
/// # Errors
/// Returns [`Error::UnexpectedEof`] on short input.
pub fn read_id(input: &mut &[u8]) -> Result<u32, Error> {
    let b = take(input, 4)?;
    Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

/// Check nesting depth for generated code.
///
/// # Errors
/// Returns [`Error::TooDeep`] past [`MAX_DEPTH`].
pub fn check_depth(depth: usize) -> Result<usize, Error> {
    if depth >= MAX_DEPTH {
        Err(Error::TooDeep)
    } else {
        Ok(depth + 1)
    }
}

fn write_len_prefixed(out: &mut BytesMut, data: &[u8]) {
    if data.len() <= 253 {
        out.extend_from_slice(&[u8::try_from(data.len()).unwrap_or(u8::MAX)]);
    } else {
        let len = data.len();
        out.extend_from_slice(&[
            254,
            u8::try_from(len & 0xff).unwrap_or(0),
            u8::try_from((len >> 8) & 0xff).unwrap_or(0),
            u8::try_from((len >> 16) & 0xff).unwrap_or(0),
        ]);
    }
    out.extend_from_slice(data);
    let total = if data.len() <= 253 { 1 } else { 4 } + data.len();
    let pad = (4 - total % 4) % 4;
    out.extend_from_slice(&[0u8; 3][..pad]);
}

fn read_len_prefixed<'a>(input: &mut &'a [u8]) -> Result<&'a [u8], Error> {
    let first = take(input, 1)?[0];
    let (len, header) = if first <= 253 {
        (usize::from(first), 1usize)
    } else if first == 254 {
        let b = take(input, 3)?;
        (
            usize::from(b[0]) | usize::from(b[1]) << 8 | usize::from(b[2]) << 16,
            4usize,
        )
    } else {
        return Err(Error::InvalidLength);
    };
    if len > MAX_FIELD_LEN {
        return Err(Error::TooLarge);
    }
    let data = take(input, len)?;
    let pad = (4 - (header + len) % 4) % 4;
    let padding = take(input, pad)?;
    if padding.iter().any(|b| *b != 0) {
        return Err(Error::InvalidLength);
    }
    Ok(data)
}

macro_rules! primitive {
    ($ty:ty, $n:expr) => {
        impl Serialize for $ty {
            fn serialize(&self, out: &mut BytesMut) {
                out.extend_from_slice(&self.to_le_bytes());
            }
        }
        impl Deserialize for $ty {
            fn deserialize_depth(input: &mut &[u8], _depth: usize) -> Result<Self, Error> {
                let b = take(input, $n)?;
                let mut buf = [0u8; $n];
                buf.copy_from_slice(b);
                Ok(Self::from_le_bytes(buf))
            }
        }
    };
}

primitive!(i32, 4);
primitive!(u32, 4);
primitive!(i64, 8);
primitive!(f64, 8);

impl Serialize for Bytes {
    fn serialize(&self, out: &mut BytesMut) {
        write_len_prefixed(out, self);
    }
}

impl Deserialize for Bytes {
    fn deserialize_depth(input: &mut &[u8], _depth: usize) -> Result<Self, Error> {
        Ok(Bytes::copy_from_slice(read_len_prefixed(input)?))
    }
}

impl Serialize for ByteString {
    fn serialize(&self, out: &mut BytesMut) {
        write_len_prefixed(out, self.as_bytes());
    }
}

impl Deserialize for ByteString {
    fn deserialize_depth(input: &mut &[u8], _depth: usize) -> Result<Self, Error> {
        // Lossy on invalid UTF-8 instead of dropping the message (PLAN section 2).
        Ok(ByteString::from(
            String::from_utf8_lossy(read_len_prefixed(input)?).into_owned(),
        ))
    }
}

impl<const N: usize> Serialize for [u8; N] {
    fn serialize(&self, out: &mut BytesMut) {
        out.extend_from_slice(self);
    }
}

impl<const N: usize> Deserialize for [u8; N] {
    fn deserialize_depth(input: &mut &[u8], _depth: usize) -> Result<Self, Error> {
        let mut buf = [0u8; N];
        buf.copy_from_slice(take(input, N)?);
        Ok(buf)
    }
}

/// Constructor number of the universal `vector` constructor.
pub const VECTOR_ID: u32 = 0x1cb5_c415;

impl<T: Serialize> Serialize for Vec<T> {
    fn serialize(&self, out: &mut BytesMut) {
        out.extend_from_slice(&VECTOR_ID.to_le_bytes());
        out.extend_from_slice(&u32::try_from(self.len()).unwrap_or(u32::MAX).to_le_bytes());
        for item in self {
            item.serialize(out);
        }
    }
    fn serialize_bare(&self, out: &mut BytesMut) {
        out.extend_from_slice(&u32::try_from(self.len()).unwrap_or(u32::MAX).to_le_bytes());
        for item in self {
            item.serialize(out);
        }
    }
}

impl<T: Deserialize> Deserialize for Vec<T> {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, Error> {
        let depth = check_depth(depth)?;
        let id = read_id(input)?;
        if id != VECTOR_ID {
            return Err(Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, Error> {
        let count = u32::deserialize_depth(input, depth)? as usize;
        if count > MAX_VECTOR_LEN {
            return Err(Error::TooLarge);
        }
        let mut items = Vec::with_capacity(count.min(1024));
        for _ in 0..count {
            items.push(T::deserialize_depth(input, depth)?);
        }
        Ok(items)
    }
}

/// Serialize a bare vector whose elements are bare constructors.
pub fn serialize_bare_vec<T: Serialize>(items: &[T], out: &mut BytesMut) {
    out.extend_from_slice(&u32::try_from(items.len()).unwrap_or(u32::MAX).to_le_bytes());
    for item in items {
        item.serialize_bare(out);
    }
}

/// Deserialize a bare vector whose elements are bare constructors.
///
/// # Errors
/// Returns [`Error`] on malformed input.
pub fn deserialize_bare_vec<T: Deserialize>(
    input: &mut &[u8],
    depth: usize,
) -> Result<Vec<T>, Error> {
    let count = u32::deserialize_depth(input, depth)? as usize;
    if count > MAX_VECTOR_LEN {
        return Err(Error::TooLarge);
    }
    let mut items = Vec::with_capacity(count.min(1024));
    for _ in 0..count {
        items.push(T::deserialize_bare(input, depth)?);
    }
    Ok(items)
}

/// Serialize a value to fresh bytes.
#[must_use]
pub fn to_bytes<T: Serialize>(value: &T) -> BytesMut {
    let mut out = BytesMut::new();
    value.serialize(&mut out);
    out
}

/// Deserialize a complete value, rejecting trailing bytes.
///
/// # Errors
/// Returns [`Error`] on malformed input or trailing bytes.
pub fn from_bytes<T: Deserialize>(mut input: &[u8]) -> Result<T, Error> {
    let value = T::deserialize(&mut input)?;
    if input.is_empty() {
        Ok(value)
    } else {
        Err(Error::TrailingBytes(input.len()))
    }
}

/// A TL function with a statically known response type.
pub trait Function: Serialize {
    /// Response type returned by the server.
    type Response: Deserialize;
    /// Combinator number of the function.
    const ID: u32;
}

/// Generated TL types and functions.
pub mod generated;
pub use generated::{LAYER, functions, types};

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn string_roundtrip_and_padding() {
        for text in ["", "a", "abcd", "hello world"] {
            let value = ByteString::from(text);
            let bytes = to_bytes(&value);
            assert_eq!(bytes.len() % 4, 0);
            assert_eq!(from_bytes::<ByteString>(&bytes).unwrap(), value);
        }
        let long = ByteString::from("x".repeat(300));
        let bytes = to_bytes(&long);
        assert_eq!(from_bytes::<ByteString>(&bytes).unwrap(), long);
    }

    #[test]
    fn malformed_input_errors_not_panics() {
        assert!(from_bytes::<ByteString>(&[5, b'a']).is_err());
        assert!(from_bytes::<Vec<i32>>(&[0xff, 0xff, 0xff, 0xff]).is_err());
        assert!(from_bytes::<i32>(&[1, 2, 3, 4, 5]).is_err());
    }
}
