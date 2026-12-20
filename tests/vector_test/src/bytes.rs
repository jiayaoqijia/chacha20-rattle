// Copyright 2026 The chacha20-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The bytes that a line of the test file names. tests/oracle compiles this file too.

/// SplitMix64, by Sebastiano Vigna (public domain).
pub struct Random {
    pub state: u64,
}

impl Random {
    pub fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }
}

pub fn bytes(pattern: u64, seed: u64, len: usize) -> Vec<u8> {
    let mut random = Random { state: seed };
    let mut out: Vec<u8> = Vec::new();
    for i in 0..len {
        let byte = match pattern {
            0 => 0,
            1 => 255,
            2 => i as u64 & 255,
            _ => random.next() >> 56,
        };
        out.push(byte as u8);
    }
    out
}

/// Where to cut: up to 8 places, in order.
pub fn cuts(seed: u64, len: usize) -> Vec<usize> {
    let mut random = Random { state: seed ^ 0xadc83b19e793491b };
    let mut out: Vec<usize> = Vec::new();
    let mut at = 0;
    for _ in 0..random.next() % 8 {
        at += (random.next() % (len - at + 1) as u64) as usize;
        out.push(at);
    }
    out.push(len);
    out
}

/// What a line keeps of everything that a cipher did: 64-bit FNV-1a, and then a last mix.
pub struct Digest {
    state: u64,
}

impl Digest {
    pub fn new() -> Digest {
        Digest { state: 0xcbf29ce484222325 }
    }

    pub fn bytes(&mut self, data: &[u8]) {
        for &byte in data {
            self.state = (self.state ^ byte as u64).wrapping_mul(0x100000001b3);
        }
    }

    pub fn number(&mut self, number: u64) {
        for i in 0..8 {
            self.state = (self.state ^ (number >> (8 * i) & 255)).wrapping_mul(0x100000001b3);
        }
    }

    pub fn finish(&self) -> u64 {
        Random { state: self.state }.next()
    }
}
