# Contributing

Report potential vulnerabilities [privately](SECURITY.md). Use synthetic URLs in issues and examples.

1. Identify the relevant [URL Standard](https://url.spec.whatwg.org/) state and check the [scope](README.md#scope).
2. Add an accepted example to the Rust generator or a rejection to the Rattle test. Explain any change in scope.
3. Keep all caller guarantees and prove any new transitions, loop invariants and normalization laws.
4. Run the [quickstart](README.md#quickstart) on x86-64 Linux. Include the full build exit status and test count.
   A trial target cannot establish a proof verdict.
5. For speed changes, run both timing drivers on the same machine.

Please contribute under GPL-3.0-only and include the source and license for any incorporated material.
