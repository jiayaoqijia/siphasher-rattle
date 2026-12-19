---
name: siphasher-rattle
description: "Use siphasher-rattle, the proved keyed hash functions SipHash-1-3 and SipHash-2-4 with 64 and 128 bits for Rattle. Use when Rattle code (.rt files) computes a SipHash, needs a keyed hash for a map or a short tag, uses `SipHasher13`, `SipHasher24` or `Hash128`, when porting Rust code that uses the `siphasher` crate, or when a proof has to say what such a hash is."
license: GPL-3.0-only
---

# siphasher-rattle

SipHash-1-3 and SipHash-2-4 as `Hasher`s with a key. Their contracts are proved from the definition in the paper, so
your own proofs can build on them.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `siphasher-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/siphasher-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "siphasher_rattle")
   local_path_override(module_name = "siphasher_rattle", path = "../siphasher-rattle")
   ```

3. Add `"@siphasher_rattle//siphasher"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use siphasher::sip::{SipHasher13, SipHasher24};
use siphasher::sip128;
use std::hash::Hasher;

let hash = SipHasher24::new_with_key(&key).hash(b"a message");   // key: [u8; 16]

let mut hasher = SipHasher24::new_with_keys(key0, key1);         // the key as two u64
hasher.write(b"a mess");
hasher.write(b"age");
let same = hasher.finish();

let wide = sip128::SipHasher24::new_with_key(&key).hash(b"a message");
let (first, second) = wide.as_u64();                             // or as_u128(), as_bytes()
```

- **`hash(bytes)` adds to what was written**, and leaves the hasher as it was.
- **`write_u32` and the like** write the number's bytes, the lowest first. `"text".hash(&mut hasher)` also writes a byte
  255 after the text, as Rust does.
- **`finish128`** is in the trait `sip128::Hasher128`, so bring it into scope.
- **`BuildHasherDefault<SipHasher13>` has a key of zeros.** Against attackers, a map needs a `BuildHasher` with a random
  key, which this library doesn't have.
- **Nothing is proved about time.** Say so if the hash is a tag that strangers can guess at.

## Prove with it

`Rattle.siphasher.specs` has the definitions, on lists of bytes. A contract sees a hasher as a `Sip`: its key, its four
words, the bytes since the last whole word, and the length. You need not look inside.

| Word | Meaning |
|:--|:--|
| `siphash c d k0 k1 message` | The paper's hash. `c` and `d` are 1 and 3, or 2 and 4 |
| `siphash128 c d k0 k1 message` | The one with 128 bits, with the fields `h1` and `h2` |
| `new k0 k1`, `new_wide k0 k1` | A new hasher of `sip`, and of `sip128` |
| `write c bytes s` | The hasher `s` after these bytes |
| `digest c d s`, `digest_wide c d s` | The hash that `s` gives |
| `key_word 0 key`, `key_word 1 key` | The two words of a key of 16 bytes |

| After | The fact is |
|:--|:--|
| `SipHasher24::new_with_keys(a, b)` | `result ≡ new a b` |
| `hasher.hash(bytes)` | `result ≡ digest 2 4 (write 2 bytes.now self.now)` |
| `hasher.write(bytes)` | `hashing 2 self.new ≡ bytes bytes.now (hashing 2 self.old)`, as the standard library's contracts say it |
| `hasher.finish()` | `result ≡ digest 2 4 (unpack (pack self.now))` |
| `hasher.finish128()` | `result ≡ digest_wide 2 4 self.now` |

`Rattle.siphasher.specs.Lemmas` has the laws that callers need:

| Lemma | Says |
|:--|:--|
| `digest-new c d k0 k1 message` | `digest c d (write c message (new k0 k1)) ≡ siphash c d k0 k1 message` |
| `digest_wide-new c d k0 k1 message` | The same with 128 bits |
| `write-append c xs ys s` | Two writes are one of `xs ++ ys` |
| `written c more old new' is` | The fact after `write` as `new' ≡ write c more old` |
| `then_more c so_far more fresh' old new' is step` | The same when `so_far` came before |
| `finished c d k0 k1 message s result is gives` | The fact after `finish` as the paper's hash |
| `sip_hasher`, `wide_hasher` | The hash of a key is the same each time. The contracts of maps ask for it. |

[`example/proofs/Lib.antt`](../../example/proofs/Lib.antt) uses `written`, `then_more` and `finished` for a hash in two
parts, and `sip_hasher` in its `default_tactic` for a map. In a loop over pieces, let the invariant say
`now.hasher ≡ write 2 (what came so far) (new k0 k1)`.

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
