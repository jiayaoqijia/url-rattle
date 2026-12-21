<p align="center"><img src="docs/logo.svg" width="112" alt="A colon, two slashes and a returning arrow" /></p>
<h1 align="center">url-rattle</h1>
<p align="center"><strong>Absolute HTTP and HTTPS URLs with a machine-checked round trip</strong><br />
A subset of <a href="https://docs.rs/url/2.5.9/url/struct.Url.html">url 2.5.9</a> in
<a href="https://github.com/anthropics/rattle">Rattle</a></p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/round%20trip-proved-18634b" alt="Round trip proved" /></a>
  <a href="#tests"><img src="https://img.shields.io/badge/Rust%20comparisons-14669-255da3" alt="14,669 Rust comparisons" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-unaudited-orange" alt="Unaudited research" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--only-blue" alt="GPL-3.0-only" /></a>
</p>
<p align="center">
  <a href="#quickstart">Quickstart</a> · <a href="#scope">Scope</a> · <a href="#formal-verification">Proofs</a> ·
  <a href="#design">Design</a> · <a href="#api">API</a> · <a href="#tests">Tests</a> · <a href="#benchmarks">Benchmarks</a>
</p>

> [!WARNING]
> This is unaudited research software. Keep it out of production. Rattle is a research preview.

The host loses its capital letters. The query keeps them. An empty path gains a slash.
Parse the result again and every byte stays in place.

```rust
use url::Url;

let u = Url::parse("HTTPS://ExAmple.NET?kit=A#B").unwrap();
assert!(u.as_str() == "https://example.net/?kit=A#B");
assert!(u.path() == "/");
assert!(u.query() == Some("kit=A"));
```

The [example](example/src/main.rt) proves the caller can reparse any successful result.
The [formal model](url/specs/Lib.antt) covers a restricted ASCII grammar.

## Quickstart

Use x86-64 Linux with Git, Cargo, rustup, Python 3 and Bazel 9.3.1. See the
[Rattle build guide](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md).
If you have already built that revision, start at the second clone in the same parent directory.

```bash
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496bb7566637d2bacf51c67d8c984d4e56
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

git clone https://github.com/jiayaoqijia/url-rattle.git
cd url-rattle
bazel build //...
bazel run //example
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/url.tsv)
bazel run //tests/vector_test -- "$PWD/tests/vectors/url.tsv"
```

Check for a zero build exit, `https://example.net/?kit=A#B` and `vector_test: 14669 passed, 0 failed`.

## Scope

| Part | Accepted here |
|:--|:--|
| Scheme | `http://` or `https://`, ignoring ASCII case |
| Host | One or more dot-separated labels starting with a letter. Later letters and digits may be separated by single internal hyphens. |
| Port | Optional decimal 0–65535 without leading zeros. Omit the default port, 80 for HTTP or 443 for HTTPS. |
| Path | Empty or starting with a slash. No single-dot or double-dot segments, backslash, caret, grave accent or braces. A percent sign must follow an ordinary non-dot byte or at least three dots in the segment. |
| Query and fragment | Optional, including empty. The first `?` before the first `#` starts the query. The fragment starts at the first `#`. No apostrophe in a query or grave accent in a fragment. |

Use visible ASCII without spaces, double quotes or angle brackets throughout. Escapes are preserved verbatim.
The parser does not require each percent sign to start a well-formed escape.

Relative resolution, file URLs, credentials, IP literals, IDNA, percent encoding, path shortening, setters
and recovery from malformed input are outside this port. Some valid URLs are deliberately rejected.
There is no claim of full WHATWG conformance.

## Formal verification

The [contracts](url/src/lib.rt) connect the implementation to a byte-level state machine.
The [replay lemma](url/specs/Laws.antt) proves that normalizing twice produces exactly the same bytes.

