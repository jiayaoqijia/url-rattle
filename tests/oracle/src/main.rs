// Copyright 2026 The url-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

use std::io::{BufWriter, Write};
use url::Url;

fn main() {
    let mut file = BufWriter::new(std::fs::File::create(std::env::args().nth(1).unwrap()).unwrap());
    let mut count = 0;
    let mut emit = |source: &str| {
        let u = Url::parse(source).unwrap();
        let q = u.query().unwrap_or("");
        let f = u.fragment().unwrap_or("");
        writeln!(file, "{source}\t{}\t{}\t{}\t{}\t{}\t{q}\t{}\t{f}", u.as_str(),
            u.scheme(), u.host_str().unwrap(), u.path(), u.query().is_some(), u.fragment().is_some()).unwrap();
        count += 1;
    };
    for scheme in ["http", "HTTPS", "HttP", "hTtPs"] {
        for host in ["A", "Example.ORG", "x4.Y9", "A-B.C-3.io", "localhost"] {
            for port in ["", ":0", ":1", ":8080", ":65535"] {
                for path in ["", "/", "/A//B/", "/.git", "/.../..x", "/a%20b", "//", "/x%2F", "/a;b=c"] {
                    for query in ["", "?", "?A=B&x=1", "??a/%2E"] {
                        for fragment in ["", "#", "#A?B", "#x#y%20"] {
                            emit(&format!("{scheme}://{host}{port}{path}{query}{fragment}"));
                        }
                    }
                }
            }
        }
    }
    for b in 33..=126u8 {
        if ![34, 60, 62].contains(&b) {
            if ![92, 94, 96, 123, 125].contains(&b) { emit(&format!("http://X/a{}B", b as char)); }
            if b != 39 { emit(&format!("http://X/?a{}B", b as char)); }
            if b != 96 { emit(&format!("http://X/#a{}B", b as char)); }
        }
    }
    emit("https://A:80");
    emit("http://a:443");
    emit(&format!("https://example.org/{}", "A//b%20".repeat(4096)));
    println!("{count} Rust vectors");
}
