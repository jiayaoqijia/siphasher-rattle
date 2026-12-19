<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">siphasher-rattle</h1>

<p align="center">
  <strong>The keyed hash functions SipHash-1-3 and SipHash-2-4, proved correct</strong>
  <br />
  The Rust crate <a href="https://github.com/jedisct1/rust-siphash"><code>siphasher</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20siphasher%201.0.5-36%2C080%20cases-blue" alt="tested against siphasher 1.0.5: 36,080 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/jedisct1/rust-siphash"><img src="https://img.shields.io/badge/port%20of-siphasher-dea584?logo=rust&amp;logoColor=white" alt="port of: siphasher" /></a>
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

SipHash turns a message and a secret key of 16 bytes into a number. No practical way is known to guess that number
without the key, or to find messages with the same one. So it protects hash maps whose keys come from strangers, and it
can authenticate short messages. This has both variants of the crate, with hashes of 64 and of 128 bits.

```rust
use siphasher::sip::{SipHasher13, SipHasher24};
use siphasher::sip128;
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

let key = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];
let hash = SipHasher24::new_with_key(&key).hash(b"a message");

// The same in pieces
let mut hasher = SipHasher24::new_with_key(&key);
hasher.write(b"a mess");
hasher.write(b"age");
assert!(hasher.finish() == hash);

// 128 bits
let wide = sip128::SipHasher24::new_with_key(&key).hash(b"a message");
println!("{:032x}", wide.as_u128());

let mut stock: HashMap<u32, u32, BuildHasherDefault<SipHasher13>> = HashMap::default();
stock.insert(7, 100);
assert!(stock[&7] == 100);
```

| Claim | Basis |
|:--|:--|
| Each hash is the one that the paper defines, for every key, every message and every cut into pieces | **Proved** |
| Nothing reads or writes memory that it shouldn't, and no call panics | **Proved**, for every input |
| It gives the same results as the Rust crate, in 36,080 cases | **Tested** |
| It is about as fast as the Rust crate: 11 % slower for 8 bytes, the same from 1 KiB on, faster for small pieces | **Measured**, on one machine |
| SipHash is hard to break, and the time doesn't depend on the key | **No claim** |

**Related work.** Rattle's standard library has SipHash-1-3 too, as its
[`DefaultHasher`](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/library/core/src/hash/sip.rt).
It is proved to be memory safe, and no contract says which number it gives. This one has the interface of the Rust
crate, and proofs that its hashes are right.

## Features

