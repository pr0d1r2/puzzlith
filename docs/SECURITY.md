# Security policy

## Reporting a vulnerability

Please report vulnerabilities privately, through GitHub's
[private vulnerability reporting](https://github.com/pr0d1r2/puzzlith/security/advisories/new),
not in a public issue. Include what you ran, what happened, and what you
expected. The puzzle, given, map, lens set or fill that reproduces it is
worth more than a description.

You will get an acknowledgement within a week. A fix, or a reason there
will not be one, follows as soon as the issue is understood.

## Supported versions

Fixes land on `main` and in the next release. The latest release is
supported.

## Threat model

puzzlith reads files written by other people: a fill from a session, a
map from a colleague, a lens set from the catalogue. All of it is
untrusted input:

- **Nothing in a file runs as code.** A puzzle only *names* a measure. An
  executable measure runs only when it is listed in your local allowlist,
  `$XDG_CONFIG_HOME/puzzlith/measures`, and its SHA-256 still matches the
  one recorded there. No puzzle, given, map or fill is ever read for a
  path, a command or code.
- **Allowlisted measures run constrained.** Each runs with a cleared
  environment, at background priority, under the timeout its allowlist
  line sets. Its JSON answer is parsed as untrusted input too: a malformed
  or out-of-range value is refused, naming the measure, the implementation
  and the input.
- **Parsers refuse, never panic.** Every file is limited to 16 MiB and a
  nesting depth of 64. Every parser is fuzzed in the gate, with the
  catalogue as its seed corpus.
- **Nothing in a fill is believed until a check verifies it.** An answer
  counts only after it is mapped back and checked against the original
  rules and target.
- **No network.** The core never opens a connection. `suggest` is the only
  module that may ever load a local model.

In scope:

- a file that makes puzzlith run code, read or write outside the paths
  you gave it, or start an executable that is not allowlisted;
- a file that crashes or hangs a parser;
- an answer that passes a check it should fail.

Out of scope: what an allowlisted executable does once you have listed
it. That executable is yours to trust.

One `unsafe` block exists: the call to `setpriority`, which lowers a
measure process's priority (`measure/process.rs`). It passes integers
only. Dependencies are listed in
[`THIRD-PARTY-NOTICES.md`](THIRD-PARTY-NOTICES.md), and `cargo deny`
checks their licences in the gate.