```mermaid
flowchart LR
    x["Input"] --> parse["Parse"]
    parse -->|Success| y["Serialized URL"]
    y --> replay["Parse again"]
    replay --> z["Serialized URL"]
    y --> equal{"Equal bytes"}
    z --> equal
    parse -->|Error| none["Model rejects"]
    style equal fill:#d3f9d8,stroke:#2b8a3e,color:#16213a
```

### What is proved

- For every input, success and error agree with the [model](url/specs/Lib.antt).
- On success the bytes match the model, and parsing them again gives the same result.
- The five component accessors obey their first-delimiter contracts.
- The library is checked for totality with no precondition on the input.

The mapping from the [URL Standard](https://url.spec.whatwg.org/) to this restricted grammar was reviewed
by hand. Agreement with Rust is tested. See [SOUNDNESS.md](SOUNDNESS.md) for assumptions and limits.

## Design

The first pass folds case until it reaches the path. The second recognizes the normalized text.
It keeps the port accumulator in range and distinguishes an ordinary path segment from one or two dots.

```mermaid
flowchart LR
    s["Scheme and //"] --> h["Host labels"]
    h --> p["Port"]
    h --> path["Path"]
    p --> path
    path --> q["Query"]
    path --> f["Fragment"]
    q --> f
    style path fill:#d3f9d8,stroke:#2b8a3e,color:#16213a
```

At `?` or `#` immediately after the authority, one input byte yields two output bytes. The proof shows
that replaying both bytes leaves the normalizer in the expected state.

## API

Add the `url_rattle` module by local path and depend on `@url_rattle//url`.
Use `url::Url::parse(&str)` to get `Result<Url, ParseError>`.
`ParseError::UnsupportedOrInvalid` covers every rejection.

| Method | Result |
|:--|:--|
| `as_str()` | Serialized URL |
| `scheme()` | Lowercase scheme without the colon |
| `host_str()` | Host without the port, as an option |
| `path()` | Path including its initial slash |
| `query()`, `fragment()` | Optional strings without their delimiter. `Some("")` and `None` are distinct. |

## Tests

The [Rust generator](tests/oracle/src/main.rs) uses `url = "=2.5.9"`. The
[Rattle test](tests/vector_test/src/main.rs) checks serialization, five components and reparsing.
All 14,669 comparisons passed, covering 14,400 combinations of URL parts, printable characters in
different positions, ports 80 and 443 with the opposite scheme and a long path.
Separate rejection assertions include unsupported but valid URLs, non-ASCII text, overflow and malformed input.

### Planted bugs

Seven independent changes each left an open contract goal on a normal build.

| Change | Contract that failed |
|:--|:--|
| Recognize `httq` in place of `http` | Scheme transitions |
| Allow underscore in place of hyphen | Host transitions |
| Reject port 65535 | Decimal port step |
| Treat two dots as an ordinary segment before a delimiter | Path transitions |
| Add 31 when folding uppercase | Output bytes |
| Insert the slash before `!` in place of `?` | Output and next state |
| Read the fragment after `?` | First fragment separator |

## Benchmarks

Run `bazel run //bench` and `(cd bench/rust && cargo run --release)` on the same Linux host.
The [shared loop](bench/src/times.rs) measures parsing and dropping a URL, best of nine batches
of 20,000 calls. These are sample times from a shared x86-64 VM.

| Input bytes | Rattle ns/parse | Rust ns/parse |
|--:|--:|--:|
| 18 | 167 | 570 |
| 64 | 552 | 843 |
| 1,554 | 13,906 | 9,693 |

The Rust parser supports a much wider grammar. Timings vary with workload and host load.

## AI skill

Use [SKILL.md](skills/url-rattle/SKILL.md) or the [local plugin](.claude-plugin/plugin.json)
for client code, proof changes and test instructions.

## Security

Read the [security policy](SECURITY.md) before reporting a concern. Successful parsing cannot establish
that a destination is safe. Apply independent resource limits.

## Contributing and license

See [CONTRIBUTING.md](CONTRIBUTING.md) and [third-party notices](THIRD_PARTY.md).
Licensed under [GPL-3.0-only](LICENSE).
