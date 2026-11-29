HISTORICAL INPUT

> **Read this first.** This is the original prompt and decision log
> (D1-D58), kept as written. [`SPEC.md`](SPEC.md) supersedes it wherever
> they differ. Since it was written:
>
> - the project was renamed `puzzle-notation` → `puzzlith`: the crate, the
>   binary and the version line `puzzlith 1`;
> - the `suggest` companion became `puzzlith suggest` inside the one crate
>   (SPEC.md B1, T19);
> - the repository, planned as local-only (D23), is public (SPEC.md §C).
>
> "Local." after a decision means it applies to this project only and is
> not proposed upstream to paradigm. Round numbers and gap-round numbers
> differ, and a gap round without a heading appears as a round named for
> its topic. [docs/CONTRIBUTING.md](docs/CONTRIBUTING.md#reading-the-spec)
> explains the other terms.

Paradigm: paradigm d771b5a (no tag yet). At that commit the seed is only
a spec (`seed/SPEC.md`, no flake app), so this repository starts by hand,
one stage at a time, as the paradigm's README says under "Trying it".
This file states only the product and its deviations.

An agent drafted this file on 2026-11-26 from the owner's one-paragraph
ask (decision 1). Every line past decision 1 is a proposal until the owner
answers it in a gap round.

# puzzle-notation

A small, strict text notation for writing any problem down as a puzzle
(pieces, relations, rules, gaps to fill, and a deterministic target that
says when the gaps are filled well enough), and for writing an explicit
mapping from one puzzle to another. A Rust tool checks all of it: that a
puzzle is well formed, that a proposed fill meets its target, and that a
mapping really carries the structure across, listing exactly what it
keeps, what it drops and what it adds.

# Problem and goals

A hard problem is often an easy problem in disguise: exam timetabling is
graph colouring, Sudoku is exact cover, Tower of Hanoi is a Gray code. The
step that matters is seeing the disguise, and today that step lives in a
head, a whiteboard or a chat, where nobody can check it. A wrong analogy
looks exactly as convincing as a right one.

The owner wants:

- one notation that can state a problem from any domain as a puzzle,
  with nothing left implicit
- a way to write "problem A is problem B under this renaming" as a file,
  and have a tool say whether that holds
- "similar enough but different" made precise: a mapping may lose or add
  structure, but it must say so, line by line, and the tool must agree
- inference free, as far as possible (decision 2): the tool checks what
  is written; it does not guess, search for or suggest analogies
- one framework for every case with gaps to fill (decision 8): a puzzle
  states its gaps and a vector-like target, each component computed by
  deterministic code, so "resolved" is a result, not an opinion
- many angles on one problem (decision 9): reframe the problem at hand
  through several similar-problem lenses, solve each lens in its own
  session, map each result back, and compile a similarity vector per
  lens, all by deterministic code
- an implementation in Rust (decision 1)

# Naming

- `puzzle-notation`: the directory name the owner chose. Says what it is.
  Not a `-lith` name (decision 17).
- Availability, 2026-11-26:
  - GitHub `pr0d1r2/puzzle-notation`: free
    (`gh repo view pr0d1r2/puzzle-notation` fails with "Could not
    resolve").
  - `gh search repos "puzzle notation"`: 0 results.
  - crates.io `puzzle-notation`: free (`/api/v1/crates/puzzle-notation`
    returns 404).
  - crates.io `puzzlenotation`: free (same check, 404).
- Rejected: `analogize` (crates.io returns 200, taken; same check).

# Survey (2026-11-26)

Recount each with
`gh repo view <repo> --json stargazerCount,pushedAt,licenseInfo`.

- Structure-Mapping Engine (Falkenhainer, Forbus and Gentner, 1989): the
  classic account of analogy as a mapping that preserves relations, not
  surface attributes. Open implementations are small and old:
  `svdm/SME-clj` has 12 stars, last push 2011-02-23; `slburson/SME4` has
  5, last push 2023-10-30. SME *finds* mappings by scoring; this tool only
  *checks* mappings a human wrote. That difference is decision 2.
- Copycat (Hofstadter and Mitchell): analogy-making by stochastic search.
  `fargonauts/copycat` has 129 stars, last push 2025-04-23. Inference
  heavy by design; the opposite of this tool.
- egg (`egraphs-good/egg`, Rust): equality saturation over e-graphs, 1,874
  stars, last push 2026-09-28. Proves two terms equal under rewrite
  rules. Close in spirit (structure-preserving rewrites) but works on
  terms, not on whole problem statements, and it searches.
- Catlab.jl (`AlgebraicJulia/Catlab.jl`): applied category theory, 734
  stars, last push 2026-11-24. Its schemas and functors are the
  mathematical form of "a puzzle" and "a mapping". Julia, and far broader
  than this tool. The notation borrows the idea (a mapping is a
  structure-preserving functor), not the library.
- TRIZ: a catalogue of inventive principles for recasting engineering
  problems. `gh search repos TRIZ --sort stars` returns no tool for it in
  its top 3 (an AUR helper, an ideation skill, a fiction mapper). It is a
  checklist, not a checked notation.
- Pólya, "How to Solve It" (1945): "do you know a related problem?" is the
  heuristic this tool makes checkable.

## Extended 2026-11-27: modelling languages, mappings, Rust crates

Recount repositories as above; recount crates with
`curl -s -H 'User-Agent: survey-script' https://crates.io/api/v1/crates/<name>`
(recent is about 90 days; a 404 means no such crate).

Closest prior art, any language:

- Essence and Conjure (`conjure-cp/conjure`, Haskell): 120 stars, last
  push 2026-11-12, BSD-3-Clause style. Essence has `given` (parameters,
  data in separate `.param` files), `find` and `such that`; this
  notation's `given`/`find` split follows it (decision 45). Conjure
  refines one spec into several models by built-in rules, translates
  data down (`translate-parameter`) and answers back up
  (`translate-solution`). Every refinement is meant to be equivalent and
  goes only downward; mappings are not written or checked one by one,
  and nothing lists drops or adds. Its refinements look like one kind of
  lens: exact, representation-changing.
- conjure-oxide (`conjure-cp/conjure-oxide`, Rust): 28 stars, last push
  2026-11-27, MPL-2.0 by its LICENSE file; none of its crates is on
  crates.io (`conjure-cp`: 404). A rewrite engine from Essence to
  solvers, not a mapping checker. The closest Rust project.
- Specware (`KestrelInstitute/Specware`): 29 stars, last push
  2022-02-25, BSD-2-Clause. Spec morphisms rename symbols and turn axioms
  into proof obligations, the classical form of decision 10's "same
  formula after renaming". No data, no answers, no drops or adds;
  inactive.
- Hets (`spechub/Hets`): 64 stars, last push 2025-10-07, GPL-2.0.
  Checked translations between specifications and logics; proof
  oriented, no answers mapped back. Copyleft, so idea only (decision 44).
- TLA+ (`tlaplus/tlaplus`): 3,309 stars, last push 2026-11-26, MIT.
  Refinement mappings (`INSTANCE ... WITH`) checked by TLC, for state
  machines, not for answers.
- MiniZinc (`MiniZinc/libminizinc`): 706 stars, last push 2026-11-25,
  MPL-2.0. Solver-independent modelling; its checker models re-check
  every solver answer, prior art for decision 6. No mappings between
  models.
- Alloy (`AlloyTools/org.alloytools.alloy`): 894 stars, last push
  2026-06-11, MIT by its LICENSE file. Sorts and relations with bounded
  checking through SAT, the shape of decision 37's oracle.
- clingo (`potassco/clingo`): 866 stars, last push 2026-11-26, MIT; a
  solver language without mappings.
- RPX (arXiv 2611.15035, 2026-11-11): checks agent-made MILP
  reformulations in exact arithmetic, both ways, mapping answers back;
  certified all 240 MIPLIB 2017 instances. MILP only, no notation, no
  code found. The closest current work.
- EquivaMap (arXiv 2502.14760, ICML 2025): an LLM proposes a variable
  mapping between two optimisation models and a light check confirms
  it. The proposer is untrusted and the checker decides, as in
  decision 33.

Rust crates that may serve as dependencies (licence in brackets):

- Solvers: `pumpkin-solver` 0.5.0, 21,705 recent, proof logging [MIT OR
  Apache-2.0]; `huub` 100.1.0 [MPL-2.0]; `z3` 0.25.0, 854,800 recent
  [MIT]; `varisat` 0.2.2, last release 2020 [MIT/Apache-2.0];
  `splr` 0.19.0 [MPL-2.0]; `rustsat` 0.7.5 [MIT].
- Canonical forms: `canonical-form` 0.12.0, pure Rust [MIT];
  `nauty-pet` 0.15.0, nauty through FFI [Apache-2.0].
- Exact numbers: `num-rational` 0.4.2 with `num-bigint` 0.5.1
  [MIT/Apache-2.0]; `dashu-ratio` 0.6.1 [MIT OR Apache-2.0]. Rejected as
  copyleft: `rug` [LGPL-3.0+], `malachite` [LGPL-3.0-only].
- Intervals and sums: `inari` 2.0.0 [MIT]; `xsum` 0.1.6, exact float
  summation, a candidate for decision 43 [MIT].
- Testing: `proptest` 1.12.0 [MIT OR Apache-2.0]; `cargo-fuzz` 0.13.2
  [MIT OR Apache-2.0]; `libfuzzer-sys` 0.4.13 [(MIT OR Apache-2.0) AND
  NCSA]; `arbitrary` 1.5.0 [MIT OR Apache-2.0].
- Formulas: `egg` 0.11.0 and `egglog` 3.0.0 [MIT]: equality modulo
  rewrites, a canonical form only with deterministic extraction.
- Nearest in spirit: `panproto-lens` 0.78.0 [MIT] (`panproto/panproto`,
  84 stars, last push 2026-11-26): schema lenses that keep what they
  drop in a "complement", for data schemas, not problems.

Searches of crates.io for "problem reformulation", "analogy",
"structure mapping" and "abstraction refinement" found nothing
relevant. No project found, in Rust or elsewhere, combines written
lenses with explicit drops and adds, a canonical-form check of each
lens, and answers mapped back and re-checked without an LLM.

# Notation sketch

One running example, small enough to check by hand: a class party.
Seat the kids at tables so that no two kids who quarrel share a table,
and no table gets too loud. Every file starts with its version line
(decision 51). Nothing is implicit: every name has a declared sort,
every quantifier names its variables and their sorts, and there are no
defaults.

The puzzle states the question (`goal`), what any answer must obey
(`rule`) and when an answer is good enough (`target`, decision 47).

```
puzzle-notation 1
puzzle party-tables
  sort  Kid
  sort  Table
  given Quarrel(Kid, Kid)
  given noise: Kid -> Int
  find  seat: Kid -> Table
  rule  apart: forall a: Kid, b: Kid. Quarrel(a, b) => seat(a) != seat(b)
  measure loudness: (Kid -> Table) -> Int exact by table-noise
  goal  seat
  target loudness(seat) <= 6
```

`table-noise` is a named measure (decision 12): it adds up the noise of
the kids at each table and returns the loudest table's sum, in integers,
so it is `exact` (decision 31).

The given file holds the data (decision 45). A quarrel not listed is no
quarrel.

```
puzzle-notation 1
given party-tables
  Kid     = ana, ben, cai, dan
  Table   = red, blue
  Quarrel = (ana, ben), (ben, cai), (cai, dan)
  noise   = ana 3, ben 1, cai 2, dan 4
```

An answer fills the gap:

```
puzzle-notation 1
fill party-tables
  seat = ana red, ben blue, cai red, dan blue
```

`apart` holds: ana and ben, ben and cai, cai and dan each sit apart.
`loudness` is 5 (red: ana 3 + cai 2; blue: ben 1 + dan 4), and 5 <= 6,
so the answer resolves the puzzle.

Seating kids apart is graph colouring in disguise: kids are nodes,
quarrels are edges, tables are colours. That puzzle has no target, so
it is resolved when its rule holds and `paint` is filled.

```
puzzle-notation 1
puzzle graph-colouring
  sort  Node
  sort  Colour
  given Edge(Node, Node)
  find  paint: Node -> Colour
  rule  differ: forall u: Node, v: Node. Edge(u, v) => paint(u) != paint(v)
  goal  paint
```

A mapping names every element of the source and where it goes,
including which element is which (decision 46). Anything not carried
over is listed under `drops`; anything the target needs that the source
lacks is listed under `adds`. Colouring knows nothing of noise, so the
mapping drops it; the target stays on the original and is measured
there after the answer comes back.

```
puzzle-notation 1
map party-tables -> graph-colouring
  sort  Kid   => Node
    elements ana => n1, ben => n2, cai => n3, dan => n4
  sort  Table => Colour
    elements red => one, blue => two
  given Quarrel => Edge
  find  seat => paint
  rule  apart => differ
  drops noise, loudness
  adds  none
```

The mapping drops no rule and adds none, so its direction is exact
(decision 41): every seating is a colouring and back.

A lens set names one problem and the mappings that reframe it
(decision 9).

```
puzzle-notation 1
lenses party-tables
  lens colouring via party-to-colouring.map
  lens two-sat   via party-to-2sat.map          # each kid: "at red?" true or false
```

`split` writes one brief per lens: the lens puzzle and its data,
translated through the mapping, and nothing of the original. The
colouring session sees only this:

```
puzzle-notation 1
given graph-colouring
  Node   = n1, n2, n3, n4
  Colour = one, two
  Edge   = (n1, n2), (n2, n3), (n3, n4)
```

It answers `paint = n1 one, n2 two, n3 one, n4 two`. `gather` maps it
back (n1 is ana, one is red, and so on), gets the seating above, checks
`apart` and `loudness` on the original, and prints:

```
lens colouring
  direction exact
  keeps     Kid, Table, Quarrel, seat, apart
  drops     noise, loudness
  adds      none
  loudness(seat) = 5   <= 6   pass   exact   single
  resolved
```

Another wording of the problem brings a new concept: on the bus to the
party, kids who like the sun want the sunny side. The original has no
sun, so an extension carries the concept back (decision 30), and
changes nothing of `party-tables`:

```
puzzle-notation 1
puzzle party-sunny extends party-tables
  given LikesSun(Kid)
  given Sunny(Table)
  rule  sun: forall k: Kid. LikesSun(k) => Sunny(seat(k))
```

with `LikesSun = dan` and `Sunny = blue` added to the given file. Checked
against `party-sunny`, the colouring lens drops `sun`. If its session
answers `paint = n1 two, n2 one, n3 two, n4 one`, the seating that comes
back still keeps quarrels apart, but puts dan at red, so `sun` fails.
The hint (decision 40) names `sun`, `LikesSun` and `Sunny`: what the lens
dropped that mattered.

# Config sketch

None planned. Puzzle, given, mapping, lens set and fill files are the
whole input; the lens set is what groups them (decision 9).

# CLI sketch

```
puzzle check  party-tables.puz party.given        # puzzle well formed, data fits it
puzzle check  party-to-colouring.map              # mapping holds: kept, dropped, added
puzzle show   party-to-colouring.map              # source and target side by side
puzzle fmt    party-tables.puz                    # canonical layout; twice changes nothing
puzzle synth  party-tables --size 1000 --seed 7   # synthetic given file and planted answer
puzzle split  party.lenses party.given            # one brief per lens: lens puzzle and its data
puzzle gather party.lenses results/               # map answers back, check, print vectors
puzzle gather --confirm party.lenses results/     # also run every measure implementation
puzzle check  --cross measures/                   # every measure implementation must agree
puzzle extend party-to-colouring.map              # skeleton of an extension from the adds
```

`gather` runs measure workers at background priority; `--foreground`
opts out (decision 35). Exit codes are in decision 49: 0 resolved, 1
refused, 2 bad input, 3 unresolved, 4 impossible, 5 undecided.

# Decisions, round 1 (2026-11-26): the owner's stated intent

1. Implementation in Rust, under the paradigm's Rust seed. Local.
2. "As inference free as possible." Proposed reading, to confirm in gap
   round 1 (open question 2): the tool never guesses. It does not search
   for mappings, infer missing sorts, fill defaults or score similarity.
   Everything it reports follows mechanically from what the files say.
   Local. Reading settled by decision 4.
3. Purpose: abstract any problem into another that is the same or
   "similar enough but different", with the difference stated. Local.

# Decisions, round 2 (2026-11-26): gap round 1

4. "Inference" in decision 2 means LLM inference, not Rust type
   inference. Use as little LLM as possible, zero where it can be done:
   most things get a deterministic implementation. Rust type inference
   stays allowed. A deterministic solver (SAT, bounded model check) is an
   implementation, not inference, so decision 4 does not rule one out.
   Closes open question 2. Candidate for the paradigm.

# Decisions, round 3 (2026-11-26): first consumer

5. First consumer: the bio-pipelines puzzle board
   (`base/hypothesis_agent.py`, `evaluate_and_advance_open_puzzles`, read
   at upstream `2e442de`). There, a puzzle is a fixed four-role template
   (M1 Anchor, M2 Scissor, M3 Sink, M4 Beacon) placed in one regime
   (temperature, pH, salt), with one condition and one SQL gate per
   role. The notation must be able to state that template, its 5
   instances, and the mapping between instances in different regimes.
   Local. Superseded by decision 8.
6. A slot's verdict must come from running its gate, never from a value
   written by hand. Today 3 of the 4 gate verdicts per puzzle are literals
   in the Python spec, the gate strings are stored but never run, and some
   are not valid SQL. The notation compiles each rule to an executable
   gate. Following decision 4, this is code, not an LLM. Local.
7. Second gap round, on index topology: layered centroids, register
   bounds, Morton octree and interval envelopes. Each recasting there
   (dense ANN search into atom spheres, Tanimoto, interval IoU) becomes a
   catalogue mapping with explicit `drops`. For example, approximate
   nprobe modes drop exact recall. Pending owner go-ahead. Local.
   Superseded by decision 16.

# Decisions, round 4 (2026-11-27): scope

8. No first consumer. The bio-pipelines puzzle board is one example of
   the idea, to extrapolate from in many directions, not a consumer the
   tool is built for. The product is a unified framework for any case
   with gaps to fill: a puzzle states its gaps and a deterministic,
   vector-like target, and a fill resolves the puzzle only when the
   target's checks run and hold. Decision 6 now reads this way for every
   puzzle, not only the board. Supersedes decision 5. Local.

9. Many lenses on one problem. The notation reframes a problem into
   several abstractions (lenses), each a checked mapping to a similar
   problem. Each lens is solved in a separate session; the tool gathers
   the results, maps them back and compiles a similarity vector per
   lens. A session may use anything, an LLM included: decision 4 binds
   the tool, not the sessions. Everything the tool does (split, map
   back, check, compile vectors) is deterministic. Proposed; vector
   contents in open question 18. Local.

# Decisions, round 5 (2026-11-27): gap round 4

10. Mapping check depth: each mapped rule must be the same formula
    after renaming, up to a canonical form (open question 3, option b).
    The canonical form renames bound variables consistently, orders the
    operands of `and` and `or`, treats `=` and `!=` as symmetric and
    writes implications one way. Rules that are equivalent but written
    differently (`A => B` against `not B => not A`) are refused, never
    accepted: the author rewrites the rule or lists the difference under
    `drops` and `adds`. A bounded solver (option c) may come later as
    `puzzle check --deep`, behind its own decision, without changing the
    notation. Closes open question 3. Local.

11. A target is a vector of components, each with its own bound (open
    question 16, option c). A component may be a distance to a point,
    `distance(fill, centroid) <= r`, with the metric (cosine, Tanimoto,
    L2 and so on) declared as a measure, never assumed. The notation
    therefore has vector values. The tool reports every component, so a
    failure always names the component that failed. Closes open
    question 16. Local.

12. Measures are named functions. The notation declares each one's
    name and type (`measure iou: Protein -> Real by <name>`) and never
    holds its body (open question 17). A measure runs through a Rust
    trait or an external executable speaking JSON over stdin and stdout.
    Determinism is a contract the tool checks: it can run a measure
    twice and compare result hashes. Each executable is pinned by
    content hash, for example from nix. A puzzle file can only name a
    measure; which executables may run comes from a local allowlist,
    never from the puzzle, so opening someone else's puzzle runs none of
    their code. Closes open question 17. Local.

13. A lens's similarity vector holds: the names of the elements the
    lens keeps, drops and adds, from its mapping, as names rather than
    counts, since a count depends on how finely the mapping is written;
    each original target component's value on the mapped-back fill and
    its distance to the bound; and a `resolved` flag, true only when
    every component holds (open question 18). Every lens maps back to
    the same original target, so all vectors share their components.
    The tool never folds a vector into one score. It may report that
    one lens is at least as good as another on every component, which
    needs no weights. Closes open question 18. Local.

14. A lens may drop a gap (open question 19). A dropped gap shows in
    the lens's vector as unanswered, so a lens may cover one angle of a
    problem. `gather` does not merge partial fills from several lenses
    in v1. When two lenses fill the same gap differently, the tool
    reports both fills and their vectors and chooses neither. Closes
    open question 19. Local.

15. Ideas from other people's public work are stated anonymously, in
    the paradigm's habit (open question 15). This file names no author
    and links no post; it may name public repositories that serve as
    examples. Closes open question 15. Local.

16. No separate index-topology round. Its recastings ship as example
    lenses in the catalogue of open question 7: dense ANN search as atom
    spheres, Tanimoto similarity and interval IoU, each a mapping whose
    `drops` name the guarantee it gives up (approximate nprobe modes drop
    exact recall). They are the catalogue's tests for mappings that drop
    a guarantee and for distance components (decision 11). Supersedes
    decision 7. Local.

# Decisions, round 6 (2026-11-27): gap round 5

17. The name stays `puzzle-notation`, for the repository and the
    crate; the binary is `puzzle` (open question 1). It is not a
    `-lith` name: it is a product, not a fleet guardrail tool. Closes
    open question 1. Local.

18. A mapping may be partial or many-to-one (open question 4). Every
    source element it leaves out, and every distinction it loses by
    sending two elements to one, is listed under `drops`; the tool
    refuses a mapping whose `drops` misses one. Mapping a relation to a
    formula waits for v2, because it breaks the same-formula check of
    decision 10. Closes open question 4. Local.

19. Puzzles, mappings and lens sets use the notation's own text
    format, not a subset of JSON, YAML or KDL (open question 5): their
    defaults, implicit typing and optional keys work against decision 2.
    Closes open question 5. Local.

20. Mapping composition waits for v2 (open question 6). When it comes,
    `A -> B` and `B -> C` give `A -> C` with the `drops` and `adds` of
    each step accumulated, never cancelled. Lenses need no chains.
    Closes open question 6. Local.

21. The tool ships a small starter catalogue, each entry a test
    (open question 7): exam schedule as graph colouring, Sudoku as
    exact cover, and the example lenses of decision 16. Closes open
    question 7. Local.

22. A library crate plus a CLI (open question 8). The measure trait of
    decision 12 and the split and gather steps of decision 9 need an
    API; the CLI is a thin layer over it. Closes open question 8.
    Local.

23. The repository stays private until the spec run, then goes public
    on GitHub as `pr0d1r2/puzzle-notation` (open question 9). Closes
    open question 9. Local.

24. Every bound is hard (open question 10). A graded factor, such as
    the fold gate's 0.544 at TM 0.333, is a measure value; the bound on
    it decides pass or fail. The tool refuses a rule that passes on a
    graded value without a bound. Closes open question 10. Local.

25. Conservation and flow invariants are not a rule kind of their own
    in v1 (open question 11). They are written as ordinary rules over
    measures, such as a sum of measured masses equal to S0. Closes
    open question 11. Local.

26. The identity mapping is valid: it is an exact disguise with empty
    `drops` and `adds` (open question 12). A puzzle that demands at
    least one transformation says so in its own rules. Closes open
    question 12. Local.

27. Names are local to their puzzle (open question 13). Two puzzles
    share an element only by an explicit declaration, which waits for
    v2; until then the tool never links elements across puzzles by
    name. Closes open question 13. Local.

28. Two-stage gates wait for v2 (open question 14). When they come,
    the cheap stage's bound is a declared measure, and any recall the
    stage can lose is listed under `drops`, as in decision 16. Closes
    open question 14. Local.

29. A session returns the lens puzzle in the notation with its `find`s
    filled in (open question 20). `gather` parses it like any puzzle
    file and refuses a result that changes anything but the fills.
    Closes open question 20. Local.

30. A lens may introduce concepts the problem lacks: a variation in
    other wording often brings one. Those concepts already appear in
    the lens mapping's `adds`. To map them back, the owner writes an
    extension of the original puzzle: `puzzle B extends A` declares
    only new sorts, relations, measures and rules, and changes nothing
    of A. The tool checks that the mapping from B back to A drops
    exactly what B adds. Other lenses can then be checked against B,
    and their vectors gain a kept or dropped entry for each new concept,
    so every lens is compared on the concept one lens introduced. Each
    extension is a file the owner writes; `puzzle extend` only prints
    a skeleton from a mapping's `adds`, mechanically, and never names or
    defines a concept itself. In v1 an extension adds primitives only;
    a concept defined by a formula over A waits for v2, with
    relation-to-formula mappings (decision 18). Local.

# Decisions, round 7 (2026-11-27): hardware

31. The core tool runs on the CPU only: parsing, canonical forms,
    mapping checks, split and gather are small and branchy, and a GPU
    launch costs more than the work. A measure may use any hardware
    (GPU through Metal or CUDA, matrix units through Accelerate, SIMD),
    and each measure declares how exact it is: `exact`, checked by
    comparing result hashes across two runs (decision 12), or
    `within <tolerance>`, checked by comparing values within it. A GPU
    floating-point sum can change with thread order and between
    machines, so a measure that sums floats on a GPU declares a
    tolerance or computes in integers. The tolerance appears in the
    lens vector next to the value. Closes open question 21. Local.

32. Similarity measures over bit vectors compute in integers. For 0/1
    fingerprints, every intersection count is one integer matrix
    product, `C = A·Bᵀ`; Tanimoto is `c / (a + b - c)` from those
    counts, kept as an exact ratio until the bound is compared. Interval
    overlaps are integer counts the same way. Integer sums give the same
    result in any order, so such a measure is `exact` (decision 31) on a
    CPU, on matrix units through Accelerate or on a GPU alike. The
    starter catalogue's measures (decision 21) take this form wherever
    the quantity allows. Local.

33. An optional companion, outside the core crate, may suggest lenses:
    an on-device embedding model, run on the Neural Engine through
    CoreML or on any other hardware, lists catalogue puzzles that look
    close to a problem. Its output is a list of names and nothing else:
    no check reads it, and a lens exists only once the owner writes its
    mapping file, which the tool then checks like any other. The tool
    itself still never finds analogies (decision 2); the companion is a
    session in the sense of decision 9. Local.

34. A measure takes a batch of candidates per call, not one, so a GPU
    measure pays its launch cost once per batch. On Apple Silicon the
    CPU and GPU share memory, so even batches of a few thousand
    candidates (a centroid search, say) are worth sending to the GPU;
    over PCIe on NVIDIA, small batches lose to the CPU. A measure may
    choose its hardware by batch size, but its results must not depend
    on that choice beyond its declared exactness (decision 31). Local.

35. Measure workers and lens checks started by `gather` run at
    background priority by default: the background quality-of-service
    class on macOS, which schedules them on efficiency cores, and
    `nice` on Linux. `--foreground` opts out. Priority changes only
    speed, never results. Local.

36. A measure may declare more than one implementation: the same
    algorithm on other hardware, or an independent algorithm for the
    same quantity. They exist to confirm a value, never to vote on it.
    `puzzle check --cross` runs every implementation of every measure
    and refuses when two differ beyond the declared exactness (decision
    31); it runs in CI and whenever a measure is added. `puzzle gather
    --confirm` does the same for a gather, and each vector component
    then reads `confirmed` (all implementations agree), `single` (only
    one exists) or refuses with every implementation's value. The tool
    never averages, votes or picks one. Agreement is evidence, not
    proof: independent implementations tend to fail on the same inputs.
    Local.

37. The tool confirms its own mapping check with a second method. Its
    test suite generates pairs of rules and compares the canonical-form
    check (decision 10) with a bounded solver over small finite domains.
    A pair the canonical form accepts and the solver finds different is
    a soundness bug and fails the build. A pair the canonical form
    refuses and the solver finds equal is recorded as a candidate rule
    for the canonical form and fails nothing. The solver here is a test
    oracle only; it reaches users later through `--deep`, if at all.
    Local.

38. Precision is confirmed too. A measure declared `within
    <tolerance>` may name a reference implementation at higher precision
    (f64 against an f32 or f16 GPU kernel, or exact rationals or
    interval arithmetic). `puzzle check --cross` runs both on the same
    batch and refuses when the worst difference exceeds the declared
    tolerance, and it reports that worst difference, so a tolerance is
    measured rather than guessed. When a value lies within its tolerance
    of a bound, the component reads `undecided`, neither pass nor fail:
    a hard bound (decision 24) cannot be decided by a value less precise
    than the margin. An undecided component keeps `resolved` false.
    Local.

39. Precision is escalated only where it is needed. A measure may
    declare a precision ladder, cheapest step first, each step with its
    own tolerance checked by decision 38, for example
    `measure tm: Protein -> Real ladder (f32 within 0.001, f64 within
    1e-9, exact)`. Decision 43 adds a reproducible step. `gather` runs
    the first step on the whole batch, then re-runs only the components
    that read `undecided` (decision
    38), or whose implementations disagree (decision 36), on the next
    step, until each is decided or the ladder ends; then it stays
    `undecided`. An interval result decides a component only when the
    whole interval lies on one side of the bound. The report names the
    step that decided each component. Since every step's tolerance is
    honest, a step can say "unsure" but never the wrong verdict, so the
    verdict does not depend on the step that reached it. This is the
    filter-then-exact pattern of robust geometric predicates (Shewchuk,
    1997), and the precision counterpart of the two-stage gates of
    decision 28; unlike those, it loses no recall and is in v1. Local.

# Decisions, round 8 (2026-11-27): prior techniques and licences

40. A failed lens names what it dropped that mattered, after
    counterexample-guided abstraction refinement (CEGAR; Clarke and
    others, 2000). When a lens's fill, mapped back, fails a component of
    the original target, `gather` lists the elements that component's
    measures and rules mention and that the lens mapping drops. That
    list is the refinement hint: the owner answers it with an extension
    (decision 30) or a new lens, and the next gather checks again. The
    hint is a set intersection, computed mechanically; the tool never
    writes the refinement itself (decision 2). An empty list means the
    failure is not the lens's abstraction but the session's fill.
    Local.

41. Each lens has a direction, derived from its mapping's rules, after
    abstract interpretation (Cousot and Cousot, 1977). A lens that only
    drops rules is a relaxation: every solution of the original is a
    solution of the lens. A lens that only adds rules is a restriction:
    every lens solution that maps back is a solution of the original.
    One that does both is mixed; one that does neither is exact. The
    tool derives the direction; nobody declares it. A relaxation whose
    session reports no solution, with a certificate the tool checks
    (decision 42), proves the original has none: the vector then reads
    `impossible`. Without a certificate, "no solution" proves nothing.
    The direction goes in the lens's vector. Local.

42. A measure, or a session claiming no solution, may return a
    witness with its answer, after certifying algorithms (Mehlhorn,
    Näher and others, LEDA, 1990s). The witness has a declared kind,
    and a checker for that kind, much simpler than the measure, decides
    whether it supports the answer: a satisfying assignment for a
    solution, a refutation proof for "no solution", an alignment for a
    structure score. A component with a checked witness reads
    `certified`, above `confirmed` (decision 36): it no longer rests on
    trusting the measure. A witness that fails its check refuses the
    component. Local.

43. A precision ladder (decision 39) may include a reproducible
    summation step, after binned reproducible summation (Demmel and
    Nguyen, ReproBLAS, 2013) and Kulisch's exact accumulator (1970s).
    Such a step gives bit-identical floating-point sums in any order and
    on any hardware, so it counts as `exact` under decision 31 even on a
    GPU, at far less cost than exact rationals. It sits between f64 and
    exact on the ladder. ReproBLAS is recent enough for a patent to be
    in force, so decision 44's patent search comes before the step
    ships. Local.

44. Licences. The crate is MIT, as the paradigm is. Every Rust
    dependency carries a permissive licence (MIT, Apache-2.0, BSD,
    ISC, Zlib, Unicode, CC0 or public domain; MPL-2.0 for unmodified
    files); GPL, LGPL, AGPL and proprietary code are refused, and a
    technique available only in such code (CGAL, LEDA) is reimplemented
    from its paper. `cargo-deny` enforces the list as a guardrail. Each
    pinned measure executable (decision 12) records its licence next to
    its hash; it runs as a separate process, so its licence never
    reaches the crate. Ideas and algorithms carry no copyright; before
    shipping a technique first published after 2006, a patent search is
    recorded in this file with its date. Published papers are cited by
    name; decision 15 covers only blog authors. Local.

# Decisions, round 9 (2026-11-27): gap round 8, review

45. A puzzle names the data it is given; a given file holds that data.
    `given Quarrel(Kid, Kid)` and `given noise: Kid -> Int` declare
    given relations and functions; the given file lists every element of
    every sort, every fact of every given relation and every value of
    every given function. Given relations are closed-world: a fact not
    listed is false, a rule the spec states once rather than a default.
    Rules and measures read the given data and the fill, nothing else.
    `puzzle synth <puzzle> --size N --seed S` writes a synthetic given
    file and a planted answer that satisfies it, so a synthetic case has
    a known answer, for tests and for benchmarks of batch measures
    (decision 34). Synthesis is deterministic: the spec fixes the
    generator (SplitMix64), so one seed gives byte-identical files on any
    machine and in any implementation. In v1 each catalogue puzzle
    (decision 21) ships its own planting rule; synthesis for arbitrary
    puzzles waits for v2. Local.

46. A mapping says how the elements of each mapped sort correspond:
    either a list, `elements ana => n1, ben => n2`, or `elements same`,
    stated explicitly, when the names match. `split` translates the given
    data through it, so each lens brief carries its own data. `gather`
    maps a fill back through it: for a gap `f: A -> B` mapped to
    `g: A' -> B'`, the original answer is `f(a) = back(g(forth(a)))`.
    So the element map of a gap's domain sort may be many-to-one (with
    the lost distinctions in `drops`, decision 18), but the map of its
    codomain sort must be one-to-one, or `back` does not exist; the tool
    refuses a lens that breaks this. A fill that uses an element with no
    way back (a colour the original has no table for) is refused, naming
    the element. Local.

47. Goal and target are different things. The goal is the question:
    which `find`s make up the answer, and optionally an objective,
    `minimise m` or `maximise m`. Rules say what any answer must obey.
    The target says when an answer is good enough: bounds on measures.
    The goal travels through every mapping, because a lens must answer
    the same question (or drop part of it, decision 14). The target never
    travels: a lens is judged on the original target after its fill is
    mapped back, so a lens puzzle needs no target of its own. A puzzle
    without a target is resolved when its rules hold and every goal
    `find` is filled. An objective without a bound never resolves a
    puzzle on its own; a claim that an answer is optimal counts only
    with a checked witness (decision 42). In the party example the goal
    is "a seat for every kid", the rule is "no quarrelling kids at one
    table" and the target is "no table louder than 6". Local.

48. The core tool evaluates rules itself, in Rust, on the given data and
    the fill. It compiles each rule once into an internal evaluator, for
    speed, and runs it over the finite sorts; a quantifier over k sorts
    costs at most the product of their sizes, cut down by indexing given
    relations. Nothing is compiled to SQL or any outside language, and
    no outside code runs for a rule. Only measures run outside the core
    (decision 12), or as Rust trait implementations. Decision 6's
    principle stands for every puzzle: a verdict comes only from running
    the check. This replaces decision 6's "compiles each rule to an
    executable gate". Local.

49. Exit codes. `check`, `fmt --check`, `split`, `extend` and
    `synth`: 0 holds or done, 1 refused (each reason with file and line),
    2 bad input (cannot parse, unknown version). `check --cross`: 0 every
    implementation agrees within its declared exactness, 1 one does not
    or a tolerance is exceeded, 2 bad input. `gather` takes the first
    code that applies, in this order: 2 bad input; 1 refused (a result
    changes more than its fills, a witness fails, implementations
    disagree, an element has no way back, or one lens resolves the
    problem while another proves it impossible, which is a
    contradiction); 4 impossible (a certified relaxation, decision 41);
    0 resolved (at least one lens's fill, mapped back, resolves the
    original); 5 undecided (none resolves, but some lens fails no
    component and has at least one `undecided`: more precision could
    decide it); 3 unresolved (every lens fails some component; the hints
    of decision 40 are printed). Scripts can act on each: 5 asks for
    precision, 3 asks for a better lens. Local.

50. Session results are untrusted input: a session may be an LLM, or
    a stranger. So is any puzzle, given or mapping file written by
    someone else. Every parser refuses rather than panics, and enforces
    declared limits (proposed: 16 MiB per file, nesting depth 64).
    Each parser has a `cargo-fuzz` target, seeded from the catalogue
    files, and the guardrails run each target for a fixed time in CI;
    a crash or a limit not enforced fails the gate. Local.

51. Every file starts with a version line, `puzzle-notation 1`. The
    tool reads only the versions it knows and refuses any other with
    exit 2. `fmt` keeps the line. A change an older tool could not read
    raises the number; an upgrade command that rewrites files
    mechanically waits for v2. Local.

52. Every command is deterministic: the same files in give
    byte-identical output, with no hidden state. `fmt` is also
    idempotent: formatting a formatted file changes nothing. `split`
    writes the same briefs, `extend` the same skeleton and `synth` the
    same files for one seed. `gather` over the same results gives the
    same report; for measures declared `within`, the verdicts are
    byte-identical and the raw values, which may move inside their
    tolerance, are printed in a separate section. Re-running any
    command on its own output changes nothing. The guardrails check it:
    the test suite runs each command twice and compares, and a property
    test checks `fmt(fmt(x)) = fmt(x)`. Sessions sit outside the tool
    and need not be deterministic. Local.

53. A session returns a fill file, `fill <puzzle>` with one line per
    `find`, not a copy of the lens puzzle with the gaps written in. A
    fill file cannot change the puzzle, so the check of decision 29
    becomes a parse: a fill names its puzzle, fills only that puzzle's
    `find`s and uses only elements of its given data. Replaces the form
    of decision 29; its intent stands. Local.

54. NCSA joins decision 44's permissive list, because `libfuzzer-sys`,
    which decision 50's fuzz targets need, is "(MIT OR Apache-2.0) AND
    NCSA". NCSA is a BSD-style licence. Local.

55. One local Cargo workspace first; separate repositories later, crate
    by crate, when each is ready. Each part of the design is its own
    crate from the start, with its own `SPEC.md` node under sherd
    federation, its own tests and the MIT licence, and it uses other
    crates only through their public API, so a split moves a directory
    and changes nothing else. Proposed crates: `puzzle-syntax` (parser,
    `fmt`, version line), `puzzle-canon` (canonical form), `puzzle-eval`
    (rule evaluator), `puzzle-map` (mappings, element correspondence,
    direction, hints), `puzzle-lens` (split, gather, vectors, exit
    codes), `puzzle-measure` (measure trait and protocol, allowlist,
    exactness, ladder, cross checks), `puzzle-exact` (rationals,
    intervals, reproducible sums), `puzzle-synth` (SplitMix64,
    planting), `puzzle-oracle` (the bounded test solver of decision 37,
    kept independent of `puzzle-canon` so it can catch it), and
    `puzzle-notation` (the CLI). The suggestion companion of decision 33
    is a separate crate outside the core. Built here: everything above.
    Taken as dependencies: test and fuzz tooling (`proptest`,
    `cargo-fuzz`) and big-integer arithmetic if needed. Large solvers
    (`z3`, `pumpkin-solver`) stay optional, behind features, for
    measures and `--deep` only. A crate moves to its own repository when
    its API has gone one release without a breaking change, something
    outside this workspace wants it, and its `SPEC.md` node no longer
    points into its siblings. Local.

# Decisions, round 10 (2026-11-27): gap round 9

56. No version cut. The whole design is built here, end to end, in
    sherd waves whose order comes from the crate dependency graph
    (decision 55); repositories are cut afterwards. Every "waits for v2"
    or "in v1" in earlier decisions now means "a later wave", and each
    item deferred that way gets its design here:
    - Relation-to-formula mappings (decision 18) and concepts defined by
      a formula (decision 30): `def Name(args) := formula`, with no
      recursion. Definitions are expanded in place before the canonical
      form, so the same-formula check of decision 10 compares expanded
      formulas and stays as strict as before.
    - Composition (decision 20): as written there, drops and adds
      accumulating along a chain.
    - Shared identity across puzzles (decision 27): a lens set may
      declare `share party-tables.Kid = school.Pupil`. The tool checks
      that the sorts are declared and that both given files list the
      same element names for them; nothing is linked without it.
    - Two-stage gates (decision 28): as written there.
    - Synthesis for any puzzle (decision 45): generate given data from
      the seed, then find a fill with the bounded solver of decision 37;
      when none exists within its bound, move to the next seed in a
      fixed order. Still byte-identical for one seed.
    - `check --deep` (decision 10): the bounded solver, with optional
      `z3` behind a feature for larger domains.
    - The upgrade command of decision 51 is dropped: there is nothing to
      upgrade until a second notation version exists.
    Local.

57. The rule language is first-order over finite sorts, with equality
    and integer and exact rational arithmetic (open question 22, option
    c). Floating-point reals never appear in rules: they come only from
    measures and are compared only through target bounds, so every rule
    evaluates exactly and identically everywhere (decision 52). The
    canonical form (decision 10) also normalises arithmetic: it orders
    the operands of `+` and `*` and folds constants. Closes open
    question 22. Local.

58. The report of `gather`, gathered in one place. It is written in the
    notation itself, starting `puzzle-notation 1` and `report <puzzle>`,
    so it parses like any other file. For each lens it holds:
    - the lens name, its mapping, and the puzzle it was checked against:
      the original or an extension (decision 30);
    - its direction: exact, relaxation, restriction or mixed
      (decision 41);
    - the names it keeps, drops and adds (decision 13), with an entry
      for every concept an extension introduced;
    - each goal `find`, answered or unanswered (decision 14);
    - for each target component: the expression, its bound, the verdict
      `pass`, `fail` or `undecided` (decision 38), the exactness `exact`
      or `within <tolerance>` (decision 31), the confirmation `single`,
      `confirmed` or `certified` (decisions 36 and 42), and the ladder
      step that decided it (decision 39);
    - `resolved` (decision 13) or `impossible` (decision 41);
    - for each failed component, the hint of decision 40.
    After the lenses: gaps that two lenses filled differently, with both
    fills (decision 14); which lens is at least as good as another on
    every component (decision 13); the exit code (decision 49). The
    verdict sections are byte-identical across runs; raw values of
    `within` measures follow in a separate section (decision 52). No
    section holds a combined score. Local.

# Non-goals

- Solving puzzles. The tool checks statements and mappings; a solver can
  come later, behind its own decision.
- Finding analogies automatically, by search, scoring or an LLM
  (decision 2). An optional companion may suggest names (decision 33);
  the tool never does.
- A general theorem prover. Rule checking stays syntactic and
  structural (decision 10).
- A GUI.

# Prior art and rejected designs

- Reuse SME's scoring to rank candidate mappings: rejected by decision 2;
  a score is inference.
- Embed the notation in Rust as a macro DSL: rejected for now; a puzzle
  should be readable and writable by someone who does not know Rust.
- Use an existing format (JSON, YAML, KDL) for puzzles: rejected for now;
  their defaults, implicit typing and optional keys work against
  decision 2. Decision 19 confirms the rejection.

# Open questions

1. Closed by decision 17.
2. Closed by decision 4.
3. Closed by decision 10.
4. Closed by decision 18.
5. Closed by decision 19.
6. Closed by decision 20.
7. Closed by decision 21.
8. Closed by decision 22.
9. Closed by decision 23.
10. Closed by decision 24.
11. Closed by decision 25.
12. Closed by decision 26.
13. Closed by decision 27.
14. Closed by decision 28.
15. Closed by decision 15.
16. Closed by decision 11.
17. Closed by decision 12.
18. Closed by decision 13.
19. Closed by decision 14.
20. Closed by decision 29.
21. Closed by decision 31.
22. Closed by decision 57.
