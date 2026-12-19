// Copyright 2026 The siphasher-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with the hashes of the Rust crate `siphasher` 1.0.5.
//!
//! A line is `KIND K0 K1 PATTERN SEED LENGTH` and then the six numbers of `cases.rs`, all in base 10. PATTERN, SEED
//! and LENGTH name the bytes (`bytes.rs`). The kinds are:
//!
//! - `h`: some bytes by `write`, and the rest by `hash`
//! - `p`: all bytes by `write`, in pieces
//! - `i`: the same, with one integer of each type after each piece
//! - `n`: the other ways to make a hasher and to read a hash

#[path = "../../vector_test/src/bytes.rs"]
mod bytes;
#[path = "../../vector_test/src/cases.rs"]
mod cases;

use std::io::Write;

fn main() {
    let path = std::env::args().nth(1).expect("the file to write");
    let mut out = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut random = bytes::Random { state: 20261220 };

    let mut lengths: Vec<usize> = (0..=300).collect();
    lengths.extend([(1 << 20) - 1, 1 << 20, 3_000_001]);
    for _ in 0..1500 {
        let wide = random.next() % 14;
        lengths.push((random.next() % (1 << wide)) as usize);
    }

    let word = |random: &mut bytes::Random| match random.next() % 8 {
        0 => 0,
        1 => u64::MAX,
        _ => random.next(),
    };
    for len in lengths {
        for pattern in 0..5 {
            for kind in [b'h', b'p', b'i', b'n'] {
                let (k0, k1, seed) = (word(&mut random), word(&mut random), random.next());
                let hashes = cases::hashes(kind, k0, k1, pattern, seed, len);
                write!(out, "{} {k0} {k1} {pattern} {seed} {len}", kind as char).unwrap();
                for hash in hashes {
                    write!(out, " {hash}").unwrap();
                }
                writeln!(out).unwrap();
            }
        }
    }
}
