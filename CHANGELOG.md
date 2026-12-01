# Changelog

All notable changes to this project are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project
uses [Semantic Versioning](https://semver.org/). Before 1.0, a minor
version may change the notation or the interface.

## [Unreleased]

### Added

- `docs/PATENTS.md`: how techniques are screened against patents, and
  what the screens found.
- `docs/PATENT-CLAIMS.md`: claim 1 of every live or pending patent the
  screens found, element by element against the code.

## [0.1.0] - 2026-11-29

First release.

### Added

- The notation, version line `puzzlith 1`: puzzles (`.puz`), data
  (`.given`), lenses (`.map`), lens sets (`.lenses`), answers (`.fill`),
  no-answer claims (`.none`) and reports (`.report`).
- `puzzlith check`, for puzzles, data and maps, with `--deep` (a bounded
  comparison of mapped rules on small models) and `--cross` (every measure
  implementation agrees).
- `puzzlith fmt`, `split`, `gather`, `synth`, `extend`, `show` and
  `suggest`.
- Measures: the built-in `group-max-<f>`, `tanimoto-<R>`, `passing-<R>`
  and `interval-iou`, and executables listed in a local allowlist with a
  content hash, exactness, ladders and cross checks.
- A starter catalogue: party seating and exam timetabling as graph
  colouring, Sudoku as exact cover, molecules as atom spheres, spans as
  pairing, and a slot board as a generic choice. Each has its expected
  report.

[Unreleased]: https://github.com/pr0d1r2/puzzlith/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/pr0d1r2/puzzlith/releases/tag/v0.1.0
