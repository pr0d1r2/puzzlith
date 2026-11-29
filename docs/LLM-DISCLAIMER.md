# Built by an LLM, deliberately and in the open

This repository (code, spec, tests and prose) was written by
[Claude Code](https://claude.com/claude-code) running Anthropic's **Claude
Opus 5.5**, in spec-driven development sessions. Every commit carries a
`Co-Authored-By: Claude Opus 5.5` trailer. You can confirm it by comparing
`git log --format=%B | grep -c Co-Authored-By` with
`git rev-list --count HEAD`. A human owns every decision, reviews the
work, and is accountable for what ships.

That is the disclaimer. The rest of this file explains why it is a design
note rather than an apology, and what you can check for yourself.

## Why say it at all

An LLM writes plausible text, and plausible is not correct. A reader who
does not know how a repository was produced cannot judge how closely to
read it.

puzzlith makes the point sharper. It exists because a plausible analogy
between two problems is not a checked one: every lens has to name what it
drops and adds, and every answer is rechecked on the original problem. A
tool built on that idea while its own claims lived in prose would argue
against itself. So the standard here is the same as the tool's: **a claim
is believed when something checks it.**

## The method is spec-driven development

[`SPEC.md`](../SPEC.md) and one `SPEC.md` per module are the law, not a
description written afterwards. Together they hold:

- **88 invariants** (`V` rows): what must stay true.
- Tasks (`T` rows): what is decided and what is open.
- Bugs (`B` rows): each paired with the rule that now catches it.
- Research (`R` rows): dated sources, including the patent searches the
  licence rules require.

A rule and its checker land in the same change, because a rule with no
runner gates nothing. [`SPEC-PROMPT.md`](../SPEC-PROMPT.md) records how it
began: the owner's one-paragraph ask, the decisions taken in question
rounds, and the open questions those rounds closed.

The spec's format is checked by
[microlith](https://github.com/pr0d1r2/microlith) and its federation by
[sherd](https://github.com/pr0d1r2/sherd). So "the spec says so" is a
statement about a file that a tool parsed, not one that somebody skimmed.

## The guardrails are git hooks that also run on CI

Entering the dev shell (`nix develop` or `direnv allow`) points git at the
tracked hooks. They run [hk](https://github.com/jdx/hk) against one
definition of the gate. Each check was added in its own commit, and that
commit records the planted violation it refused.
[`ci.yml`](../.github/workflows/ci.yml) runs the same definition on three
platforms, so a laptop and a runner cannot disagree. The gate enforces:

- line coverage with a floor of 100%;
- a fuzz run of every parser;
- a byte-for-byte comparison of every command run twice;
- a mirror test committed with every module file.

## What a reader should check

1. **Does the gate run for you?** `nix develop`, then `hk check --all`. If
   a claim here is false, that is where it shows.
2. **Do the invariants have runners?** An invariant that nothing executes
   is exactly the kind of unchecked claim this project exists to remove.
3. **Do the catalogue reports match?** `catalogue/*.report` and
   [`catalogue/SCENARIOS.md`](../catalogue/SCENARIOS.md) are compared byte
   for byte with what `gather` prints.

## Accountability

The human named in [`LICENSE`](../LICENSE) is responsible for this code,
including the parts a model wrote and the parts nobody caught. "The LLM
wrote it" explains provenance. It never transfers responsibility.
