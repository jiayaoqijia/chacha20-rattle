// Copyright 2026 The chacha20-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times the ciphers. This file also compiles against the Rust crate `chacha20`, with which it compares: see README.md.

use crate::api::*;
use std::hint::black_box;
use std::time::Instant;

fn line(name: &str, best: u64, rounds: u64) {
    let hundredths = best * 100 / rounds;
    println!("{:<34} {:>8}.{:02} ns", name, hundredths / 100, hundredths % 100);
}

// The best of 9 runs of `rounds` calls.
macro_rules! time {
    ($name:expr, $rounds:expr, $body:expr) => {{
        let rounds: u64 = $rounds;
        let mut best = u64::MAX;
        for _ in 0..9 {
            let start = Instant::now();
            for _ in 0..rounds {
                $body;
            }
            best = best.min(start.elapsed().as_nanos() as u64);
        }
        line($name, best, rounds);
    }};
}

pub fn all() {
    let key = black_box([7u8; 32]);
    let nonce = black_box([9u8; 12]);
    let long = black_box([5u8; 24]);
    let mut data = vec![1u8; 16384];

    println!("ChaCha20, one text in place");
    for (name, len, rounds) in [
        ("  16 bytes", 16, 200_000),
        ("  64 bytes", 64, 200_000),
        ("  256 bytes", 256, 100_000),
        ("  1024 bytes", 1024, 50_000),
        ("  1500 bytes", 1500, 50_000),
        ("  16384 bytes", 16384, 4_000),
    ] {
        time!(name, rounds, {
            let mut cipher = ChaCha20::new(&key.into(), &nonce.into());
            cipher.apply_keystream(black_box(&mut data[..len]));
        });
    }
    println!("the others, 16384 bytes");
    time!("  ChaCha12", 4_000, {
        let mut cipher = ChaCha12::new(&key.into(), &nonce.into());
        cipher.apply_keystream(black_box(&mut data[..]));
    });
    time!("  ChaCha8", 4_000, {
        let mut cipher = ChaCha8::new(&key.into(), &nonce.into());
        cipher.apply_keystream(black_box(&mut data[..]));
    });
    time!("XChaCha20, 64 bytes", 200_000, {
        let mut cipher = XChaCha20::new(&key.into(), &long.into());
        cipher.apply_keystream(black_box(&mut data[..64]));
    });
    let mut cipher = ChaCha20::new(&key.into(), &nonce.into());
    time!("pieces of 13 bytes, each", 1_000_000, {
        cipher.apply_keystream(black_box(&mut data[..13]));
    });
    time!("seek, and then 100 bytes", 200_000, {
        cipher.seek(black_box(123_456u64));
        cipher.apply_keystream(black_box(&mut data[..100]));
    });
    black_box(&data);
}
