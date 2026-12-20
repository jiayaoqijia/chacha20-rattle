// Copyright 2026 The chacha20-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

mod times;

/// What `times.rs` uses. For the Rust crate it has that crate's traits too.
mod api {
    pub use chacha20::{ChaCha8, ChaCha12, ChaCha20, XChaCha20};
}

fn main() {
    times::all();
}
