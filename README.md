<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">chacha20-rattle</h1>

<p align="center">
  <strong>The stream ciphers ChaCha20 and XChaCha20, proved correct</strong>
  <br />
  The Rust crate <a href="https://github.com/RustCrypto/stream-ciphers"><code>chacha20</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20chacha20%200.10.2-26%2C040%20cases-blue" alt="tested against chacha20 0.10.2: 26,040 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/RustCrypto/stream-ciphers"><img src="https://img.shields.io/badge/port%20of-chacha20-dea584?logo=rust&amp;logoColor=white" alt="port of: chacha20" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

ChaCha20 encrypts a text with a secret key of 32 bytes: it makes a long stream of bytes from the key and a nonce, and
xors it with the text. TLS, SSH and WireGuard use it, together with a code that shows whether the text was changed. This
has the cipher alone, as the Rust crate does, with its relatives: XChaCha20 with a longer nonce, and the ones with 8 and
12 rounds.

```rust
use chacha20::{ChaCha20, XChaCha20};

let key = [7u8; 32]; // a real one has to be random and secret
let nonce = [9u8; 12]; // never twice with the same key
let mut text = *b"attack at dawn";

let mut cipher = ChaCha20::new(&key, &nonce);
cipher.apply_keystream(&mut text[..6]);
cipher.apply_keystream(&mut text[6..]); // the cut makes no difference

// Decryption is the same once more. A cipher can go to any byte of its key stream.
cipher.seek(0);
cipher.apply_keystream(&mut text);
assert!(text == *b"attack at dawn");

// A nonce of 24 bytes is long enough to be picked at random.
let long = [5u8; 24];
XChaCha20::new(&key, &long).apply_keystream(&mut text);
```

> [!IMPORTANT]
> A stream cipher hides a text, but doesn't protect it from changes. Whoever flips a bit of the encrypted text flips
> that bit of the text, and nobody notices. Most programs want an authenticated cipher instead.

| Claim | Basis |
|:--|:--|
| Each byte of the result is the one that RFC 8439 defines, for every key, nonce, text, cut into pieces and place in the key stream | **Proved** |
| The key stream doesn't start again after its last block: the call fails | **Proved** |
| Nothing reads or writes memory that it shouldn't | **Proved**, for every input |
| It gives the same results as the Rust crate, in 26,040 cases | **Tested** |
| For 1 KiB and more, ChaCha20 takes 16 to 24 % less time than the Rust crate, and for 16 to 256 bytes 20 to 52 % more | **Measured**, on one machine |
| ChaCha20 is hard to break, and the time doesn't depend on the key | **No claim** |

**Related work.** Others have ChaCha20 in Rattle too:

