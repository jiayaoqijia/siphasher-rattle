// Copyright 2026 The siphasher-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times hashes and a map. This file also compiles against the Rust crate `siphasher`, with which it compares: see
// README.md.

use siphasher::sip::{SipHasher13, SipHasher24};
use siphasher::sip128;
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};
use std::hint::black_box;
use std::time::Instant;

fn numbers(count: usize) -> Vec<u64> {
    let mut out: Vec<u64> = Vec::new();
    let mut state: u64 = 20261220;
    for _ in 0..count {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        out.push(state ^ state >> 32);
    }
    out
}

fn line(name: &str, best: u64, rounds: u64) {
    let hundredths = best * 100 / rounds;
    println!("{:<34} {:>8}.{:02} ns", name, hundredths / 100, hundredths % 100);
}

// The best of 9 runs.
fn bytes(len: usize, rounds: usize) {
    let mut data: Vec<u8> = Vec::new();
    for number in numbers(len) {
        data.push(number as u8);
    }
    let mut best13 = u64::MAX;
    let mut best24 = u64::MAX;
    let mut wide13 = u64::MAX;
    let mut sum: u64 = 0;
    let (k0, k1) = black_box((1, 2));
    for _ in 0..9 {
        let start = Instant::now();
        for _ in 0..rounds {
            sum = sum.wrapping_add(SipHasher13::new_with_keys(k0, k1).hash(black_box(&data)));
        }
        best13 = best13.min(start.elapsed().as_nanos() as u64);
        let start = Instant::now();
        for _ in 0..rounds {
            sum = sum.wrapping_add(SipHasher24::new_with_keys(k0, k1).hash(black_box(&data)));
        }
        best24 = best24.min(start.elapsed().as_nanos() as u64);
        let start = Instant::now();
        for _ in 0..rounds {
            sum = sum.wrapping_add(sip128::SipHasher13::new_with_keys(k0, k1).hash(black_box(&data)).h1);
        }
        wide13 = wide13.min(start.elapsed().as_nanos() as u64);
    }
    black_box(sum);
    println!("{} bytes", len);
    line("  SipHash-1-3", best13, rounds as u64);
    line("  SipHash-2-4", best24, rounds as u64);
    line("  SipHash-1-3, 128 bits", wide13, rounds as u64);
}

// `write` of 13 bytes at a time, so that no piece starts at a whole word for long.
fn pieces(rounds: usize) {
    let mut data: Vec<u8> = Vec::new();
    for number in numbers(13 * 64) {
        data.push(number as u8);
    }
    let mut best = u64::MAX;
    for _ in 0..9 {
        let mut sum: u64 = 0;
        let start = Instant::now();
        for _ in 0..rounds {
            let mut hasher = SipHasher13::new();
            let data = black_box(&data);
            for i in 0..64 {
                hasher.write(&data[13 * i..13 * i + 13]);
            }
            sum = sum.wrapping_add(hasher.finish());
        }
        best = best.min(start.elapsed().as_nanos() as u64);
        black_box(sum);
    }
    line("write, 13 bytes at a time, each", best, rounds as u64 * 64);
}

fn integers(rounds: usize) {
    let keys = numbers(1024);
    let mut best32 = u64::MAX;
    let mut best64 = u64::MAX;
    for _ in 0..9 {
        let mut sum: u64 = 0;
        let start = Instant::now();
        for _ in 0..rounds {
            for &key in black_box(&keys) {
                let mut hasher = SipHasher13::new();
                hasher.write_u32(key as u32);
                sum = sum.wrapping_add(hasher.finish());
            }
        }
        best32 = best32.min(start.elapsed().as_nanos() as u64);
        let start = Instant::now();
        for _ in 0..rounds {
            for &key in black_box(&keys) {
                let mut hasher = SipHasher13::new();
                hasher.write_u64(key);
                sum = sum.wrapping_add(hasher.finish());
            }
        }
        best64 = best64.min(start.elapsed().as_nanos() as u64);
        black_box(sum);
    }
    line("write_u32 and finish", best32, rounds as u64 * 1024);
    line("write_u64 and finish", best64, rounds as u64 * 1024);
}

fn map(rounds: usize) {
    let keys = numbers(10000);
    let mut fill = u64::MAX;
    let mut find = u64::MAX;
    for _ in 0..9 {
        let start = Instant::now();
        for _ in 0..rounds {
            let mut map: HashMap<u64, u32, BuildHasherDefault<SipHasher13>> = HashMap::default();
            for &key in &keys {
                map.insert(key, 1);
            }
            black_box(map.len());
        }
        fill = fill.min(start.elapsed().as_nanos() as u64);

        let mut map: HashMap<u64, u32, BuildHasherDefault<SipHasher13>> = HashMap::default();
        for &key in &keys {
            map.insert(key, 1);
        }
        let mut sum: u64 = 0;
        let start = Instant::now();
        for _ in 0..rounds {
            for key in &keys {
                if let Some(count) = map.get(key) {
                    sum += *count as u64;
                }
            }
        }
        find = find.min(start.elapsed().as_nanos() as u64);
        black_box(sum);
    }
    line("HashMap, 10,000 inserts, each", fill, rounds as u64 * 10000);
    line("HashMap, get", find, rounds as u64 * 10000);
}

pub fn all() {
    integers(2000);
    bytes(8, 1000000);
    bytes(15, 1000000);
    bytes(64, 500000);
    bytes(1024, 50000);
    bytes(1 << 20, 40);
    pieces(20000);
    map(40);
}
