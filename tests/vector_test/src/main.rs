// Copyright 2026 The chacha20-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Runs the ciphers as the file named on the command line says, which tests/oracle wrote. Its first lines say how to
// read it.

mod bytes;
mod cases;

/// What `cases.rs` uses. For the Rust crate it has that crate's traits too.
mod api {
    pub use chacha20::{ChaCha8, ChaCha12, ChaCha20, R8, R12, R20, XChaCha8, XChaCha12, XChaCha20, hchacha};
}

// The number at `from`, and where the next one starts.
fn number(data: &[u8], from: usize) -> (u64, usize) {
    let mut i = from;
    let mut value: u64 = 0;
    while i < data.len() && data[i] != b' ' && data[i] != b'\n' {
        value = value * 10 + (data[i] - b'0') as u64;
        i += 1;
    }
    (value, i + 1)
}

fn main() {
    let mut passed = 0;
    let mut failed = 0;
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&path) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read {}", path);
            std::process::exit(2);
        }
    };
    let mut from = 0;
    while from < data.len() {
        let kind = data[from];
        let (key_seed, next) = number(&data, from + 2);
        let (pattern, next) = number(&data, next);
        let (seed, next) = number(&data, next);
        let (len, next) = number(&data, next);
        let digests = cases::digests(kind, key_seed, pattern, seed, len as usize);
        let mut at = next;
        let mut same = true;
        for i in 0..6 {
            let (digest, after) = number(&data, at);
            same = same && digests[i] == digest;
            at = after;
        }
        if same {
            passed += 1;
        } else {
            failed += 1;
            println!("wrong: the case at byte {}", from);
        }
        from = at;
    }
    println!("vector_test: {} passed, {} failed", passed, failed);
    if failed != 0 || passed < 2 {
        std::process::exit(1);
    }
}