- [sidewinder](https://github.com/oddurs/sidewinder/tree/072f36b712726cc71ec07649cce7b59151d3a535) proves a plain version,
  one with eight blocks at a time, and one in AVX2 assembly against one definition of RFC 8439.
- [kurokeep-rattle](https://github.com/greglum/kurokeep-rattle/tree/d0c0b38b31634c7415a20875220d88fc6dbc8d2f/crates/chacha20poly1305)
  proves the results of the RFC's authenticated cipher, ChaCha20-Poly1305.
- [cascabel](https://github.com/jsl/cascabel/tree/5310238eda126f82d363a51efe416fc5f4f187d1/crypto) proves ChaCha20's
  block, its xor and HChaCha20 against a definition of the RFC and the draft, as part of a larger library.
- [rattle-seeds](https://github.com/apenugon/rattle-seeds/tree/4e7ee0d92c29f66f9c19b4340a8e11a98b28b30d/chacha20poly1305)
  has the authenticated cipher with eight blocks at a time. Its contracts give the quarter round exactly, and the lengths
  of the results.

They take a whole text in one call. This one has the interface of the Rust crate: text in pieces, any place in the key
stream, the end of the key stream, and 8 and 12 rounds. The [credits](#license-and-credits) say what it took from
sidewinder.

## Features

- **Proved from the RFC's definition**, for texts of every length and for pieces.
- **ChaCha20 and XChaCha20**, and both with 8 and 12 rounds. `hchacha` is there too.
- **`seek`** to any byte of the key stream.
- **Eight blocks at a time** with AVX2, for long texts.
- **No `unsafe`.**

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

# This repository, beside it
git clone https://github.com/jiayaoqijia/chacha20-rattle.git
cd chacha20-rattle
```

Then check every proof, and run the tests:

```bash
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/chacha20.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/chacha20.txt
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take seconds.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "chacha20_rattle")
local_path_override(module_name = "chacha20_rattle", path = "../chacha20-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@chacha20_rattle//chacha20",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The contracts rest on a
definition of the cipher on lists of numbers, [`chacha20/specs/ChaCha.antt`](chacha20/specs/ChaCha.antt). It is about two
pages and follows sections 2.1 to 2.4 of [RFC 8439](https://www.rfc-editor.org/rfc/rfc8439), and for the longer nonce
section 2 of [draft-irtf-cfrg-xchacha-03](https://datatracker.ietf.org/doc/html/draft-irtf-cfrg-xchacha-03). This is its
end:

```
block_words doubles from count =
    let s : Words = record from { w12 = count } in add_words (double_rounds doubles s) s

block doubles from count = serialize (block_words doubles from count)

key_byte doubles from position = get_or (block doubles from (position / 64)) (position % 64) 0

encrypt _ _ _ [] = []
encrypt doubles from position (byte ∷ rest) =
    bit_xor byte (key_byte doubles from position) ∷ encrypt doubles from (suc position) rest
```

```mermaid
flowchart LR
    src["<b>chacha20/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>chacha20/specs</b><br/>the RFC's definition"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>chacha20/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Promise |
|:--|:--|
| `new` | A cipher at the start of the key stream of this key and nonce |
| `try_apply_keystream` | `encrypt` from the cipher's position on, and the position moves by the text's length. If the key stream is too short, it gives an error, and nothing changes |
| `apply_keystream` | The same, and it panics only if the key stream is too short |
| `try_write_keystream`, `write_keystream` | The key stream itself, in place of what was there |
| `check_remaining` | Whether the key stream has so many more bytes |
| `current_pos` | How many bytes of the key stream are used |
| `try_seek`, `seek` | The position is this one, if it isn't past the end |
| `hchacha` | HChaCha20 of the draft's section 2.2, with the rounds of its type parameter |

Nothing else in these functions panics, and every call ends. Two laws in
[`chacha20/specs/Lemmas.antt`](chacha20/specs/Lemmas.antt) help callers: `encrypt-append` says that the cut between two
pieces makes no difference, and `encrypt-twice` that decryption is encryption once more. [`example`](example) uses both.

Versions of the Rust crate before 0.2.3 started the key stream again after its last block, which gives texts away
([RUSTSEC-2019-0029](https://rustsec.org/advisories/RUSTSEC-2019-0029.html)). The contracts of this one rule that out: no
call goes past the end.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: the ones in [`chacha20/src`](chacha20/src), and the definition above. The proof
  checker also computes [test vectors](chacha20/proofs/Examples.antt) of the RFC and the draft from it.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes, and so nothing about attacks that measure it. In the source, no
branch and no index depends on the key, the nonce or the text. That was neither proved nor measured for the program that
comes out, and a compiler may add branches on secrets that the source doesn't have. The proofs also don't say that
ChaCha20 is hard to break, or that a key is gone from memory after use. A program can still end because it has no stack
or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 479 | 287 | 1,342 |

Most of the proofs are on two things: that the lanes of the vectors are the words of the RFC's state, and that a text cut
into pieces, eight blocks, two blocks and a rest gets the right part of the key stream everywhere.

## Design

A cipher keeps the state for block 0, its position in the key stream, and the last block if some of it is left:

```mermaid
flowchart LR
    text["a piece of the text"] --> rest["<b>the last block</b><br/>if some of it is left"]
    rest --> many["<b>2 to 8 blocks at once</b><br/>while more than<br/>128 bytes are left"]
    many --> two["<b>two blocks at once</b><br/>for the last 128 bytes"]
    two --> keep["keep the last block<br/>for the next piece"]
    state["state for block 0<br/>16 words"] --> many
    state --> two
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class rest,many,two step
    class keep done
```

For long texts, each of 16 vectors has the same word of eight states, so one quarter round on vectors is eight quarter
rounds. At the end the words of each block lie in 16 vectors, and three steps of shuffles bring them together, 32 bytes
at a time. For short texts, each of 4 vectors has a row of two states. There the rows are turned between the rounds, so
that the diagonals become columns.

Both ways are proved against the same definition. The first needs most of its lanes to be worth it, so texts of a few
blocks are the slowest ones here in comparison.

## API

| Part | Available |
|:--|:--|
| Ciphers | `ChaCha20`, `ChaCha12`, `ChaCha8`, `XChaCha20`, `XChaCha12`, `XChaCha8`, which are names for `ChaCha<R, N>` |
| Each cipher | `new`, `apply_keystream`, `try_apply_keystream`, `write_keystream`, `try_write_keystream`, `check_remaining`, `current_pos`, `seek`, `try_seek` |
| `hchacha::<R>` | The function that XChaCha makes its key with |
| `R8`, `R12`, `R20`, `Rounds` | The number of rounds, as a type |
| `StreamCipherError` | The key stream is too short |

### What is missing

- `ChaCha20Legacy`, with a nonce of 8 bytes and a block count of 64 bits.
- The random number generators of the feature `rng`, and erasing keys with `zeroize`.
- The methods with two buffers (`_b2b`, `_inout`) and the unchecked ones.
- Poly1305, and so an authenticated cipher. The crate leaves that to another one too.

### What differs

- The methods belong to the ciphers, and not to the traits of the crate `cipher`, so no trait has to be imported. Keys
  and nonces are arrays.
- `seek` and `current_pos` take and give a `u64`. In the crate they work with five types of integers. There
  `try_current_pos::<u32>()` gives an error for the last 63 positions below 2^32, although they fit in a `u32`.
- The program needs AVX2, as every Rattle program does. The crate looks for it when the program runs.

## Use it with an AI model

[`skills/chacha20-rattle`](skills/chacha20-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function promises,
and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/chacha20-rattle
/plugin install chacha20-rattle@chacha20-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/chacha20-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Encrypt this file in blocks of 4 KiB with XChaCha20, and prove that the result is the one for the whole file.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`chacha20/src`](chacha20/src) | The code, with its contracts |
| [`chacha20/specs`](chacha20/specs) | The definition of the cipher, what a contract sees of it, and laws for callers |
| [`chacha20/proofs`](chacha20/proofs) | The proofs |
| [`example`](example) | A small program with contracts and their proofs, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program replays 26,040 cases, and compares what it gets with what the Rust crate 0.10.2 gave. A case has a
key, a nonce, a text with up to eight cuts, and six numbers, one for each cipher. The number covers the encrypted text
and the cipher's position after each piece. A fifth of the cases each: go through the text in order, go to another place
before each piece, write the key stream itself in some pieces, work around the end of the key stream and count the
errors, or call `hchacha`. The lengths are all up to 1,100, some around 1 MiB, 3,000,001 and 1,500 random ones. The bytes
are random or counting up. The [quickstart](#quickstart) has the commands.

<details>
<summary><b>Twenty-two planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- a rotation in the quarter round goes one place too few
- eight blocks: a diagonal takes the wrong word
- eight blocks: one word isn't added at the end
- eight blocks: two of them have the same count
- eight blocks: a shuffle has a wrong index
- eight blocks: the first half of a block comes twice
- two blocks: a row isn't turned back
- two blocks: the second is the first again
- one of the constants is the one for keys of 16 bytes
- a word of the nonce comes twice
- a new piece starts the last block again
- the key stream repeats after eight blocks
- the wrong block is kept for the next piece
- the position doesn't move
- the key stream may run one block too far
- the block count may start at 0 again
- `seek` keeps the old block
- `seek` takes the block after the right one
- `write_keystream` leaves the old bytes in
- HChaCha takes the wrong row
- XChaCha leaves out the end of the nonce
- ChaCha12 has 10 rounds

Some proofs name the steps of the code, so a build also refuses a change there that does no harm. Each bug was
therefore read against its contract too, and breaks it.

</details>

## Benchmarks

The lower the better. `Rust` is `chacha20` 0.10.2, compiled by rustc 1.97 with LTO. It looks for AVX2 when it runs, and
uses it here. The last column lets the rest of the Rust program use AVX2 too, as Rattle always does.

| What | This crate | Rust | Rust with AVX2 |
|:--|--:|--:|--:|
| ChaCha20, 16 bytes | 136 ns | 114 ns | **110 ns** |
| ChaCha20, 64 bytes | 130 ns | 105 ns | **103 ns** |
| ChaCha20, 256 bytes | 210 ns | 138 ns | **136 ns** |
| ChaCha20, 1 KiB | **418 ns** | 504 ns | 502 ns |
| ChaCha20, 1,500 bytes | **749 ns** | 992 ns | 988 ns |
| ChaCha20, 16 KiB | **6.54 µs** | 7.82 µs | 7.82 µs |
| ChaCha12, 16 KiB | **4.32 µs** | 4.77 µs | 4.77 µs |
| ChaCha8, 16 KiB | **3.20 µs** | 3.25 µs | 3.25 µs |
| XChaCha20, 64 bytes | 219 ns | **210 ns** | 211 ns |
| ChaCha20, pieces of 13 bytes, each | 36.7 ns | 34.5 ns | **33.9 ns** |
| `seek`, and then 100 bytes | **128 ns** | 213 ns | 213 ns |

For long texts that is 2.5 GB/s for ChaCha20 here and 2.1 GB/s in Rust. This crate is slower for short texts. It
makes at least two blocks, and above 128 bytes it works with eight lanes, of which a text of 256 bytes needs four. The
crate makes four blocks in fewer steps.

These are the best of 126 runs on a shared cloud machine (Intel Xeon at 2.2 GHz), so small differences mean little.
`bazel run //bench` and `cargo run --release` in `bench/rust` time the same source.

## FAQ

### Can I encrypt messages with it?

Better not with a stream cipher alone, because nobody notices when the encrypted text was changed. Use an authenticated
cipher that has been audited. ChaCha20 is a part of one, and this crate has only that part.

### Which nonce do I take?

One that never comes twice with the same key. If it does, the xor of the two texts is open to all. With 12 bytes, count
up. With 24 bytes, as in XChaCha20, random ones are safe in practice. Nothing here checks it.

### Why does the RFC start with block 1?

Its authenticated cipher uses block 0 for something else, so its texts start with block 1. `seek(64)` goes there. A
new cipher starts with block 0, as in the Rust crate.

### How long may a text be?

A key and a nonce give 2^32 - 1 blocks, which are 256 GiB without 64 bytes. The RFC's block function has one block more,
which neither the Rust crate nor this one uses.

### 8, 12 or 20 rounds?

20, unless you know why not. The RFC has only those.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `chacha20` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //chacha20:chacha20.dev` is faster than a build and lists the
goals that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/chacha20-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

chacha20-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change
and share it. If you distribute a program that contains it, that program has to be under a compatible license, with its
source.

ChaCha20 is by Daniel J. Bernstein. The interface follows
[`chacha20`](https://github.com/RustCrypto/stream-ciphers), copyright 2019-2026 The RustCrypto Project Developers, which
is under the MIT or Apache-2.0 license, as you choose. The way to work on eight blocks at a time, and to state contracts
lane by lane, follows `simd8` of [sidewinder](https://github.com/oddurs/sidewinder/tree/072f36b712726cc71ec07649cce7b59151d3a535/simd8),
copyright 2026 Oddur Sigurdsson, which is under the MIT license. None of them has a part in this port.
[THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
