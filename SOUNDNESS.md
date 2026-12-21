# What the proof covers

## Input and result

The public [parser](url/src/lib.rt) has no caller precondition. The [model](url/specs/Lib.antt) represents
strings as lists of UTF-8 bytes. Its partial parse function returns either one byte list or no value.
For each successful result the `parsed` clause identifies the serialized bytes exactly. For each error
the `failed` clause identifies absence. Since the result has only these alternatives, these clauses
also rule out rejecting an input that the model accepts. The error type has a single variant.

The normalizer starts three slash boundaries away from the path. Until those boundaries it folds ASCII
uppercase letters. At one remaining slash it inserts a slash before `?` or `#`, or at end of input.
The implementation replaces non-ASCII input bytes with NUL internally. Every state rejects NUL and the error
state is absorbing. A serializer for arbitrary Unicode or malformed strings is outside the API.

## Independent properties

[Replay and stability](url/specs/Laws.antt) are proved by cases on one byte and induction on the remaining
input. In particular, replaying the two bytes produced when a slash is inserted reaches the same next state.
This gives idempotence for the normalizer independently of validation. It follows that every accepted output
reparses to itself. The [example](example/src/main.rt) calls the actual parser twice and checks the result
contract for every string.

The [loop invariants](url/proofs/Invariants.antt) account for the emitted prefix and unprocessed suffix.
A second scan preserves the decision of the state machine and bounds the decimal port accumulator.
The component contracts use the standard library's first-match relation. They specify how to split the stored
text at delimiters, including the distinction between an absent part and an empty part.

## Correspondence with the standard

| [WHATWG reference](https://url.spec.whatwg.org/) | Choice in this subset |
|:--|:--|
| Scheme, special authority slashes and host | Require HTTP(S) and two slashes. Fold ASCII case. Accept a restricted domain syntax that excludes numeric last labels and IDNA prefixes. |
| Port | Allow only an already canonical, non-default decimal spelling. |
| Path start and path | Supply an empty path's slash. Reject segments that require shortening and bytes that need escaping. |
| Special query and fragment | Respect the first delimiters and reject bytes that would require percent encoding. |
| Serializer | Preserve path, query and fragment bytes including the spelling of percent escapes. |

This mapping was reviewed manually. The standard's prose and the Rust implementation are outside the
theorem. The tests sample correspondence. The model allows some inputs with validation warnings such as
a stray percent sign after an ordinary path byte. No percent decoding, DNS validity, resolution, equivalence
of origins or safety of following a link follows from successful parsing.

The Rust parser stores certain component offsets as `u32` and checks their conversion in
[parser.rs](https://docs.rs/crate/url/2.5.9/source/src/parser.rs). The Rattle model uses natural numbers.
For example, the query offset after an unusually long path may exceed the Rust limit. The model covers
that spelling under the usual resource assumptions. The comparisons use much smaller strings.

## Trusted boundary

Only a successful normal `bazel build //...` on the pinned x86-64 Linux toolchain counts. The result depends
on AnTT, the Rattle translation and standard library contracts, generated native code, runtime and hardware.
The proof assumes adequate memory and stack. The executable test harness, Rust oracle, benchmarks and
printing in `main` are outside the functional proof. There is no audit or production guarantee.
