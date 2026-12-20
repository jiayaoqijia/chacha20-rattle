// Copyright 2026 The chacha20-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// What the ciphers do for one line of the test file. tests/oracle compiles this file too, against the Rust crate, so
// both programs make the same calls.

use crate::api::*;
use crate::bytes::{Digest, Random, bytes, cuts};

/// The first position with no byte of the key stream
const LIMIT: u64 = 64 * 0xffff_ffff;

fn key_of(random: &mut Random) -> [u8; 32] {
    let mut key = [0u8; 32];
    for i in 0..32 {
        key[i] = random.next() as u8;
    }
    key
}

fn nonce_of(random: &mut Random) -> [u8; 24] {
    let mut nonce = [0u8; 24];
    for i in 0..24 {
        nonce[i] = random.next() as u8;
    }
    nonce
}

macro_rules! run {
    ($cipher:expr, $kind:expr, $pattern:expr, $seed:expr, $len:expr) => {{
        let mut cipher = $cipher;
        let mut random = Random { state: $seed ^ 0x3141592653589793 };
        let mut data = bytes($pattern, $seed, $len);
        let mut digest = Digest::new();
        let mut from = 0;
        if $kind == b'x' {
            cipher.seek(LIMIT - random.next() % ($len as u64 * 2 + 1));
        }
        for &to in &cuts($seed, $len) {
            let piece = &mut data[from..to];
            match $kind {
                b'e' => cipher.apply_keystream(piece),
                b's' => {
                    cipher.seek(random.next() % (LIMIT - $len as u64 + 1));
                    let position: u64 = cipher.current_pos();
                    let mut other = $cipher;
                    other.seek(position);
                    cipher.apply_keystream(piece);
                    let mut again = [7u8; 100];
                    other.apply_keystream(&mut again);
                    digest.bytes(&again);
                }
                b'w' => {
                    if random.next() % 2 == 0 {
                        cipher.write_keystream(piece);
                    } else {
                        cipher.apply_keystream(piece);
                    }
                }
                _ => {
                    digest.number(cipher.check_remaining(to - from).is_ok() as u64);
                    digest.number(cipher.try_apply_keystream(piece).is_ok() as u64);
                    digest.number(cipher.try_write_keystream(piece).is_ok() as u64);
                    let next = LIMIT + 300 - random.next() % ($len as u64 + 600);
                    digest.number(cipher.try_seek(next).is_ok() as u64);
                }
            }
            let position: u64 = cipher.current_pos();
            digest.number(position);
            from = to;
        }
        digest.bytes(&data);
        digest.finish()
    }};
}

/// One number for each of ChaCha8, ChaCha12, ChaCha20, XChaCha8, XChaCha12 and XChaCha20.
pub fn digests(kind: u8, key_seed: u64, pattern: u64, seed: u64, len: usize) -> [u64; 6] {
    let mut random = Random { state: key_seed };
    let key = key_of(&mut random);
    let long = nonce_of(&mut random);
    let mut short = [0u8; 12];
    short.copy_from_slice(&long[..12]);
    if kind == b'h' {
        let mut input = [0u8; 16];
        input.copy_from_slice(&long[8..]);
        let of8: [u8; 32] = hchacha::<R8>(&key.into(), &input.into()).into();
        let of12: [u8; 32] = hchacha::<R12>(&key.into(), &input.into()).into();
        let of20: [u8; 32] = hchacha::<R20>(&key.into(), &input.into()).into();
        let mut out = [0u64; 6];
        for i in 0..8 {
            out[0] |= (of8[i] as u64) << (8 * i);
            out[1] |= (of8[24 + i] as u64) << (8 * i);
            out[2] |= (of12[i] as u64) << (8 * i);
            out[3] |= (of12[24 + i] as u64) << (8 * i);
            out[4] |= (of20[8 + i] as u64) << (8 * i);
            out[5] |= (of20[16 + i] as u64) << (8 * i);
        }
        return out;
    }
    [
        run!(ChaCha8::new(&key.into(), &short.into()), kind, pattern, seed, len),
        run!(ChaCha12::new(&key.into(), &short.into()), kind, pattern, seed, len),
        run!(ChaCha20::new(&key.into(), &short.into()), kind, pattern, seed, len),
        run!(XChaCha8::new(&key.into(), &long.into()), kind, pattern, seed, len),
        run!(XChaCha12::new(&key.into(), &long.into()), kind, pattern, seed, len),
        run!(XChaCha20::new(&key.into(), &long.into()), kind, pattern, seed, len),
    ]
}
