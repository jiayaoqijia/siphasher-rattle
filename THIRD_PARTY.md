# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `siphasher`

Copyright 2012-2016 The Rust Project Developers, and copyright 2016-2026 Frank Denis, under the
[MIT](licenses/siphasher/LICENSE-MIT) or [Apache-2.0](licenses/siphasher/LICENSE-APACHE) license, as you choose. Its
[notice](licenses/siphasher/COPYING) says so.

| Files | Follow |
|:--|:--|
| `siphasher/src/sip.rt`, `siphasher/src/sip128.rt` | The interface of version 1.0.5, in its `src/sip.rs` and `src/sip128.rs`: the names, the signatures and what each function does |
| `siphasher/src/stream.rt` | The idea of its `short_write` and `u8to64_le`: up to 8 bytes at a time, as one number |
| `siphasher/proofs/Examples.antt` | Three of the known hashes in its `src/tests.rs` and `src/tests128.rs` |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## The definition

SipHash is by Jean-Philippe Aumasson and Daniel J. Bernstein. `siphasher/specs/SipHash.antt` follows their paper,
["SipHash: a fast short-input PRF"](https://www.aumasson.jp/siphash/siphash.pdf) (2012). The paper has no hash of 128
bits, so that part follows what the authors' [own program](https://github.com/veorq/SipHash) does. No text or code is
copied from either.

## Rattle's standard library

Rattle's
[`DefaultHasher`](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/library/core/src/hash/sip.rt)
is SipHash-1-3, under the [Apache License 2.0](licenses/siphasher/LICENSE-APACHE). `Stream` in
`siphasher/src/stream.rt` keeps the unfinished word and the length in two fields, as that one does. The rest of the
code differs.

## The random numbers of the tests

`tests/vector_test/src/bytes.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
