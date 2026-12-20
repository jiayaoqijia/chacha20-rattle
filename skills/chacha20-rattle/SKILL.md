---
name: chacha20-rattle
description: "Use chacha20-rattle, the proved stream ciphers ChaCha20 and XChaCha20 (and the ones with 8 and 12 rounds) for Rattle. Use when Rattle code (.rt files) encrypts or decrypts with ChaCha, makes a key stream, seeks in one, uses `ChaCha20`, `XChaCha20` or `hchacha`, when porting Rust code that uses the `chacha20` crate, or when a proof has to say what the encrypted bytes are."
license: GPL-3.0-only
---

# chacha20-rattle

ChaCha20 of RFC 8439 and XChaCha20, as ciphers that take a text in pieces. Their contracts are proved from the RFC's
definition, so your own proofs can build on them.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `chacha20-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/chacha20-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "chacha20_rattle")
   local_path_override(module_name = "chacha20_rattle", path = "../chacha20-rattle")
   ```

3. Add `"@chacha20_rattle//chacha20"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with contracts and their proofs. Copy from it, since every build of the
library checks it.

## Before you use it

Tell the user about these, if they matter for the task:

- **It doesn't authenticate.** A changed text decrypts to something wrong, and no error says so. If that matters, the
  user needs an authenticated cipher, which this library doesn't have.
- **A nonce must never come twice with the same key.** Nothing checks it. Count nonces of 12 bytes up. Random ones need
  the 24 bytes of `XChaCha20`.
- **Nothing is proved or measured about time, and keys aren't erased.** Nobody has audited the code.

## Call it

```rattle
use chacha20::{ChaCha20, XChaCha20};

let mut cipher = ChaCha20::new(&key, &nonce);   // key: [u8; 32], nonce: [u8; 12]
cipher.apply_keystream(&mut head);              // encrypts or decrypts in place
cipher.apply_keystream(&mut body);              // goes on where the last call ended
cipher.seek(64);                                // to byte 64, where block 1 starts

XChaCha20::new(&key, &long).apply_keystream(&mut data);   // long: [u8; 24]
```

- **RFC 8439 starts texts with block 1.** A new cipher is at block 0, so call `seek(64)` for the RFC's results.
- **The key stream ends** after `64 * 0xffff_ffff` bytes. Then `apply_keystream`, `write_keystream` and `seek` panic.
  `try_apply_keystream`, `try_write_keystream` and `try_seek` return `Err(StreamCipherError)` and change nothing.
- **`seek` and `current_pos`** count bytes, as a `u64`.
- **The methods belong to the types**, so no trait has to be imported, unlike in the Rust crate.

## Prove with it

`Rattle.chacha20.specs` has the definitions, on lists of bytes. A contract sees a cipher as a `Cipher`: half the number
of rounds in `doubles`, the state for block 0 in `from`, and `position`.

| Word | Meaning |
|:--|:--|
| `encrypt doubles from position text` | The text xored with the key stream from `position` on. `doubles` is 10, 6 or 4 |
| `start key nonce` | The RFC's state for block 0 |
| `start_extended doubles key nonce` | The one for a nonce of 24 bytes |
| `new doubles key nonce`, `new_extended doubles key nonce` | A new cipher, at position 0 |
| `apply cipher text` | `encrypt` with the cipher's three fields |
| `advance cipher count`, `move_to cipher position` | The cipher `count` bytes on, and at `position` |
| `limit` | Where the key stream ends |

| After | The fact is |
|:--|:--|
| `ChaCha20::new(&key, &nonce)` | `result ≡ new 10 key.now nonce.now` |
| `XChaCha20::new(&key, &nonce)` | `result ≡ new_extended 10 key.now nonce.now` |
| `cipher.apply_keystream(data)` | `text`: `data.new ≡ apply self.old data.old`, and `cipher`: `self.new ≡ advance self.old (length data.old)` |
| `cipher.try_apply_keystream(data)` | `fits`: if `self.old.position + length data.old ≤ limit`, the same with `Ok tt`. `ends`: otherwise an error, and nothing changed |
| `cipher.seek(position)` | `self.new ≡ move_to self.old position` |
| `hchacha::<R20>(&key, &input)` | `result ≡ hchacha 10 key.now input.now` |

In a `#[total]` function, `apply_keystream` and `seek` also need a proof that they stay within `limit`.

`Rattle.chacha20.specs.Lemmas` has the laws that callers need:

| Lemma | Says |
|:--|:--|
| `encrypt-append doubles from position xs ys` | Encrypting `xs ++ ys` is encrypting both, one after the other |
| `encrypt-twice doubles from position xs` | Encrypting twice gives `xs` again |
| `encrypt-at doubles from position xs i inside` | Byte `i` of the result is byte `i` of `xs`, xored with `key_byte` at `position + i` |
| `length-encrypt doubles from position xs` | The length stays |

[`example/proofs/Lib.antt`](../../example/proofs/Lib.antt) uses the first two. In a loop over pieces, let the
invariant say that what is done so far is `apply` of the first cipher on it, and that `now.cipher ≡ advance (the first
cipher) (its length)`.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
