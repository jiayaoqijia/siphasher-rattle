// Copyright 2026 The siphasher-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The hashes of one line of the test file. tests/oracle compiles this file too, against the Rust crate, so both
// programs make the same calls.

use crate::bytes;
use siphasher::sip;
use siphasher::sip128;
use siphasher::sip128::Hasher128;
use std::hash::Hasher;

fn key_of(k0: u64, k1: u64) -> [u8; 16] {
    let mut key = [0u8; 16];
    for i in 0..8 {
        key[i] = (k0 >> (8 * i)) as u8;
        key[8 + i] = (k1 >> (8 * i)) as u8;
    }
    key
}

/// SipHash-1-3, SipHash-2-4, and both halves of the hash with 128 bits for each.
pub fn hashes(kind: u8, k0: u64, k1: u64, pattern: u64, seed: u64, len: usize) -> [u64; 6] {
    let data = bytes::bytes(pattern, seed, len);
    let cuts = bytes::cuts(seed, len);
    if kind == b'n' {
        return defaults(k0, k1, &data);
    }
    let mut short13 = sip::SipHasher13::new_with_keys(k0, k1);
    let mut short24 = sip::SipHasher24::new_with_keys(k0, k1);
    let mut wide13 = sip128::SipHasher13::new_with_keys(k0, k1);
    let mut wide24 = sip128::SipHasher24::new_with_keys(k0, k1);
    if kind == b'h' {
        let first = cuts[0];
        short13.write(&data[..first]);
        short24.write(&data[..first]);
        wide13.write(&data[..first]);
        wide24.write(&data[..first]);
        let a = wide13.hash(&data[first..]);
        let b = wide24.hash(&data[first..]);
        return [short13.hash(&data[first..]), short24.hash(&data[first..]), a.h1, a.h2, b.h1, b.h2];
    }
    let mut from = 0;
    for &to in &cuts {
        short13.write(&data[from..to]);
        short24.write(&data[from..to]);
        wide13.write(&data[from..to]);
        wide24.write(&data[from..to]);
        if kind == b'i' {
            bytes::integers(&mut short13, seed ^ to as u64);
            bytes::integers(&mut short24, seed ^ to as u64);
            bytes::integers(&mut wide13, seed ^ to as u64);
            bytes::integers(&mut wide24, seed ^ to as u64);
        }
        from = to;
    }
    let (a1, a2) = wide13.finish128().as_u64();
    let (b1, b2) = wide24.finish128().as_u64();
    [short13.finish(), short24.finish(), a1, a2, b1, b2]
}

/// The other ways to make a hasher and to read a hash.
fn defaults(k0: u64, k1: u64, data: &[u8]) -> [u64; 6] {
    let key = key_of(k0, k1);
    let short = sip::SipHasher::new_with_key(&key);
    let wide = sip128::SipHasher::new_with_key(&key);
    assert!(short.key() == key && wide.key() == key);
    assert!(short.keys() == (k0, k1) && wide.keys() == (k0, k1));
    let mut zero = sip::SipHasher::new();
    zero.write(data);
    let mut plain = sip128::SipHasher13::default();
    plain.write(data);
    let hash = wide.hash(data);
    let number = u128::from(hash);
    assert!(sip128::Hash128::from(number) == hash);
    let bytes = plain.finish128().as_bytes();
    let mut high = 0;
    for i in 0..8 {
        high |= (bytes[8 + i] as u64) << (8 * i);
    }
    [short.hash(data), zero.finish(), number as u64, (number >> 64) as u64, plain.finish(), high]
}
