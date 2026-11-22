# SPEC

## §G GOAL

measures: Rust trait & process protocol, allowlist, exactness, batches, precision ladder, cross checks, witnesses (D12, D31-D39, D42).

## §N NAV

rel|path|lens
up|.|-
self|measure|measure trait & process wire, allowlist, exactness, ladder, cross checks, witnesses, worker priority
sib|exact|rationals, outward-rounded intervals, reproducible sums, integer dot products
sib|syntax|parser & canonical printer ∀ file kinds, fmt, version line, input limits
sib|canon|canonical form of formulas, same-formula check
sib|eval|rule evaluation on given data & fill
sib|oracle|bounded solver: equivalence & fills over small domains
sib|synth|synthetic givens w/ planted answers, SplitMix64
sib|map|mapping checks: drops & adds, elements, direction, extensions, composition, hints
sib|lens|split briefs, gather fills, verdicts on original, report & exit code
sib|cli|the puzzle binary: args, files, printing
sib|suggest|optional lens-suggestion companion, local model

## §C CONSTRAINTS

- depends on `syntax`, `exact`, `eval` (its `Value` & `Measures` callback).
- measure processes run w/ cleared environment, temp working dir, inputs on stdin only.
- hardware ∈ measure's choice; core stays CPU (`.:§C`).

## §I INTERFACES

- lib: trait `Measure { eval_batch(&Context, &[Value]) -> Result<Vec<Output>, String> }`; `Context` = the given data & the fill; `Output` = `Exact(Rational)` | `Float(f64)`
- lib: `Registry` = implementations by name; `Bound::new(&Registry, &[&Puzzle], ctx)` implements `eval::Measures` for one ladder step, turning each output into a `Value` by the declared exactness: exact → `Num`, `within q` → `Real([v - q, v + q])`, so `eval` decides undecided (V4)
- lib: `Bound::calls()`: every call served, w/ its raw output & tolerance, for the report's raw values
- lib: `check_twice(..)` (V2) · `cross(..) -> Confirmation` = `Single` | `Confirmed` (V6) · `worst_difference(..)` against a reference (V6)
- lib: catalogue: `GroupMax` (largest per-group sum of a given function under a find: `table-noise`) · `tanimoto(&[i64], &[i64])` · `interval_iou((i64, i64), (i64, i64))`, exact (V9)
- proc: request on stdin `{"v":1,"measure":<name>,"given":<given file text>,"fill":<fill file text>,"inputs":[..]}`, an input `{"elem":..}` | `{"num":"n/d"}` | `{"func":..}` → response on stdout `{"values":[{"exact":"n/d"} | {"float":x}, ..]}`, 1 per input
- file: allowlist, a notation file: `puzzle-notation 1`, `measures`, then `allow <name> = <path> sha256-<hex> licence <spdx> timeout <seconds>`; `ProcessMeasure` per line; `Registry::from_allowlist(file, text)`
- exactness: `exact` | `within <q>` | `ladder (<step> within <q>, .., exact)`; ? `reference <name>`; ? `also <name>` (more implementations)

## §V INVARIANTS

V1: executable runs only if allowlisted & content hash matches (`.:V9`).
V2: `exact`: 2 runs → same result hash. `within q`: 2 runs differ ≤ q (D31).
V3: 1 call per batch; result ⊥ depends on hardware chosen beyond declared exactness (D34).
V4: `|value - bound| ≤ q` → component `undecided`, ⊥ pass, ⊥ fail (D38).
V5: ladder: first step on whole batch; only `undecided` | disagreeing components climb; ladder end → stays `undecided`; report names deciding step (D39).
V6: cross: ∀ implementations agree within exactness, else refuse w/ every value; reference run reports worst difference; > q → refuse (D36, D38).
V7: witness checked by its kind's checker; fails → refuse component; holds → `certified` (D42).
V8: workers started at background priority (macOS background QoS, Linux `nice`); `--foreground` opts out; priority ⊥ changes results (D35).
V9: catalogue bit-vector measures compute in integers (`exact_dot`) ∴ `exact` on any hardware (D32).
V10: timeout | crash → refusal (exit 1), ⊥ a verdict.

## §T TASKS

id|status|task|cites
T1|x|trait & in-process registry|V3
T2|.|process wire, env clearing, allowlist & hash check|V1,V10
T3|x|exactness check: two-run hash / tolerance|V2,V4
T4|x|ladder escalation|V5
T5|x|cross & reference checks|V6
T6|.|witness kinds & checkers: assignment, refutation, alignment|V7
T7|.|worker priority|V8
T8|x|catalogue measures `table-noise`, Tanimoto, interval IoU|V9

## §B BUGS

id|date|cause|fix
