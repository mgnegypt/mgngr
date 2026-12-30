//! Task 021: the `auth_key` handshake state machine, vectors, and
//! the in-memory fake server gate.
//!
//! [`AuthKeyHandshake`] is the explicit sans-IO machine of
//! `docs/research/004.md`, assembled from the pieces tasks 017-020
//! landed: frame classification and retransmission timing (017),
//! `pq` factoring, RSA selection, and `RSA_PAD` (018), server DH
//! decryption and checks (019), and DH completion (020). One input
//! per response, one send or one completion out, no response
//! accepted out of order, and every error terminal with temporary
//! secrets wiped. Entropy and clock samples enter from outside, so
//! the whole machine is deterministically testable and fuzzable
//! through this public interface only.

use std::fmt;
use std::time::Instant;

use bytes::{Bytes, BytesMut};
use zeroize::Zeroize;

use crate::dh_gen::{DhCompletion, DhGenError, DhGenStep};
use crate::pq_rsa::{
    PqRsaError, build_p_q_inner_data_dc, build_req_pq_multi, factor_pq, parse_res_pq, rsa_pad,
    select_rsa_key,
};
use crate::server_dh::{DhPrimeCache, ServerDhError, parse_server_dh_params_ok};
use crate::{
    AuthKeyMaterial, ClockSample, DcTarget, Entropy, ProtoError, RetransmitTimer, RsaPublicKey,
    SecretArray, WaitingState, classify_inbound, next_message_id, validate_server_keys,
};

/// `req_DH_params` constructor id from the official schema
/// (`schema/mtproto.tl`).
const REQ_DH_PARAMS: u32 = 0xd712_e4be;

/// Named handshake errors. Each variant is the named error of the
/// step that failed; no variant carries secret bytes, and every
/// error is terminal for the attempt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandshakeError {
    /// Frame, clock, transport-payload, or key-list contract (017).
    Proto(ProtoError),
    /// `resPQ`, `pq`, RSA selection, or `RSA_PAD` contract (018).
    PqRsa(PqRsaError),
    /// `server_DH_params_ok` decryption or DH checks (019).
    ServerDh(ServerDhError),
    /// DH completion or `dh_gen_*` verification (020).
    DhGen(DhGenError),
}

