// Copyright 2026 The url-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

use std::hint::black_box;
use std::time::Instant;
use url::Url;

fn measure(text: &str) {
    let mut best = u64::MAX;
    let rounds = 20000;
    for _ in 0..9 {
        let start = Instant::now();
        for _ in 0..rounds {
            black_box(Url::parse(black_box(text)).unwrap());
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    println!("{} bytes, {} ns/parse", text.len(), best / rounds);
}

pub fn all() {
    measure("HTTP://Example.org");
    measure("https://www.Example.org:8443/a/B//c%20d.json?x=Y&sort=desc#Title");
    let mut long = String::from("https://a.example/");
    for _ in 0..128 { long.push_str("Files/A%20B/"); }
    measure(long.as_str());
}
