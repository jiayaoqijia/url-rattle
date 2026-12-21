---
name: url-rattle
description: Parse and inspect a restricted absolute HTTP or HTTPS URL with the verified Rattle url library, or work on its contracts and tests.
---

Read README.md and SOUNDNESS.md in the url-rattle checkout. Keep the compiler at the pinned revision and add
`@url_rattle//url` to the client's Bazel dependencies when using a sibling checkout.

Use `url::Url::parse(input)` and handle `Err` for both unsupported and invalid input. Use `as_str()` for the stable
representation. Access `scheme()`, `host_str()`, `path()`, `query()` and `fragment()` without decoding escapes.
Keep absent query or fragment components distinct from empty ones. Do not infer that a URL is safe to fetch.
This project is unaudited research.

For changes, update the model from the standard and retain totality, the exact error contract and replay law.
Follow the README quickstart on x86-64 Linux and check the full build, example and comparison count.