- **Proved from the paper's definition**, for messages of every length and for pieces.
- **SipHash-1-3 and SipHash-2-4**, with 64 and 128 bits.
- **A `Hasher`** for the maps and sets of the standard library.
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
git clone https://github.com/jiayaoqijia/siphasher-rattle.git
cd siphasher-rattle
```

Then check every proof, and run the tests:

```bash
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/siphasher.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/siphasher.txt
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take seconds.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "siphasher_rattle")
local_path_override(module_name = "siphasher_rattle", path = "../siphasher-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@siphasher_rattle//siphasher",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The contracts rest on a
definition of SipHash on lists of bytes, [`siphasher/specs/SipHash.antt`](siphasher/specs/SipHash.antt). It is about a
page and follows the three steps in section 2 of [the paper](https://www.aumasson.jp/siphash/siphash.pdf). This is its
end:

```
compress c m v =
    let stirred : Words = rounds c (record v { v3 = bit_xor v.v3 m }) in
    record stirred { v0 = bit_xor stirred.v0 m }

finalize d v = all_xor (rounds d (record v { v2 = bit_xor v.v2 0xff }))

siphash c d k0 k1 message = finalize d (absorb c (words (padded message)) (start k0 k1))
```

The paper has no hash of 128 bits. That part follows the [authors' program](https://github.com/veorq/SipHash).

```mermaid
flowchart LR
    src["<b>siphasher/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>siphasher/specs</b><br/>the paper's definition"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>siphasher/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

Here `c` and `d` are 1 and 3, or 2 and 4.

| Function | Promise |
|:--|:--|
| `new_with_keys`, `new_with_key`, `new`, `default` | A hasher with these two words, with the words of these 16 bytes, or with a key of zeros |
| `write` | It adds the bytes to the message |
| `write_u8` to `write_u128`, `write_usize`, `write_i8` to `write_i128`, `write_isize` | The same, with the number's bytes, the lowest first |
| `finish` | `siphash c d k0 k1` of the whole message. In `sip128`, the second half of the hash |
| `finish128` | `siphash128 c d k0 k1` of the whole message |
| `hash` | The same for the message so far and the given bytes. The hasher stays as it was. |
| `keys`, `key` | The key, as two words or as 16 bytes |
| `Hash128`: `as_bytes`, `as_u128`, `as_u64`, `From`, `==` | Both halves in that form, the first half lowest |

The contracts describe a hasher by its state. Two laws in
[`siphasher/specs/Lemmas.antt`](siphasher/specs/Lemmas.antt) take callers from there to the paper: `write-append` says
that the cut between two writes makes no difference, and `digest-new` that the state after a message gives the paper's
hash of it. The file also has the facts that the contracts of maps ask of a hasher. [`example`](example) uses them.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: the ones in [`siphasher/src`](siphasher/src), and the definition above. The proof
  checker also computes [known hashes](siphasher/proofs/Examples.antt) from it, such as the one in the paper's
  appendix.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes, and so nothing about attacks that measure it. They don't say that
SipHash is a good hash either, or that a key is gone from memory after use. A program can still end because it has no
stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 424 | 227 | 791 |

Most of the proofs are on the pieces: the paper pads a whole message and cuts it into words, and the hasher takes up to
8 bytes at once, at any place in a word.

## Design

A hasher keeps the four words of the state, the bytes since the last whole word, and the length:

```mermaid
flowchart LR
    key["key<br/>16 bytes"] --> state["<b>state</b><br/>4 words"]
    msg["a piece of the message"] --> tail["<b>unfinished word</b><br/>0 to 7 bytes"]
    tail -- "8 bytes are there" --> comp["<b>compress</b><br/>1 or 2 rounds"]
    comp --> state
    state --> comp
    tail -- "finish" --> last["last word:<br/>the rest and the length"]
    last --> fin["compress, then<br/>3 or 4 rounds"]
    state --> fin
    fin --> out["hash<br/>64 or 128 bits"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class comp,fin step
    class out done
```

`write` takes 8 bytes in each turn of its loop. If the last piece ended inside a word, each 8 bytes fill that word up,
and what is left of them starts the next one. So the cut costs two shifts for each word, and no bytes are copied.
`write_u32` and the like don't go through a slice at all. `finish` works on a copy, so a hasher can go on afterwards.

Each word needs the state after the one before, so nothing can be done side by side.

## API

| Part | Available |
|:--|:--|
| `sip` | `SipHasher13`, `SipHasher24`, and `SipHasher`, which is SipHash-2-4 |
| `sip128` | The same three names, the trait `Hasher128`, and `Hash128` |
| Each hasher | `new`, `new_with_keys`, `new_with_key`, `keys`, `key`, `hash`, `Default`, `Clone`, `Copy`, `std::hash::Hasher` |
| `Hash128` | `h1`, `h2`, `as_bytes`, `as_u128`, `as_u64`, `From<u128>`, `From<Hash128> for u128`, `==`, `Debug` |

### What is missing

- `Debug` for the hashers, the feature `serde`, the module `prelude`, and a `no_std` build.
- A claim that `Hash128` is compared in constant time. The comparison has no branch, as in the crate, but the crate also
  keeps the compiler from adding one, and this doesn't.

### What differs

- The three names in each module are aliases of one generic type, so `SipHasher` and `SipHasher24` are the same type. In
  the crate they are separate.
- The length counts modulo 2^64. In the crate, a debug build panics when it overflows, which takes 2^64 bytes.

## Use it with an AI model

[`skills/siphasher-rattle`](skills/siphasher-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function promises,
and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/siphasher-rattle
/plugin install siphasher-rattle@siphasher-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/siphasher-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Give each request a tag of 128 bits with SipHash-2-4, and prove that it is the paper's hash of header and body.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`siphasher/src`](siphasher/src) | The code, with its contracts |
| [`siphasher/specs`](siphasher/specs) | The definition of the hash, the hasher as a state, and laws for callers |
| [`siphasher/proofs`](siphasher/proofs) | The proofs |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program computes the hashes of 36,080 cases, and compares each with that of the Rust crate 1.0.5. A case has
a key, a message, and six numbers. For three quarters of the cases these are SipHash-1-3, SipHash-2-4, and both halves
of the two hashes with 128 bits: of some bytes by `write` and the rest by `hash`, of pieces, and of pieces with an
integer of each type after each. The last quarter takes the other ways to make a hasher and to read a hash. The lengths
are all up to 300, some around 1 MiB, 3,000,001 and 1,500 random ones. The bytes are random, all 0, all 255, all high or
counting up. The [quickstart](#quickstart) has the commands.

<details>
<summary><b>Eighteen planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- a rotation in the round goes one place too far
- SipHash-2-4 stirs with one round for each word
- a word of the message isn't xored into `v0`
- the length is in the wrong place of the last word
- the last bytes of a piece are left out
- what is left of 8 bytes is shifted by one place too few
- a full word waits for the next byte
- the last of 7 bytes lands on another one
- the two words of the key are swapped
- one of the starting numbers has a wrong digit
- the number for the last rounds is wrong
- `hash` forgets what was written before
- `write_u32` writes 8 bytes
- with 128 bits, the start is the one for 64
- with 128 bits, both halves are the same
- with 128 bits, `finish` gives the first half
- two hashes are equal if their first halves are
- `as_u128` swaps the halves

Some proofs name the steps of the code, so a build also refuses a change there that does no harm. Each bug was
therefore read against its contract too, and breaks it.

</details>

## Benchmarks

The lower the better. `Rust` is `siphasher` 1.0.5, compiled by rustc 1.97 with LTO. Rattle always uses AVX2, and the
last column lets Rust do that too.

| What | This crate | Rust | Rust with AVX2 |
|:--|--:|--:|--:|
| `write_u32` and `finish`, 1-3 | 3.7 ns | 7.8 ns | **2.6 ns** |
| `write_u64` and `finish`, 1-3 | 3.9 ns | 9.8 ns | **3.2 ns** |
| 8 bytes, 1-3 | 12.4 ns | **11.2 ns** | **11.2 ns** |
| 8 bytes, 2-4 | 19.0 ns | **18.0 ns** | **18.0 ns** |
| 15 bytes, 1-3 | 14.1 ns | 14.1 ns | 14.1 ns |
| 15 bytes, 1-3 with 128 bits | 14.3 ns | **13.4 ns** | 13.6 ns |
| 64 bytes, 1-3 | 29.9 ns | **28.4 ns** | **28.4 ns** |
| 64 bytes, 2-4 | 52.2 ns | 51.9 ns | **51.8 ns** |
| 1 KiB, 1-3 | 329 ns | 329 ns | 329 ns |
| 1 KiB, 2-4 | **608 ns** | 633 ns | 635 ns |
| 1 MiB, 1-3 | 325 µs | 322 µs | **321 µs** |
| 1 MiB, 2-4 | **608 µs** | 635 µs | 635 µs |
| Pieces of 13 bytes by `write`, each, 1-3 | **6.6 ns** | 8.9 ns | 10.7 ns |
| `HashMap` with 1-3, 10,000 inserts, each | **42.5 ns** | 44.6 ns | 44.3 ns |
| `HashMap` with 1-3, `get` | 16.0 ns | 15.1 ns | **14.9 ns** |

For long messages, both versions take 3.2 GB/s with SipHash-1-3 and 1.7 GB/s with SipHash-2-4, since each round waits
for the one before. This one is slower for 8 bytes by 11 %, and faster for small pieces. The first two rows hash 1,024
integers one after the other, and there rustc gains from AVX2. The rows on maps compare the maps of the two standard
libraries too, and not only the hashes.

These are the best of 63 runs on a shared cloud machine (Intel Xeon at 2.2 GHz), so small differences mean little.
`bazel run //bench` and `cargo run --release` in `bench/rust` time the same source.

## FAQ

### Should my map use it?

If strangers choose the keys, use a hasher with a secret key. `BuildHasherDefault<SipHasher13>` has a key of zeros that
everybody knows, so it doesn't stop them: write a `BuildHasher` that gives each map a random key. This library has none,
and neither has the crate. If nobody chooses the keys against you, Rattle's default hasher is quicker.

### SipHash-1-3 or SipHash-2-4?

The paper proposes SipHash-2-4. SipHash-1-3 does half the work for each word and has a smaller margin. Rust's own maps
use SipHash-1-3.

### Can I use it as a MAC?

SipHash-2-4 was designed for that too, for short tags. Keep the key secret, and compare tags in constant time, about
which nothing is proved here. Nobody has audited this code.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `siphasher` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //siphasher:siphasher.dev` is faster than a build and lists the
goals that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/siphasher-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

siphasher-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change
and share it. If you distribute a program that contains it, that program has to be under a compatible license, with its
source.

The hash is by Jean-Philippe Aumasson and Daniel J. Bernstein. The interface follows
[`siphasher`](https://github.com/jedisct1/rust-siphash), copyright 2012-2016 The Rust Project Developers and 2016-2026
Frank Denis, which is under the MIT or Apache-2.0 license, as you choose. None of them has a part in this port.
[THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
