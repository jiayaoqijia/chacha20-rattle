// Copyright 2026 The chacha20-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

#[path = "../../src/times.rs"]
mod times;

/// What `times.rs` uses.
mod api {
    pub use chacha20::cipher::{KeyIvInit, StreamCipher, StreamCipherSeek};
    pub use chacha20::{ChaCha12, ChaCha20, ChaCha8, XChaCha20};
}

fn main() {
    times::all();
}
