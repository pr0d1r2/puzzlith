# puzzlith

[![CI](https://github.com/pr0d1r2/puzzlith/actions/workflows/ci.yml/badge.svg)](https://github.com/pr0d1r2/puzzlith/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/puzzlith.svg)](https://crates.io/crates/puzzlith)
[![docs.rs](https://img.shields.io/docsrs/puzzlith)](https://docs.rs/puzzlith)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![edition 2024](https://img.shields.io/badge/edition-2024-000000?logo=rust&logoColor=white)](Cargo.toml)
[![MSRV 1.95](https://img.shields.io/badge/MSRV-1.95-000000?logo=rust&logoColor=white)](Cargo.toml)
[![coverage floor 100%](https://img.shields.io/badge/coverage_floor-100%25-brightgreen)](.coverage)
[![gate hk](https://img.shields.io/badge/gate-hk-6E4AFF)](hk.pkl)
[![nix flake](https://img.shields.io/badge/nix-flake-5277C3?logo=nixos&logoColor=white)](flake.nix)
[![built with Claude Code](https://img.shields.io/badge/built_with-Claude_Code-D97757)](https://claude.com/claude-code)
[![built with SDD](https://img.shields.io/badge/built_with-spec--driven_development-D97757)](SPEC.md)

Read [LLM-DISCLAIMER](docs/LLM-DISCLAIMER.md) first.

Write a problem down as a puzzle, map it onto a puzzle you already know how
to solve, and have every step of the analogy checked.

A hard problem is often an easy one in disguise: exam timetabling is graph
colouring, and Sudoku is exact cover. The step that matters is spotting the
disguise, and that step usually happens in someone's head, on a whiteboard
or in a chat, where nobody checks it. A wrong analogy looks as convincing
as a right one.

puzzlith gives that step a strict text notation and a checker:

- A **puzzle** (`.puz`) states the pieces (sorts), the data (`given`), the
  gaps to fill (`find`), the rules, the goal and a target that says when an
  answer is good enough.
- A **lens** is a mapping (`.map`) to another puzzle. It lists every
  element, relation and rule it carries across, and names everything it
  **drops** and **adds**. Nothing is implied.
- `puzzlith` checks the puzzle, the data and the mapping. It writes one
  brief per lens for whoever solves it: a person, a solver, another tool
  or a model. Then it maps each answer back and checks it against the
  **original** rules and target.

The tool never guesses. It does not search for mappings, infer missing
parts or combine verdicts into one score. Every output follows
mechanically from the input files: the same files in give byte-identical
output. No LLM runs inside it. Whoever answers a brief may use anything.
The answer is still checked.

## Example

Four kids at a party, two tables, and quarrelling kids must sit apart.
Each kid also has a noise level, and no table may get too loud:

```text
puzzlith 1
puzzle party-tables
  sort Kid
  sort Table
  given Quarrel(Kid, Kid)
  given noise: Kid -> Int
  find seat: Kid -> Table
  rule apart: forall a: Kid, b: Kid. Quarrel(a, b) => seat(a) != seat(b)
  measure loudness: (Kid -> Table) -> Int exact by group-max-noise
  goal seat
  target loudness(seat) <= 6
```

That is graph colouring with a noise budget on top. The lens says so, and
says out loud what it leaves behind:

```text
puzzlith 1
map party-tables -> graph-colouring
  sort Kid => Node
    elements ana => n1, ben => n2, cai => n3, dan => n4
  sort Table => Colour
    elements red => one, blue => two
  given Quarrel => Edge
  find seat => paint
  rule apart => differ
  drops noise, loudness
  adds none
```

```console
$ puzzlith check catalogue/party-to-colouring.map
keeps Kid, Table, Quarrel, seat, apart
drops noise, loudness
adds none
direction relaxation
```

Dropping the noise makes the lens a *relaxation*: any seating that works
for the party also colours the graph, but not every colouring is quiet
enough. So an answer to the lens still has to pass the original target.
`split` writes the colouring brief (the lens puzzle and its translated
data, nothing of the party). Someone colours the graph. `gather` maps the
colouring back to seats and checks it against the party's own rules:

```console
$ puzzlith split catalogue/party.lenses catalogue/party.given briefs/
$ puzzlith gather catalogue/party.lenses catalogue/party.given catalogue/party.results
puzzlith 1
report party-tables
  lens colouring
    via party-to-colouring.map
    checked party-tables
    direction relaxation
    keeps Kid, Table, Quarrel, seat, apart
    drops noise, loudness
    adds none
    answered seat
    rule apart holds
    target loudness(seat) <= 6 pass exact single step 1 at loudness(seat) = 5
    resolved
  conflicts none
  dominates none
  exit 0
```

The [catalogue scenarios](catalogue/SCENARIOS.md) page shows every lens set
in [`catalogue/`](catalogue/) the same way: Sudoku as exact cover, exam
timetabling as colouring, and lenses that fail their target on purpose. The
test suite writes that page from real runs, so it cannot drift.

## Status

Early: 0.1.0 is the first release, and the notation and the interface may
still change. Every command below works and is tested. Line coverage has a
floor of 100%, and every parser is fuzzed.

| Command | What it does |
| --- | --- |
| `check <x.puz> [<x.given>]` | a puzzle is well formed; its data fits it |
| `check <m.map>` | a mapping holds: what it keeps, drops and adds, and its direction |
| `check --deep <size> <models> <m.map>` | also compares mapped rules on small models by a bounded solver |
| `check --cross <dir>` | every implementation of every measure agrees within its declared exactness |
| `fmt [--check] <file>` | canonical layout, idempotent |
| `split <l.lenses> <x.given> <out-dir>` | one brief per lens |
| `gather <l.lenses> <x.given> <results-dir>` | maps answers back, checks them on the original, prints the report |
| `synth <x.puz> <size> <seed> <out-dir>` | synthetic data with a planted answer, byte-identical per seed |
| `extend <m.map>` | an extension skeleton from the map's adds |
| `show <m.map>` | source and target side by side |
| `suggest <x.puz> <catalogue-dir>` | up to 3 catalogue puzzles that look similar: a hint, never read by a check |

Exit codes: `0` ok, `1` refused, `2` bad input. `gather` returns the first
of these that applies: `2` bad input, `1` refused, `4` impossible, `0`
resolved, `5` undecided, `3` unresolved. Every refusal names the file, the
line and the reason.

## Install

From crates.io, with Rust 1.95 or newer:

```sh
cargo install puzzlith
```

With nix:

```sh
nix run github:pr0d1r2/puzzlith -- help
```

To build the latest `main` instead:

```sh
cargo install --git https://github.com/pr0d1r2/puzzlith puzzlith
```

## Documentation

- [The notation](docs/NOTATION.md): every file kind, its grammar and an
  example.
- [Using puzzlith](docs/USAGE.md): the split, solve and gather loop, the
  report, exit codes, and measures run as allowlisted processes.
- [Catalogue scenarios](catalogue/SCENARIOS.md): every shipped lens set,
  run.
- `puzzlith help`: every command form.
- [Patent considerations](docs/PATENTS.md): how techniques are screened
  against patents, and what the screens found.
- [Contributing](docs/CONTRIBUTING.md), [security](docs/SECURITY.md), the
  [code of conduct](docs/CODE_OF_CONDUCT.md), the
  [changelog](CHANGELOG.md) and the
  [third-party notices](docs/THIRD-PARTY-NOTICES.md).

The design lives in [`SPEC.md`](SPEC.md) and one `SPEC.md` per module
directory. They are written in a compressed notation that
[`docs/CONTRIBUTING.md`](docs/CONTRIBUTING.md#reading-the-spec) explains.
[`SPEC-PROMPT.md`](SPEC-PROMPT.md) is the original brief and decision log,
kept as history. Where it and a `SPEC.md` disagree, the spec wins.

## License

[MIT](LICENSE)
