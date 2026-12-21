// Copyright 2026 The url-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

use url::Url;

fn main() {
    assert!(Url::parse("http://a/...%2e").unwrap().path() == "/...%2e");
    assert!(Url::parse("http://a/..%2e").is_err());
    assert!(Url::parse("http://a/.%").is_err());
    assert!(Url::parse("http://a/a%").unwrap().path() == "/a%");
    for bad in [
        "", "http", "http:/", "http://", "http:///a", "a/b", "//a", "htp://a", "ftp://a",
        "https://.a", "http://a.", "http://a..b", "http://a-", "http://-a", "http://a--b",
        "https://xn--bcher-kva", "http://0xa", "http://127.0.0.1", "http://[::1]",
        "http://a@b", "http://ü", "http://a/日", "http://a?#\0", "http://a/a\nb",
        "http://a:", "http://a:80", "https://a:443", "http://a:00", "http://a:01",
        "http://a:65536", "http://a:999999999999", "http://a:-1", "http://a:1a",
        "http://a/.", "http://a/b/../", "http://a/.?X", "http://a/..#x", "http://a/%2e/",
        "http://a/.%2E", "http://a/\\b", "http://a/?'", "http://a/#\u{60}", "http://a/ x",
    ] {
        assert!(Url::parse(bad).is_err());
    }
    let path = std::env::args().nth(1).unwrap();
    let mut passed = 0;
    for row in std::fs::read_to_string(&path).unwrap().lines() {
        let v: Vec<&str> = row.split('\t').collect();
        assert!(v.len() == 9);
        let u = Url::parse(v[0]).unwrap();
        assert!(u.as_str() == v[1]);
        assert!(u.scheme() == v[2]);
        assert!(u.host_str().unwrap() == v[3]);
        assert!(u.path() == v[4]);
        assert!(u.query().is_some() == (v[5] == "true"));
        assert!(u.query().unwrap_or("") == v[6]);
        assert!(u.fragment().is_some() == (v[7] == "true"));
        assert!(u.fragment().unwrap_or("") == v[8]);
        assert!(Url::parse(u.as_str()).unwrap().as_str() == u.as_str());
        passed += 1;
    }
    assert!(passed == 14669);
    println!("vector_test: {} passed, 0 failed", passed);
}
