//! Fuzz target for inbound encrypted frames (task 026).
//!
//! The task 025 `Proto::handle_input` machine does not exist on
//! main yet (tasks 024-025 are still open), so this target drives
//! the inbound entry that does exist: `FrameCipher::decrypt` for
//! server-to-client frames, with the full reception checks of
//! `docs/research/005.md`. When task 025 lands, this harness is
//! rewired to `Proto::handle_input` and keeps the same corpus;
//! until then the phase 2 gate is not passed and no service
//! message behaviour is claimed fuzzed.
//!
//! Input format: first byte selects the mode, the rest is data.
//! Mode 0: raw frame bytes, decrypted as-is. Mode 1: body bytes
//! wrapped in a valid frame first, so decryption must succeed and
//! return the body unchanged. Mode 2: a valid frame with input
//! bytes flipped at input-derived positions. Mode 3: a frame with
//! a valid `msg_key` but a header violation (wrong session, even
//! `msg_id`, or `msg_id` outside the time window), which must be
//! rejected. The stable corpus regression test in
//! `crates/mgngr-proto/tests/handle_input_corpus.rs` mirrors this
//! dispatch over the committed seeds; keep the two in sync.
#![no_main]

use bytes::BytesMut;
use libfuzzer_sys::fuzz_target;
use mgngr_proto::encryption::{Direction, FrameCipher, PlaintextHeader};

const SESSION: i64 = -123_456_789;
const NOW: i64 = 1_700_000_000;
/// Harness input cap: keeps executions fast while covering the
/// structural checks; the 16 MiB frame cap itself is unit-tested.
const MAX_INPUT_LEN: usize = 16 * 1024;

fn test_key() -> [u8; 256] {
    let mut key = [0u8; 256];
    for (i, byte) in key.iter_mut().enumerate() {
        *byte = u8::try_from((i * 7 + 3) % 256).unwrap_or(0);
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

/// Padding length in `12..=1024` making the plaintext a multiple
/// of 16 for this body length.
fn padding_len(body_len: usize) -> usize {
    let base = 32 + body_len + 12;
    let rem = base % 16;
    if rem == 0 { 12 } else { 12 + (16 - rem) }
}

fn valid_frame(cipher: &FrameCipher, msg_id: i64, body: &[u8]) -> Option<BytesMut> {
    let padding = vec![0x77u8; padding_len(body.len())];
    cipher
        .encrypt_with_padding(Direction::ServerToClient, header(msg_id), body, &padding)
        .ok()
}

fuzz_target!(|data: &[u8]| {
    if data.len() > MAX_INPUT_LEN {
        return;
    }
    let Some((mode, rest)) = data.split_first() else {
        return;
    };
    let Ok(mut cipher) = FrameCipher::new(test_key(), SESSION) else {
        return;
    };
    match mode % 4 {
        0 => {
            let mut frame = BytesMut::from(rest);
            let _ = cipher.decrypt(Direction::ServerToClient, Some(NOW), &mut frame);
        }
        1 => {
            // Body must be a multiple of 4 for the header length
            // check; truncate the tail rather than reject.
            let body = &rest[..rest.len() / 4 * 4];
            let Some(mut frame) = valid_frame(&cipher, (NOW << 32) | 1, body) else {
                return;
            };
            let decrypted = cipher
                .decrypt(Direction::ServerToClient, Some(NOW), &mut frame)
                .expect("valid frame must decrypt");
            assert_eq!(&decrypted.body[..], body);
        }
        2 => {
            let body: Vec<u8> = rest.iter().take(256).copied().collect();
            let body = &body[..body.len() / 4 * 4];
            let Some(mut frame) = valid_frame(&cipher, (NOW << 32) | 1, body) else {
                return;
            };
            for (i, byte) in rest.iter().enumerate().take(32) {
                let pos = usize::from(*byte) % frame.len();
                frame[pos] ^= u8::try_from(i + 1).unwrap_or(1);
            }
            let _ = cipher.decrypt(Direction::ServerToClient, Some(NOW), &mut frame);
        }
        _ => {
            let body = [1u8, 2, 3, 4];
            let mut bad_header = header((NOW << 32) | 1);
            match rest.first().copied().unwrap_or(0) % 3 {
                0 => bad_header.session_id = SESSION + 1,
                1 => bad_header.msg_id = NOW << 32,
                _ => bad_header.msg_id = ((NOW - 301) << 32) | 1,
            }
            let padding = vec![0x77u8; padding_len(body.len())];
            let Ok(mut frame) = cipher.encrypt_with_padding(
                Direction::ServerToClient,
                bad_header,
                &body,
                &padding,
            ) else {
                return;
            };
            assert!(
                cipher
                    .decrypt(Direction::ServerToClient, Some(NOW), &mut frame)
                    .is_err(),
                "header violation must be rejected"
            );
        }
    }
});
