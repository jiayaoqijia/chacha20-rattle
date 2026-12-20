# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `chacha20`

Copyright 2019-2026 The RustCrypto Project Developers, under the [MIT](licenses/chacha20/LICENSE-MIT) or
[Apache-2.0](licenses/chacha20/LICENSE-APACHE) license, as you choose.

| Files | Follow |
|:--|:--|
| `chacha20/src/cipher.rt`, `chacha20/src/extended.rt`, `chacha20/src/rounds.rt` | The interface of version 0.10.2 and of the crate [`cipher`](https://github.com/RustCrypto/traits) 0.5.2: the names, what each function does, where the key stream ends, and the text of two panics |
| `chacha20/src/two.rt` | The idea of its AVX2 code: two blocks in four vectors, with a row of each in every vector |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## sidewinder

[sidewinder](https://github.com/oddurs/sidewinder/tree/072f36b712726cc71ec07649cce7b59151d3a535), copyright 2026 Oddur
Sigurdsson, is under the [MIT license](licenses/sidewinder/LICENSE). Its `simd8` is ChaCha20 in Rattle with eight
blocks at a time, and it was read before `chacha20/src/vector.rt` and `chacha20/src/eight.rt` were written. These two
follow its idea: one vector of 8 lanes for each word of the state, operators on `u32x8`, and contracts that speak of
one lane. The code and the proofs are new.

## The definitions

`chacha20/specs/ChaCha.antt` follows [RFC 8439](https://www.rfc-editor.org/rfc/rfc8439) by Yoav Nir and Adam Langley,
and for the longer nonce the expired draft
[draft-irtf-cfrg-xchacha-03](https://datatracker.ietf.org/doc/html/draft-irtf-cfrg-xchacha-03) by Scott Arciszewski.
`chacha20/proofs/Examples.antt` has some of their test vectors, and `example/src/main.rt` the start of one. The cipher
is by Daniel J. Bernstein.

## The random numbers of the tests

`tests/vector_test/src/bytes.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
