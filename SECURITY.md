# Security

Keep this unaudited research library out of production. Send security concerns through
[private reporting](https://github.com/jiayaoqijia/url-rattle/security/advisories/new).
Include a minimal synthetic input, expected and observed output, and the relevant revision.
Remove secrets, personal data, tokens, internal hostnames and live links. Keep sensitive details out of public issues.

The parser does no networking. Parsing a string establishes no trust in its destination. Other components may
decode escapes or normalize a URL differently. Never use this subset alone for redirect, origin or network
access decisions. Place independent bounds on input and resource usage. Allocation and stack failure can abort
a program. See the [proof boundary](SOUNDNESS.md).
