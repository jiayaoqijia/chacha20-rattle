// Copyright 2026 The chacha20-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with what the Rust crate `chacha20` 0.10.2 gives.
//!
//! A line is `KIND KEY PATTERN SEED LENGTH` and then the six numbers of `cases.rs`, all in base 10. KEY is the seed of
//! the key and the nonce, and PATTERN, SEED and LENGTH name the text and its pieces (`bytes.rs`). The kinds are:
//!
//! - `e`: the text in pieces, from the start of the key stream
//! - `s`: each piece from another place in the key stream, and 100 bytes by a new cipher that goes there
//! - `w`: some pieces get the key stream itself
//! - `x`: the end of the key stream, with the methods that return an error there
//! - `h`: HChaCha, with no text

#[path = "../../vector_test/src/bytes.rs"]
mod bytes;
#[path = "../../vector_test/src/cases.rs"]
mod cases;

/// What `cases.rs` uses.
mod api {
    pub use chacha20::cipher::{KeyIvInit, StreamCipher, StreamCipherSeek};
    pub use chacha20::{ChaCha12, ChaCha20, ChaCha8, XChaCha12, XChaCha20, XChaCha8, hchacha, R12, R20, R8};
}

use std::io::Write;

fn main() {
    let path = std::env::args().nth(1).expect("the file to write");
    let mut out = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut random = bytes::Random { state: 20261220 };

    let mut lengths: Vec<usize> = (0..=1100).collect();
    lengths.extend([(1 << 20) - 1, 1 << 20, 3_000_001]);
    for _ in 0..1500 {
        let wide = random.next() % 15;
        lengths.push((random.next() % (1 << wide)) as usize);
    }
    for len in lengths {
        for kind in [b'e', b's', b'w', b'x', b'h'] {
            for pattern in 2..4 {
                let (key, seed) = (random.next(), random.next());
                let digests = cases::digests(kind, key, pattern, seed, len);
                write!(out, "{} {key} {pattern} {seed} {len}", kind as char).unwrap();
                for digest in digests {
                    write!(out, " {digest}").unwrap();
                }
                writeln!(out).unwrap();
            }
        }
    }
}