impl fmt::Display for HandshakeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Proto(error) => write!(f, "{error}"),
            Self::PqRsa(error) => write!(f, "{error}"),
            Self::ServerDh(error) => write!(f, "{error}"),
            Self::DhGen(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for HandshakeError {}

impl From<ProtoError> for HandshakeError {
    fn from(error: ProtoError) -> Self {
        Self::Proto(error)
    }
}

impl From<PqRsaError> for HandshakeError {
    fn from(error: PqRsaError) -> Self {
        Self::PqRsa(error)
    }
}

impl From<ServerDhError> for HandshakeError {
    fn from(error: ServerDhError) -> Self {
        Self::ServerDh(error)
    }
}

impl From<DhGenError> for HandshakeError {
    fn from(error: DhGenError) -> Self {
        Self::DhGen(error)
    }
}

/// One handshake outcome: the next frame to send, or the completed
/// material moved by ownership only.
// The research 004 contract hands material over unboxed by
// ownership, as in task 020's `DhGenStep`.
#[allow(clippy::large_enum_variant)]
pub enum HandshakeStep {
    /// Send this frame and wait for the next response.
    Send(Bytes),
    /// `dh_gen_ok` verified; the handshake is complete.
    Done(AuthKeyMaterial),
}

impl fmt::Debug for HandshakeStep {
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

/// The sans-IO `auth_key` handshake machine for one attempt.
///
/// Owns the query nonce, the secret `new_nonce` until DH
/// completion takes it, the trusted key list, the caller-supplied
/// [`Entropy`], and the retransmission timer of the current query.
/// After completion or any error the machine is terminal: further
/// input or timeout is [`ProtoError::Terminal`] and temporary
/// secrets are wiped.
pub struct AuthKeyHandshake<R: Entropy> {
    target: DcTarget,
    keys: Vec<RsaPublicKey>,
    rng: R,
    state: Option<WaitingState>,
    nonce: [u8; 16],
    server_nonce: [u8; 16],
    new_nonce: Option<SecretArray<32>>,
    completion: Option<DhCompletion>,
    cache: DhPrimeCache,
    timer: RetransmitTimer,
    last_outbound_message_id: i64,
    last_inbound_message_id: Option<i64>,
    last_sample: Instant,
}

impl<R: Entropy> AuthKeyHandshake<R> {
    /// Start one attempt: validate the trusted keys, draw the
    /// query nonce, and build the first `req_pq_multi` frame.
    ///
    /// # Errors
    /// [`ProtoError::InvalidServerKeys`] for an empty, oversized,
    /// or duplicated key list, [`ProtoError::Entropy`] when the
    /// nonce draw fails, and [`ProtoError::InvalidFrame`] when
    /// `now.unix` cannot form an outbound `message_id`.
    pub fn new(
        target: DcTarget,
        server_keys: &[RsaPublicKey],
        mut rng: R,
        now: ClockSample,
    ) -> Result<(Self, Bytes), HandshakeError> {
        validate_server_keys(server_keys)?;
        let mut nonce = [0u8; 16];
        rng.try_fill(&mut nonce).map_err(|_| ProtoError::Entropy)?;
        let message_id = next_message_id(now.unix, None)?;
        let frame = build_req_pq_multi(&nonce, message_id)?;
        let machine = Self {
            target,
            keys: server_keys.to_vec(),
            rng,
            state: Some(WaitingState::ResPq),
            nonce,
            server_nonce: [0u8; 16],
            new_nonce: None,
            completion: None,
            cache: DhPrimeCache::new(),
            timer: RetransmitTimer::new(frame.clone(), now.monotonic),
            last_outbound_message_id: message_id,
            last_inbound_message_id: None,
            last_sample: now.monotonic,
        };
        Ok((machine, frame))
    }

    /// The state the machine waits in, or `None` once terminal.
    #[must_use]
    pub fn waiting_state(&self) -> Option<WaitingState> {
        self.state
    }

    /// Feed one complete inbound payload, transport header
    /// excluded, received at `received_at`.
    ///
    /// The owned frame is wiped on every return path. Transport
    /// payloads `-404` and `-444` are classified before any TL
    /// check in every waiting state.
    ///
    /// # Errors
    /// The named [`HandshakeError`] of the first violated rule;
    /// every error is terminal and wipes temporary secrets.
    pub fn handle_input(
        &mut self,
        mut frame: BytesMut,
        received_at: ClockSample,
    ) -> Result<HandshakeStep, HandshakeError> {
        let result = self.handle_inner(&mut frame, received_at);
        frame.as_mut().zeroize();
        if result.is_err() {
            self.terminate();
        }
        result
    }

    fn handle_inner(
        &mut self,
        frame: &mut [u8],
        received_at: ClockSample,
    ) -> Result<HandshakeStep, HandshakeError> {
        let Some(state) = self.state else {
            return Err(ProtoError::Terminal.into());
        };
        if received_at.monotonic < self.last_sample {
            return Err(ProtoError::ClockWentBackwards.into());
        }
        self.last_sample = received_at.monotonic;
        // Classify first in every state: transport payloads, caps,
        // envelope, constructor, and inbound ordering are proven
        // before any body step runs.
        let inbound = classify_inbound(state, frame, self.last_inbound_message_id)?;
        let inbound_id = inbound.message_id;
        let step = match state {
            WaitingState::ResPq => self.on_res_pq(inbound.body, received_at)?,
            WaitingState::ServerDhParams => self.on_server_dh(frame, received_at)?,
            WaitingState::DhGen => self.on_dh_gen(frame, received_at)?,
        };
        self.last_inbound_message_id = Some(inbound_id);
        Ok(step)
    }

    fn on_res_pq(
        &mut self,
        body: &[u8],
        received_at: ClockSample,
    ) -> Result<HandshakeStep, HandshakeError> {
        let res_pq = parse_res_pq(body, &self.nonce)?;
        let (p, q) = factor_pq(res_pq.pq)?;
        let key = select_rsa_key(&self.keys, &res_pq.fingerprints)?.clone();
        let mut new_nonce = SecretArray::new([0u8; 32]);
        self.rng
            .try_fill(new_nonce.as_mut_slice())
            .map_err(|_| ProtoError::Entropy)?;
        let inner = build_p_q_inner_data_dc(
            res_pq.pq,
            p,
            q,
            &self.nonce,
            &res_pq.server_nonce,
            new_nonce.as_slice(),
            self.target,
        )?;
        let encrypted = rsa_pad(inner.as_slice(), &key, &mut self.rng)?;
        let message_id = next_message_id(received_at.unix, Some(self.last_outbound_message_id))?;
        let frame = build_req_dh_params(
            &self.nonce,
            &res_pq.server_nonce,
            p,
            q,
            key.fingerprint(),
            &encrypted,
            message_id,
        );
        self.server_nonce = res_pq.server_nonce;
        self.new_nonce = Some(new_nonce);
        self.state = Some(WaitingState::ServerDhParams);
        self.arm_timer(frame.clone(), message_id, received_at.monotonic);
        Ok(HandshakeStep::Send(frame))
    }

    fn on_server_dh(
        &mut self,
        frame: &mut [u8],
        received_at: ClockSample,
    ) -> Result<HandshakeStep, HandshakeError> {
        let Some(new_nonce) = self.new_nonce.take() else {
            return Err(ProtoError::Terminal.into());
        };
        let inner = parse_server_dh_params_ok(
            frame,
            &self.nonce,
            &self.server_nonce,
            new_nonce.as_slice(),
            &mut self.rng,
            &mut self.cache,
        )?;
        let mut completion = DhCompletion::new(
            self.target,
            self.nonce,
            self.server_nonce,
            new_nonce,
            inner,
            received_at.unix,
        )?;
        let message_id = next_message_id(received_at.unix, Some(self.last_outbound_message_id))?;
        let frame = completion.start(message_id, &mut self.rng)?;
        self.completion = Some(completion);
        self.state = Some(WaitingState::DhGen);
        self.arm_timer(frame.clone(), message_id, received_at.monotonic);
        Ok(HandshakeStep::Send(frame))
    }

    fn on_dh_gen(
        &mut self,
        frame: &[u8],
        received_at: ClockSample,
    ) -> Result<HandshakeStep, HandshakeError> {
        let Some(completion) = self.completion.as_mut() else {
            return Err(ProtoError::Terminal.into());
        };
        let next_id = next_message_id(received_at.unix, Some(self.last_outbound_message_id))?;
        match completion.handle_response(
            frame,
            self.last_inbound_message_id,
            received_at.unix,
            next_id,
            &mut self.rng,
        )? {
            DhGenStep::Send(frame) => {
                self.arm_timer(frame.clone(), next_id, received_at.monotonic);
                Ok(HandshakeStep::Send(frame))
            }
            DhGenStep::Done(material) => {
                self.state = None;
                self.completion = None;
                Ok(HandshakeStep::Done(material))
            }
        }
    }

    fn arm_timer(&mut self, frame: Bytes, message_id: i64, now: Instant) {
        self.timer = RetransmitTimer::new(frame, now);
        self.last_outbound_message_id = message_id;
    }

    /// Next retransmission deadline, or `None` once terminal.
    #[must_use]
    pub fn poll_timeout(&self) -> Option<Instant> {
        if self.state.is_none() {
            None
        } else {
            self.timer.poll_timeout()
        }
    }

    /// Handle a clock tick: before the deadline nothing is resent,
    /// at or after it the identical query frame is returned, and
    /// at ten minutes from the first send the attempt is terminal.
    ///
    /// # Errors
    /// [`ProtoError::ClockWentBackwards`],
    /// [`ProtoError::RetransmitWindowExpired`], or
    /// [`ProtoError::Terminal`] after a terminal outcome.
    pub fn handle_timeout(&mut self, now: ClockSample) -> Result<Option<Bytes>, HandshakeError> {
        if self.state.is_none() {
            return Err(ProtoError::Terminal.into());
        }
        if now.monotonic < self.last_sample {
            self.terminate();
            return Err(ProtoError::ClockWentBackwards.into());
        }
        self.last_sample = now.monotonic;
        match self.timer.handle_timeout(now.monotonic) {
            Ok(frame) => Ok(frame),
            Err(error) => {
                self.terminate();
                Err(error.into())
            }
        }
    }

    fn terminate(&mut self) {
        self.state = None;
        self.new_nonce = None;
        self.completion = None;
    }
}

impl<R: Entropy> fmt::Debug for AuthKeyHandshake<R> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AuthKeyHandshake")
            .field("target", &self.target)
            .field("state", &self.state)
            .field("keys", &self.keys.len())
            .finish_non_exhaustive()
    }
}

