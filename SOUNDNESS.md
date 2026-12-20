# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**The ciphers give the key stream of RFC 8439, xored with the text.** This holds for every key, every nonce, every text,
every way to cut it into pieces, and every place to start from. With a nonce of 24 bytes it is the key stream of
draft-irtf-cfrg-xchacha-03. The contracts are in [`chacha20/src`](chacha20/src), and the cipher is defined in
[`chacha20/specs/ChaCha.antt`](chacha20/specs/ChaCha.antt).

**The key stream never repeats by counting too far.** It ends after 2^32 - 1 blocks. Then the `try_` methods return an
error and change nothing, and the others panic. So no block count comes twice in one cipher unless the caller goes back
with `seek`.

**Nothing else panics, and every call ends.**

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate uses `unsafe` or calls foreign code. None sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Is ChaCha20 hard to break? | Nothing. Many have studied it, and it isn't proved here or in the RFC |
| Was the text changed on its way? | A stream cipher can't tell. Whoever flips a bit of the encrypted text flips that bit of the text. Use an authenticated cipher, such as the AEAD of RFC 8439, section 2.8 |
| Is a nonce used twice with the same key? | Nothing checks it. If it happens, the xor of the two texts is open to all |
| Does the time depend on the key or the text? | In the source, no branch and no index depends on the key, the nonce or the text. Nothing about time is proved or measured, and a compiler may add branches on secrets that the source doesn't have |
| Is the key erased from memory? | No. The Rust crate can do that with its feature `zeroize` |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Does it behave as the Rust crate does? | 26,040 cases give the same results. The contracts say nothing of the crate |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definition of the cipher.** It is about two pages.
  [`chacha20/proofs/Examples.antt`](chacha20/proofs/Examples.antt) has test vectors of the RFC and of the draft that the
  proof checker computes from it. They are all for 20 rounds. With 8 and 12 rounds, the definition differs only in the
  number of double rounds.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library, with those of its
  vectors.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check used Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
