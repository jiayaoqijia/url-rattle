# Credits and licenses

The implementation, state model, proofs and test generator are original to this project under GPL-3.0-only.

- The [WHATWG URL Standard](https://github.com/whatwg/url/blob/a08ef586d5425254f5555838ab91ef80445b5843/url.bs)
  is the reference for parsing and serialization. This repository does not redistribute its text.
- [url 2.5.9](https://crates.io/crates/url/2.5.9) by the rust-url developers supplies the reference API.
  Cargo fetches it separately for comparisons and benchmarks. Its license is
  [MIT](licenses/url/LICENSE-MIT) or [Apache-2.0](licenses/url/LICENSE-APACHE).
  The library itself uses no Rust parser or downloaded data table.
- [Rattle and AnTT](https://github.com/anthropics/rattle) are separate build dependencies.
  See the [pinned checkout](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56)
  for their licenses.