/// Build the unencrypted `req_DH_params` frame. `p` and `q` are
/// canonical TL `bytes` of their shortest big-endian form;
/// `encrypted_data` is the fixed 256-byte `RSA_PAD` output in long
/// form. The fingerprint is the trusted key's, as `i64`
/// little-endian exactly as it arrived in `resPQ`.
#[allow(clippy::many_single_char_names)] // p and q are the spec names
fn build_req_dh_params(
    nonce: &[u8; 16],
    server_nonce: &[u8; 16],
    p: u64,
    q: u64,
    fingerprint: i64,
    encrypted_data: &[u8; 256],
    message_id: i64,
) -> Bytes {
    let mut body = Vec::with_capacity(360);
    body.extend_from_slice(&REQ_DH_PARAMS.to_le_bytes());
    body.extend_from_slice(nonce);
    body.extend_from_slice(server_nonce);
    write_tl_u64(&mut body, p);
    write_tl_u64(&mut body, q);
    body.extend_from_slice(&fingerprint.to_le_bytes());
    body.extend_from_slice(&[254, 0, 1, 0]); // 256 as 3-byte LE length
    body.extend_from_slice(encrypted_data);
    let mut frame = Vec::with_capacity(20 + body.len());
    frame.extend_from_slice(&0i64.to_le_bytes());
    frame.extend_from_slice(&message_id.to_le_bytes());
    let body_len = i32::try_from(body.len()).unwrap_or(0);
    frame.extend_from_slice(&body_len.to_le_bytes());
    frame.extend_from_slice(&body);
    Bytes::from(frame)
}

