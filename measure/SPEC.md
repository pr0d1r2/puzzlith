# SPEC

## §G GOAL

measures: trait & process wire, allowlist, exactness, batches, ladder, cross checks, witnesses (D12, D31-D39, D42).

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
sib|cli|the puzzlith binary: args, files, printing
sib|suggest|optional lens-suggestion companion, `puzzlith suggest`

## §C CONSTRAINTS

- depends on `syntax`, `exact`, `eval` (`Value` & `Measures`).
- processes run w/ cleared env, temp working dir, inputs on stdin only; stderr read only for refusal text.
- hardware: measure's choice; core CPU (`.:§C`).

## §I INTERFACES

- lib: trait `Measure { eval_batch(&Context, &[Value]) -> Result<Vec<Output>, String> }`; `Context` = given & fill; `Output` = `Exact(Rational)` | `Float(f64)`
- lib: `Registry` = impls by name; `Bound::new(&Registry, &[&Puzzle], ctx)` = `eval::Measures` for 1 ladder step, output → `Value` by declared exactness: exact → `Num`, `within q` → `Real([v - q, v + q])` ∴ `eval` decides undecided (V4)
- lib: `Bound::calls()`: every call served w/ raw output & tolerance, for report
- lib: `check_twice(..)` (V2) · `cross(..) -> Confirmation` = `Single` | `Confirmed` (V6) · `worst_difference(..)` vs reference (V6)
- lib: catalogue: `GroupMax` (max per-group sum of given fn under a find: `table-noise`) · `tanimoto(&[i64], &[i64])` · `interval_iou((i64, i64), (i64, i64))`, exact (V9)
- lib: `Tanimoto { rel }` · `IntervalIou { start, end }`: input find `X -> X`; output min over its pairs `(x, y)` of `tanimoto(fp x, fp y)`, fp x = {p | rel(x, p)} over sorted 2nd-sort elements · of `interval_iou([start x, end x], [start y, end y])`. empty find → refuse
- lib: `Passing { rel }`: input find `X -> Y`; output share of its pairs `(x, y)` w/ fact `rel(x, y)`, exact (`3/4`). empty find → refuse
- proc: stdin `{"v":1,"measure":<allowlisted impl name>,"given":<given text>,"fill":<fill text>,"inputs":[..]}`, input `{"elem":..}` | `{"num":"n/d"}` | `{"func":..}` → stdout `{"values":[{"exact":"n/d"} | {"float":x}, ..]}`, 1 per input
- file: allowlist: `puzzlith 1`, `measures`, then `allow <name> = <path> sha256-<hex> licence <spdx> timeout <seconds>`; `ProcessMeasure` per line; `Registry::from_allowlist(file, text, Priority)`
- lib: `Priority` = `Background` | `Foreground`, explicit. `Background`: nice 19 & macOS `PRIO_DARWIN_BG`, set after spawn before request written (V8)
- lib: `Witness` = `Assignment(Fill)` | `Exhausted(n)` | `Alignment(pairs)`; wire: value ? `"witness":{"assignment":<fill text>}` | `{"exhausted":n}` | `{"alignment":[[i,j],..]}`
- checkers: `check_assignment(chain, given, fill)`: every rule holds by `eval` · `check_exhausted(chain, given, n)`: every find sort-valued (finite) & `oracle::find_fill` w/ tries n → `Exhausted{n}` (owner 2026-11-27) · `check_alignment(a, b, pairs, claimed)`: pairs injective, in range, labels equal, `k / (|a| + |b| - k)` = claimed. certifies attained, ⊥ optimal
- exactness: `exact` | `within <q>` | `ladder (<step> within <q>, .., exact)`; ? `reference <name>`; ? `also <name>` (more impls)

## §R RESEARCH

id|topic|finding|src
R1|D44 sweep|2026-11-29: cross checks, witnesses, ladder, Tanimoto, IoU, hash allowlist all published before 2006 (`.:R22`, `.:R23`, `.:R25`) ∴ ⊥ search needed|Knight & Leveson 1986; Shewchuk 1997

## §V INVARIANTS

V1: executable runs only if allowlisted & content hash matches (`.:V9`).
V2: `exact`: 2 runs → same result hash. `within q`: 2 runs differ ≤ q (D31).
V3: 1 call per batch; result ⊥ depends on hardware beyond declared exactness (D34).
V4: `|value - bound| ≤ q` → component `undecided`, ⊥ pass, ⊥ fail (D38).
V5: ladder: first step on whole batch; only `undecided` | disagreeing components climb; ladder end → stays `undecided`; report names deciding step (D39).
V6: cross: ∀ implementations agree within exactness, else refuse w/ every value; reference run reports worst difference; > q → refuse (D36, D38).
V7: witness checked by its kind's checker; fails → refuse component; holds → `certified` (D42).
V8: workers start at background priority; `--foreground` opts out; priority ⊥ changes results (D35).
V9: catalogue bit-vector measures compute in integers (`exact_dot`) ∴ `exact` on any hardware (D32).
V10: timeout | crash → refusal (exit 1) ⊥ verdict.
V11: wire refusal = `measure <impl> (<path>): <what>`; bad value → its place from 1 & what was expected; nonzero exit → status & last stderr line, ≤ 200 chars (`.:V14`).

## §T TASKS

id|status|task|cites
T1|x|trait & in-process registry|V3
T2|x|process wire, env clearing, allowlist & hash check|V1,V10
T3|x|exactness check: two-run hash / tolerance|V2,V4
T4|x|ladder escalation|V5
T5|x|cross & reference checks|V6
T6|x|witness kinds & checkers: assignment, refutation, alignment|V7
T7|x|worker priority|V8
T8|x|catalogue measures `table-noise`, Tanimoto, interval IoU|V9
T9|x|`Tanimoto`, `IntervalIou` as `Measure` over a find (root T15)|V9
T10|x|clear wire refusals|V11
T11|x|`Passing` over a find (root T18)|V9

## §B BUGS

id|date|cause|fix
