# SPEC

## §G GOAL

`split` & `gather`: lens briefs out, fills back, verdicts on original, report & exit code (D9, D13, D14, D47, D49, D53, D58).

## §N NAV

rel|path|lens
up|.|-
self|lens|split briefs, gather fills, verdicts on original, report & exit code
sib|exact|rationals, outward-rounded intervals, reproducible sums, integer dot products
sib|syntax|parser & canonical printer ∀ file kinds, fmt, version line, input limits
sib|canon|canonical form of formulas, same-formula check
sib|eval|rule evaluation on given data & fill
sib|oracle|bounded solver: equivalence & fills over small domains
sib|measure|measure trait & process wire, allowlist, exactness, ladder, cross checks, witnesses, worker priority
sib|synth|synthetic givens w/ planted answers, SplitMix64
sib|map|mapping checks: drops & adds, elements, direction, extensions, composition, hints
sib|cli|the puzzlith binary: args, files, printing
sib|suggest|optional lens-suggestion companion, `puzzlith suggest`

## §C CONSTRAINTS

- depends on `syntax`, `map`, `eval`, `measure`, `exact`.

## §I INTERFACES

- lib: `brief(&Map, src, &Given) -> Result<Given, String>`: a lens's data, translated; the lens puzzle files go out unchanged
- lib: `gather(&Original, &[LensInput]) -> Result<Report, String>`; `Original` = the checked puzzle chain (top first: an extension, then its base), its given data, the measure registry; `LensInput` = name, `via`, map & its `MapReport`, the lens puzzle chain, its brief, the session's fill if any. `Err` = refused (exit 1)
- lib: `print_report(&Report) -> String` · `exit_code(&Report) -> u8`
- lib: `parse_report(file, text) -> Result<ReportFile, Refusal>` (D58: parses like any file): version line, `report <p>`, lens blocks (first lines `via` … `adds`, last `resolved` | `unresolved` | `impossible`, between only known keywords), `conflicts`, `dominates`, `exit <n>`, ? `values`. `fmt_report` = print of parse, spaces collapsed; `print_report` output ! canonical
- lib: `check_shares(&[Share], sides: &[(&[&Puzzle], &Given)]) -> Result<(), String>`; sides = original chain & given, each lens chain & brief. a share's puzzle ! name a side, its sort declared there; element names equal as sets. `split` & `gather` refuse first (exit 1)
- report (D58), in the notation: `report <puzzle>`, then per lens `lens <name>` with lines `via`, `checked`, `direction`, `keeps`, `drops`, `adds`, `concepts dropped` (an extension's names the lens never maps, D30), `answered <find>` | `unanswered <find> missing <elements>` per goal find (first 10, then `and <n> more`), `rule <name> holds | fails <binding> | unanswered <find>`, `target <component> pass | fail | undecided <exactness> single step <k> [at <measure>(<arg>) = <value>, ..]` (each exact value it compared, once; floats stay in `values`), `hint <names>`, then `resolved` | `unresolved`; then `conflicts`, `dominates`, `exit`; raw `within` values last, in `values`
- `LensInput.refuted: Option<u64>`: session's `<lens>.none` count; cli refuses `.fill` & `.none` together (exit 2). count checked by `measure::check_exhausted` on lens chain & brief; fails → refuse (exit 1)
- certified lens: line `no solution certified exhausted <n>`; verdict `impossible` iff direction relaxation | exact & ⊥ sort many-to-one (∈ keeps & drops), else `unresolved`

## §R RESEARCH

id|topic|finding|src
R1|patent search, checked reformulation w/ answers mapped back|2026-11-29/30, USPTO ppubs + Google Patents (slow, claims & legal events read): IBM US9659253B1 (auto reformulations, parallel solvers) lapsed 2021; live: MSU US10901693B2 (affine masking), Harvard US10346748B2, D-Wave US8195726B2 (quantum hw), Amazon US10977111B2 (solver containers), Oracle US12705250B2 (GenAI steps); pending CN122133800A (LLM-built knowledge base), CN122433858A (swarm co-evolved subtasks); NTT WO2020179624A1 ceased. each ! element ⊥ here ∴ CLEAR. pending claims ? change; Espacenet, Lens blocked|ppubs.uspto.gov, patents.google.com

## §V INVARIANTS

V1: brief holds only lens puzzle & translated given; ⊥ name | datum of original (D9).
V2: fill accepted only if it names its puzzle, fills only that puzzle's `find`s & uses only its given's elements (D53).
V3: each fill mapped back & checked on ORIGINAL rules & target (D9, D47).
V4: puzzle w/o target → resolved iff rules hold & every goal `find` filled (D47).
V5: objective w/o bound ⊥ resolves; optimality counts only w/ certified witness (D47, D42).
V6: report = exactly D58 fields; verdict sections byte-identical across runs; `within` raw values in own section (D52, D58).
V7: 2 lenses fill 1 gap differently → both reported, ⊥ chosen (D14).
V8: dominance reported only when ≥ on EVERY component; ⊥ weights (D13).
V9: `impossible` only for relaxation (exact incl.) + certified no-solution + ⊥ merged elements: merging can make a lens harder than its original (D41).
V10: 1 lens resolved & another impossible → refused as contradiction (D49).
V11: `share` lines checked: sorts declared & both givens list same element names (D56).

## §T TASKS

id|status|task|cites
T1|x|`split` & brief layout|V1
T2|x|fill parse & checks|V2
T3|x|map back & check on original|V3,V4,V5
T4|x|report writer|V6
T5|x|conflicts & dominance|V7,V8
T6|x|impossible & contradiction, by checked `.none` counts (D41, D42)|V9,V10
T7|x|`share` checks|V11
T8|x|exit code selection per `.:V8`|-
T9|x|`parse_report`, `fmt_report`; fuzzed; cli `fmt` takes `.report`|`.:V3`,`.:V5`
T10|x|target lines show the exact values they compared (`at passing(pick) = 3/4`)|V3

## §B BUGS

id|date|cause|fix