/// Write a positive integer as canonical TL `bytes`: shortest
/// big-endian form, one length byte, zero padding to a multiple
/// of four.
fn write_tl_u64(body: &mut Vec<u8>, value: u64) {
    let bytes = value.to_be_bytes();
    let first = bytes.iter().position(|byte| *byte != 0).unwrap_or(7);
    let payload = &bytes[first..];
    body.push(u8::try_from(payload.len()).unwrap_or(0));
    body.extend_from_slice(payload);
    let padded = (1 + payload.len()).div_ceil(4) * 4;
    body.resize(body.len() + (padded - 1 - payload.len()), 0);
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use sha1::{Digest, Sha1};
    use sha2::Sha256;

    use super::*;
    use crate::encryption::{ige_decrypt, ige_encrypt};
    use crate::server_dh::derive_tmp_key_iv;
    use crate::{EntropyError, pow_mod_be};

    fn unhex(text: &str) -> Vec<u8> {
        (0..text.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&text[i..i + 2], 16).unwrap_or(0))
            .collect()
    }

    /// Deterministic test entropy: xorshift64* stream. Tests and
    /// the fuzz harness only; production entropy is a CSPRNG.
    struct TestEntropy {
        state: u64,
        fail: bool,
    }

    impl TestEntropy {
        fn new(seed: u64) -> Self {
            Self {
                state: seed | 1,
                fail: false,
            }
        }
    }

    impl Entropy for TestEntropy {
        fn try_fill(&mut self, buf: &mut [u8]) -> Result<(), EntropyError> {
            if self.fail {
                return Err(EntropyError);
            }
            for byte in buf.iter_mut() {
                let mut x = self.state;
                x ^= x >> 12;
                x ^= x << 25;
                x ^= x >> 27;
                self.state = x;
                *byte = u8::try_from(x.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 56).unwrap_or(0);
            }
            Ok(())
        }
    }

    /// Scripted entropy: exact bytes first, then the stream.
    struct ScriptEntropy {
        script: Vec<u8>,
        offset: usize,
        stream: TestEntropy,
    }

    impl Entropy for ScriptEntropy {
        fn try_fill(&mut self, buf: &mut [u8]) -> Result<(), EntropyError> {
            for byte in buf.iter_mut() {
                if self.offset < self.script.len() {
                    *byte = self.script[self.offset];
                    self.offset += 1;
                } else {
                    self.stream.try_fill(std::slice::from_mut(byte))?;
                }
            }
            Ok(())
        }
    }

    // Test-only RSA keypair generated for this fake server. It is
    // not a production key and must never be used as one.
    const TEST_RSA_N: &str = concat!(
        "a6ac42cc7495c21e0277a26bce22c911085f5d330a3cd5f3db362da9ff2b1f59f0",
        "a043aafa07631caf0b6bccadacd5f509a3b6a146ed3e5f7e51dbe060c5f3d20e3",
        "bd7aeca65b339caf1052086651f42b9fd38afc99423790eac18567968b156c6ce",
        "eb0a9bb1fe6cc344fbef8a1034418498e9e5c4e280e7afb6b06c53602a8d9aed6",
        "01249ad000c265843e75a089417050e96b08ee34fd9f5fd031a86aa643b482a01",
        "e4235ff448bf0dbecf611d7fd31dda2c2f6d4e193ce90bcdd7372f092422d9024",
        "f45c990f115f6c7eb72e3d0c0ef7043c2f925b0740e3ac90f7c5ec55728cc781f",
        "c48089aa6089c4226fad0444640ff84c659f7b4b1f3a1a891d28356f"
    );
    const TEST_RSA_D: &str = concat!(
        "0d960ccb3a14fbb752da7f536156103a180ac9ffe9ed8e952babcd6a1b8cdf7d3",
        "1dcfbd7193d76949fd22daddd59b18676b6dbcc115f850e3caf9ddd90408d40f4",
        "a71276ed89aa63e373e51d431c9ac13cd99ed5797834075f57a3939249a341b5b",
        "ffd2f26af8a2941d0ed911799d2e0a501dff864faffa8a322a05bf17f4273446b",
        "7860b3ce75d477c65379539cafeb5be7e2099288e4cf8fd34002d06f7090a8968",
        "01b223c21d0dfe97c1e9424e58ae91bf3dc698fb0885d1467643321c631828684",
        "63aa15f234f3fff93a7b8af52b9fc770059163ee61a4374c890abf68f7a803aa2",
        "064ccd364b8ea1ccf3e43a04ea2da792d1e26fb9fd54d22c36ae1a2f9"
    );
    // Safe dh_prime published in the official security guidelines
    // (read 2026-12-30), g = 3.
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
    const PQ: u64 = 3_358_800_871_349_344_843;
    const P: u64 = 1_786_331_737;
    const Q: u64 = 1_880_278_339;
    const UNIX_SECS: u64 = 1_783_001_185;

    fn test_key() -> RsaPublicKey {
        let modulus: [u8; 256] = unhex(TEST_RSA_N).try_into().unwrap_or([0; 256]);
        RsaPublicKey::new(modulus, &[0x01, 0x00, 0x01]).unwrap_or_else(|_| {
            // The fixture key is valid; keep tests unwrap-free.
            std::process::abort()
        })
    }

    fn target() -> DcTarget {
        DcTarget::new(2, false, false).unwrap_or_else(|_| std::process::abort())
    }

    fn sample(now: Instant, unix_secs: u64) -> ClockSample {
        ClockSample {
            monotonic: now,
            unix: Duration::new(unix_secs, 123_456_000),
        }
    }

    fn envelope(body: &[u8], message_id: i64) -> BytesMut {
        let mut frame = Vec::with_capacity(20 + body.len());
        frame.extend_from_slice(&0i64.to_le_bytes());
        frame.extend_from_slice(&message_id.to_le_bytes());
        frame.extend_from_slice(&i32::try_from(body.len()).unwrap_or(0).to_le_bytes());
        frame.extend_from_slice(body);
        BytesMut::from(frame.as_slice())
    }

    fn read_tl_bytes(data: &[u8], offset: usize) -> (Vec<u8>, usize) {
        if data[offset] == 254 {
            let len = usize::from(data[offset + 1])
                | usize::from(data[offset + 2]) << 8
                | usize::from(data[offset + 3]) << 16;
            let start = offset + 4;
            let padded = (4 + len).div_ceil(4) * 4;
            (data[start..start + len].to_vec(), offset + padded)
        } else {
            let len = usize::from(data[offset]);
            let start = offset + 1;
            let padded = (1 + len).div_ceil(4) * 4;
            (data[start..start + len].to_vec(), offset + padded)
        }
    }

    fn write_tl_bytes(body: &mut Vec<u8>, data: &[u8]) {
        if data.len() >= 254 {
            body.push(254);
            body.extend_from_slice(&u32::try_from(data.len()).unwrap_or(0).to_le_bytes()[..3]);
        } else {
            body.push(u8::try_from(data.len()).unwrap_or(0));
        }
        body.extend_from_slice(data);
        let padded = body.len().div_ceil(4) * 4;
        body.resize(padded, 0);
    }

    /// In-memory fake server built from the specification only:
    /// it decrypts `RSA_PAD` with the test private exponent,
    /// verifies `p_q_inner_data_dc`, answers with the published
    /// safe `dh_prime`, and computes the same `auth_key` from
    /// `g_b` and its own exponent `a`.
    struct FakeServer {
        nonce: [u8; 16],
        server_nonce: [u8; 16],
        new_nonce: [u8; 32],
        auth_key: [u8; 256],
        next_id: i64,
    }

    impl FakeServer {
        fn new() -> Self {
            Self {
                nonce: [0; 16],
                server_nonce: [0x22; 16],
                new_nonce: [0; 32],
                auth_key: [0; 256],
                next_id: (i64::try_from(UNIX_SECS).unwrap_or(0) << 32) | 1,
            }
        }

        fn id(&mut self) -> i64 {
            let id = self.next_id;
            self.next_id += 4;
            id
        }

        fn res_pq(&mut self, req_frame: &[u8]) -> BytesMut {
            self.nonce.copy_from_slice(&req_frame[24..40]);
            let mut body = Vec::new();
            body.extend_from_slice(&0x0516_2463u32.to_le_bytes());
            body.extend_from_slice(&self.nonce);
            body.extend_from_slice(&self.server_nonce);
            write_tl_bytes(&mut body, &PQ.to_be_bytes());
            body.extend_from_slice(&0x1cb5_c415u32.to_le_bytes());
            body.extend_from_slice(&1i32.to_le_bytes());
            body.extend_from_slice(&test_key().fingerprint().to_le_bytes());
            envelope(&body, self.id())
        }

        fn server_dh_params(&mut self, req_frame: &[u8]) -> BytesMut {
            // Parse req_DH_params and decrypt RSA_PAD end to end.
            assert_eq!(&req_frame[20..24], &REQ_DH_PARAMS.to_le_bytes());
            assert_eq!(&req_frame[24..40], &self.nonce);
            assert_eq!(&req_frame[40..56], &self.server_nonce);
            let (first_factor, offset) = read_tl_bytes(req_frame, 56);
            let (second_factor, offset) = read_tl_bytes(req_frame, offset);
            assert_eq!(first_factor, P.to_be_bytes()[4..].to_vec());
            assert_eq!(second_factor, Q.to_be_bytes()[4..].to_vec());
            let fingerprint =
                i64::from_le_bytes(req_frame[offset..offset + 8].try_into().unwrap_or([0; 8]));
            assert_eq!(fingerprint, test_key().fingerprint());
            let (encrypted, end) = read_tl_bytes(req_frame, offset + 8);
            assert_eq!(end, req_frame.len());
            assert_eq!(encrypted.len(), 256);
            let modulus = unhex(TEST_RSA_N);
            let exponent = unhex(TEST_RSA_D);
            let mut candidate = [0u8; 256];
            assert!(pow_mod_be(&encrypted, &exponent, &modulus, &mut candidate).is_ok());
            let mask = Sha256::digest(&candidate[32..]);
            let mut temp_key = [0u8; 32];
            for i in 0..32 {
                temp_key[i] = candidate[i] ^ mask[i];
            }
            let mut block = candidate[32..].to_vec();
            ige_decrypt(&temp_key, &[0u8; 32], &mut block);
            let mut hasher = Sha256::new();
            hasher.update(temp_key);
            hasher.update(&block[..192]);
            assert_eq!(&block[192..], hasher.finalize().as_slice());
            let mut padded = block[..192].to_vec();
            padded.reverse();
            // p_q_inner_data_dc: ctor, pq, p, q, nonces, dc.
            assert_eq!(&padded[0..4], &0xa9f5_5f95u32.to_le_bytes());
            let (psecond_factor, offset) = read_tl_bytes(&padded, 4);
            assert_eq!(psecond_factor, PQ.to_be_bytes().to_vec());
            let (_, offset) = read_tl_bytes(&padded, offset);
            let (_, offset) = read_tl_bytes(&padded, offset);
            assert_eq!(&padded[offset..offset + 16], &self.nonce);
            assert_eq!(&padded[offset + 16..offset + 32], &self.server_nonce);
            self.new_nonce
                .copy_from_slice(&padded[offset + 32..offset + 64]);
            let dc = i32::from_le_bytes(
                padded[offset + 64..offset + 68]
                    .try_into()
                    .unwrap_or([0; 4]),
            );
            assert_eq!(dc, target().encoded_dc_id());

            // Answer with g = 3 and the published safe prime.
            let dh_prime = unhex(DH_PRIME_HEX);
            let a = [0x3cu8; 32];
            let mut g_a = [0u8; 256];
            assert!(pow_mod_be(&[3], &a, &dh_prime, &mut g_a).is_ok());
            let mut inner = Vec::new();
            inner.extend_from_slice(&0xb589_0dbau32.to_le_bytes());
            inner.extend_from_slice(&self.nonce);
            inner.extend_from_slice(&self.server_nonce);
            inner.extend_from_slice(&3i32.to_le_bytes());
            write_tl_bytes(&mut inner, &dh_prime);
            let first = g_a.iter().position(|byte| *byte != 0).unwrap_or(255);
            write_tl_bytes(&mut inner, &g_a[first..]);
            inner.extend_from_slice(&i32::try_from(UNIX_SECS).unwrap_or(0).to_le_bytes());
            let mut plain = Sha1::digest(&inner).to_vec();
            plain.extend_from_slice(&inner);
            let padded_len = plain.len().div_ceil(16) * 16;
            plain.resize(padded_len, 0xab);
            let (key, iv) = derive_tmp_key_iv(&self.new_nonce, &self.server_nonce);
            ige_encrypt(&key, &iv, &mut plain);
            let mut body = Vec::new();
            body.extend_from_slice(&0xd0e8_075cu32.to_le_bytes());
            body.extend_from_slice(&self.nonce);
            body.extend_from_slice(&self.server_nonce);
            write_tl_bytes(&mut body, &plain);
            envelope(&body, self.id())
        }

        fn dh_gen(&mut self, set_frame: &[u8], kind: u8) -> BytesMut {
            // Decrypt client_DH_inner_data, compute auth_key.
            let (encrypted, _) = read_tl_bytes(set_frame, 56);
            let (key, iv) = derive_tmp_key_iv(&self.new_nonce, &self.server_nonce);
            let mut plain = encrypted;
            ige_decrypt(&key, &iv, &mut plain);
            let inner = &plain[20..];
            assert_eq!(&inner[0..4], &0x6643_b654u32.to_le_bytes());
            assert_eq!(&inner[4..20], &self.nonce);
            assert_eq!(&inner[20..36], &self.server_nonce);
            let (g_b, _) = read_tl_bytes(inner, 44);
            let dh_prime = unhex(DH_PRIME_HEX);
            let a = [0x3cu8; 32];
            assert!(pow_mod_be(&g_b, &a, &dh_prime, &mut self.auth_key).is_ok());
            let aux = &Sha1::digest(self.auth_key)[..8];
            let mut hasher = Sha1::new();
            hasher.update(self.new_nonce);
            hasher.update([kind]);
            hasher.update(aux);
            let hash = hasher.finalize();
            let constructor = match kind {
                1 => 0x3bcb_f734u32,
                2 => 0x46dc_1fb9,
                _ => 0xa69d_ae02,
            };
            let mut body = Vec::new();
            body.extend_from_slice(&constructor.to_le_bytes());
            body.extend_from_slice(&self.nonce);
            body.extend_from_slice(&self.server_nonce);
            body.extend_from_slice(&hash[4..20]);
            envelope(&body, self.id())
        }
    }

    fn start_machine(now: Instant) -> (AuthKeyHandshake<TestEntropy>, Bytes, FakeServer) {
        let (machine, frame) = AuthKeyHandshake::new(
            target(),
            &[test_key()],
            TestEntropy::new(0x0210_2026),
            sample(now, UNIX_SECS),
        )
        .unwrap_or_else(|_| std::process::abort());
        (machine, frame, FakeServer::new())
    }

    fn expect_send(step: Result<HandshakeStep, HandshakeError>) -> Bytes {
        match step {
            Ok(HandshakeStep::Send(frame)) => frame,
            _ => std::process::abort(),
        }
    }

    #[test]
    fn official_sample_first_frame_byte_for_byte() {
        // Official samples-auth_key example (read 2026-12-30):
        // scripted nonce and clock reproduce the published
        // req_pq_multi frame exactly.
        let entropy = ScriptEntropy {
            script: unhex("51A1143FC7A3666BE4BE54D6890A02DC"),
            offset: 0,
            stream: TestEntropy::new(1),
        };
        let unix = Duration::new(0x6a46_7061, 0x0004_f478);
        let (_machine, frame) = AuthKeyHandshake::new(
            target(),
            &[test_key()],
            entropy,
            ClockSample {
                monotonic: Instant::now(),
                unix,
            },
        )
        .unwrap_or_else(|_| std::process::abort());
        assert_eq!(
            frame.to_vec(),
            unhex(concat!(
                "0000000000000000",
                "78F404006170466A",
                "14000000",
                "F18E7EBE",
                "51A1143FC7A3666BE4BE54D6890A02DC"
            ))
        );
    }

    #[test]
    fn fake_server_full_handshake() {
        let now = Instant::now();
        let (mut machine, frame, mut server) = start_machine(now);
        assert_eq!(machine.waiting_state(), Some(WaitingState::ResPq));
        let frame =
            expect_send(machine.handle_input(server.res_pq(&frame), sample(now, UNIX_SECS)));
        assert_eq!(machine.waiting_state(), Some(WaitingState::ServerDhParams));
        let frame = expect_send(
            machine.handle_input(server.server_dh_params(&frame), sample(now, UNIX_SECS)),
        );
        assert_eq!(machine.waiting_state(), Some(WaitingState::DhGen));
        let step = machine.handle_input(server.dh_gen(&frame, 1), sample(now, UNIX_SECS));
        match step {
            Ok(HandshakeStep::Done(material)) => {
                assert_eq!(material.auth_key(), &server.auth_key);
                assert_eq!(material.target(), target());
                assert_eq!(material.server_time_offset_seconds(), 0);
                let mut salt = [0u8; 8];
                for i in 0..8 {
                    salt[i] = server.new_nonce[i] ^ server.server_nonce[i];
                }
                assert_eq!(material.server_salt(), i64::from_le_bytes(salt));
            }
            _ => std::process::abort(),
        }
        assert_eq!(machine.waiting_state(), None);
        assert_eq!(machine.poll_timeout(), None);
        // Terminal: further input is a named error.
        assert_eq!(
            machine
                .handle_input(BytesMut::from(&[0u8; 4][..]), sample(now, UNIX_SECS))
                .err(),
            Some(HandshakeError::Proto(ProtoError::Terminal))
        );
    }

    #[test]
    fn fake_server_retry_then_ok_and_fail() {
        let now = Instant::now();
        let (mut machine, frame, mut server) = start_machine(now);
        let frame =
            expect_send(machine.handle_input(server.res_pq(&frame), sample(now, UNIX_SECS)));
        let frame = expect_send(
            machine.handle_input(server.server_dh_params(&frame), sample(now, UNIX_SECS)),
        );
        let retry_frame =
            expect_send(machine.handle_input(server.dh_gen(&frame, 2), sample(now, UNIX_SECS)));
        assert_ne!(retry_frame, frame);
        let step = machine.handle_input(server.dh_gen(&retry_frame, 1), sample(now, UNIX_SECS));
        match step {
            Ok(HandshakeStep::Done(material)) => {
                assert_eq!(material.auth_key(), &server.auth_key);
            }
            _ => std::process::abort(),
        }

        // Verified dh_gen_fail is a named terminal error.
        let (mut machine, frame, mut server) = start_machine(now);
        let frame =
            expect_send(machine.handle_input(server.res_pq(&frame), sample(now, UNIX_SECS)));
        let frame = expect_send(
            machine.handle_input(server.server_dh_params(&frame), sample(now, UNIX_SECS)),
        );
        assert_eq!(
            machine
                .handle_input(server.dh_gen(&frame, 3), sample(now, UNIX_SECS))
                .err(),
            Some(HandshakeError::DhGen(DhGenError::DhGenFailed))
        );
        assert_eq!(machine.waiting_state(), None);
    }

    #[test]
    fn transport_payloads_in_every_waiting_state() {
        let now = Instant::now();
        for (payload, expected) in [
            (-404i32, ProtoError::HandshakeRejected404),
            (-444i32, ProtoError::InvalidDcTarget444),
        ] {
            // ResPq state.
            let (mut machine, _frame, _server) = start_machine(now);
            assert_eq!(
                machine
                    .handle_input(
                        BytesMut::from(&payload.to_le_bytes()[..]),
                        sample(now, UNIX_SECS)
                    )
                    .err(),
                Some(HandshakeError::Proto(expected))
            );
            // ServerDhParams state.
            let (mut machine, frame, mut server) = start_machine(now);
            let _ =
                expect_send(machine.handle_input(server.res_pq(&frame), sample(now, UNIX_SECS)));
            assert_eq!(
                machine
                    .handle_input(
                        BytesMut::from(&payload.to_le_bytes()[..]),
                        sample(now, UNIX_SECS)
                    )
                    .err(),
                Some(HandshakeError::Proto(expected))
            );
            // DhGen state.
            let (mut machine, frame, mut server) = start_machine(now);
            let frame =
                expect_send(machine.handle_input(server.res_pq(&frame), sample(now, UNIX_SECS)));
            let _ = expect_send(
                machine.handle_input(server.server_dh_params(&frame), sample(now, UNIX_SECS)),
            );
            assert_eq!(
                machine
                    .handle_input(
                        BytesMut::from(&payload.to_le_bytes()[..]),
                        sample(now, UNIX_SECS)
                    )
                    .err(),
                Some(HandshakeError::Proto(expected))
            );
            assert_eq!(machine.waiting_state(), None);
        }
    }

    #[test]
    fn malformed_inputs_are_terminal_without_panic() {
        let now = Instant::now();
        // Truncated, empty, oversized, and garbage inputs.
        for input in [
            Vec::new(),
            vec![0u8; 3],
            vec![0xffu8; 1025],
            vec![0xaau8; 64],
            (-429i32).to_le_bytes().to_vec(),
        ] {
            let (mut machine, _frame, _server) = start_machine(now);
            assert!(
                machine
                    .handle_input(BytesMut::from(input.as_slice()), sample(now, UNIX_SECS))
                    .is_err()
            );
            assert_eq!(machine.waiting_state(), None);
        }
        // Out-of-order constructor: dh_gen_ok while waiting resPQ.
        let (mut machine, _frame, mut server) = start_machine(now);
        let mut body = Vec::new();
        body.extend_from_slice(&0x3bcb_f734u32.to_le_bytes());
        body.extend_from_slice(&[0u8; 48]);
        let frame = envelope(&body, server.id());
        assert_eq!(
            machine.handle_input(frame, sample(now, UNIX_SECS)).err(),
            Some(HandshakeError::Proto(ProtoError::UnexpectedConstructor))
        );
    }

    #[test]
    fn retransmit_identical_then_window_expires() {
        let now = Instant::now();
        let (mut machine, frame, _server) = start_machine(now);
        assert_eq!(
            machine.handle_timeout(sample(now + Duration::from_secs(29), UNIX_SECS)),
            Ok(None)
        );
        assert_eq!(
            machine.handle_timeout(sample(now + Duration::from_secs(30), UNIX_SECS)),
            Ok(Some(frame.clone()))
        );
        assert_eq!(
            machine.handle_timeout(sample(now + Duration::from_secs(600), UNIX_SECS)),
            Err(HandshakeError::Proto(ProtoError::RetransmitWindowExpired))
        );
        assert_eq!(machine.waiting_state(), None);
        assert_eq!(
            machine.handle_timeout(sample(now + Duration::from_secs(601), UNIX_SECS)),
            Err(HandshakeError::Proto(ProtoError::Terminal))
        );
    }

    #[test]
    fn clock_backwards_and_entropy_failure_are_named() {
        let now = Instant::now();
        let (mut machine, _frame, _server) = start_machine(now + Duration::from_secs(10));
        assert_eq!(
            machine
                .handle_input(BytesMut::from(&[0u8; 4][..]), sample(now, UNIX_SECS))
                .err(),
            Some(HandshakeError::Proto(ProtoError::ClockWentBackwards))
        );
        let mut entropy = TestEntropy::new(3);
        entropy.fail = true;
        assert_eq!(
            AuthKeyHandshake::new(target(), &[test_key()], entropy, sample(now, UNIX_SECS))
                .map(|_| ())
                .err(),
            Some(HandshakeError::Proto(ProtoError::Entropy))
        );
        assert_eq!(
            AuthKeyHandshake::new(target(), &[], TestEntropy::new(3), sample(now, UNIX_SECS))
                .map(|_| ())
                .err(),
            Some(HandshakeError::Proto(ProtoError::InvalidServerKeys))
        );
    }
}
