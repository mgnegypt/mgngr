//! Corpus regression for the `handle_input` fuzz target (task
//! 026), runnable on stable inside `cargo test`.
//!
//! Mirrors the dispatch in
//! `crates/mgngr-proto/fuzz/fuzz_targets/handle_input.rs` over the
//! committed seeds; keep the two in sync. Seed names encode the
//! expectation: `valid_*` must decrypt, `invalid_*` must be
//! rejected, anything else must merely not panic. Task 025 will
//! rewire both to `Proto::handle_input`; the phase 2 gate is not
//! passed by this test.
#![allow(clippy::unwrap_used)]

use bytes::BytesMut;
use mgngr_proto::encryption::{Direction, FrameCipher, PlaintextHeader};

const SESSION: i64 = -123_456_789;
const NOW: i64 = 1_700_000_000;
const SEEDS: &str = include_str!("../fuzz/corpus/handle_input/seeds.hex");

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

fn padding_len(body_len: usize) -> usize {
    let base = 32 + body_len + 12;
    let rem = base % 16;
    if rem == 0 { 12 } else { 12 + (16 - rem) }
}

fn valid_frame(cipher: &FrameCipher, msg_id: i64, body: &[u8]) -> BytesMut {
    let padding = vec![0x77u8; padding_len(body.len())];
    cipher
        .encrypt_with_padding(Direction::ServerToClient, header(msg_id), body, &padding)
        .unwrap()
}

fn unhex(text: &str) -> Vec<u8> {
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&text[i..i + 2], 16).unwrap())
        .collect()
}

/// Run one seed through the harness dispatch; returns whether
/// decryption succeeded.
fn run_seed(data: &[u8]) -> bool {
    let (mode, rest) = data.split_first().unwrap();
    let mut cipher = FrameCipher::new(test_key(), SESSION).unwrap();
    match mode % 4 {
        0 => {
            let mut frame = BytesMut::from(rest);
            cipher
                .decrypt(Direction::ServerToClient, Some(NOW), &mut frame)
                .is_ok()
        }
        1 => {
            let body = &rest[..rest.len() / 4 * 4];
            let mut frame = valid_frame(&cipher, (NOW << 32) | 1, body);
            match cipher.decrypt(Direction::ServerToClient, Some(NOW), &mut frame) {
                Ok(decrypted) => {
                    assert_eq!(&decrypted.body[..], body);
                    true
                }
                Err(_) => false,
            }
        }
        2 => {
            let body: Vec<u8> = rest.iter().take(256).copied().collect();
            let body = &body[..body.len() / 4 * 4];
            let mut frame = valid_frame(&cipher, (NOW << 32) | 1, body);
            for (i, byte) in rest.iter().enumerate().take(32) {
                let pos = usize::from(*byte) % frame.len();
                frame[pos] ^= u8::try_from(i + 1).unwrap();
            }
            cipher
                .decrypt(Direction::ServerToClient, Some(NOW), &mut frame)
                .is_ok()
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
            let mut frame = cipher
                .encrypt_with_padding(Direction::ServerToClient, bad_header, &body, &padding)
                .unwrap();
            cipher
                .decrypt(Direction::ServerToClient, Some(NOW), &mut frame)
                .is_ok()
        }
    }
}

#[test]
fn handle_input_corpus_seeds() {
    let mut count = 0;
    for line in SEEDS.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (name, hex) = line.split_once(' ').unwrap();
        let data = unhex(hex.trim());
        let ok = run_seed(&data);
        if name.starts_with("valid_") {
            assert!(ok, "seed {name} must decrypt");
        } else if name.starts_with("invalid_") {
            assert!(!ok, "seed {name} must be rejected");
        }
        count += 1;
    }
    assert_eq!(count, 17, "seed count changed; update the evidence");
}
