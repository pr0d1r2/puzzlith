# SPEC

## §G GOAL

exact & interval arithmetic for rules, bounds & measures: rationals, outward-rounded intervals, reproducible float sums. what makes `.:V10` & precision ladder (D39) possible.

## §N NAV

rel|path|lens
up|.|-
self|exact|rationals, outward-rounded intervals, reproducible sums, integer dot products
sib|syntax|parser & canonical printer ∀ file kinds, fmt, version line, input limits
sib|canon|canonical form of formulas, same-formula check
sib|eval|rule evaluation on given data & fill
sib|oracle|bounded solver: equivalence & fills over small domains
sib|measure|measure trait & process wire, allowlist, exactness, ladder, cross checks, witnesses, worker priority
sib|synth|synthetic givens w/ planted answers, SplitMix64
sib|map|mapping checks: drops & adds, elements, direction, extensions, composition, hints
sib|lens|split briefs, gather fills, verdicts on original, report & exit code
sib|cli|the puzzlith binary: args, files, printing
sib|suggest|optional lens-suggestion companion, `puzzlith suggest`

## §C CONSTRAINTS

- pure Rust. big-int via `num-bigint` ? (permissive, `.:§C`) | own; ⊥ `rug`, ⊥ `malachite` (LGPL).
- ⊥ float inside `Rational`. floats enter only through `Interval` & `repro_sum`.
- `repro_sum` = Kulisch-style exact accumulation (1970s, patent window long over): every f64 summed exactly, then rounded once to nearest. ⊥ binned summation (2013, `.:R24`): patent search inconclusive (R1).

## §I INTERFACES

- lib: `Rational` — exact, normalised (gcd 1, denominator > 0), total order, `+ - * /`, parse `n` | `n/d` | decimal `1.25` | scientific `1e-9`, print as `n/d` | integer
- lib: `Interval` — `[lo, hi]` of f64, outward rounded; `side_of(bound) -> Below | Above | Straddles`; `from_rational(&Rational) -> Result<Interval, ExactError>` encloses it, checked exactly; past the finite floats → `NotFinite`
- lib: `repro_sum(&[f64]) -> Result<f64, ExactError>` — exact sum rounded once to nearest, ties to even ∴ bit-identical ∀ order & platform; non-finite input | overflow → `NotFinite`
- lib: `ExactError` prints in plain words (`Display`): what is wrong & what is expected, e.g. "not a number: write an integer, n/d, a decimal or 1e-9"; ⊥ variant name in any message
- lib: `exact_dot(&[i64], &[i64]) -> Result<BigInt, ExactError>` — integer dot product for bit-vector measures (D32); `i128` while it fits, big-int after (V5); unequal lengths → `LengthMismatch`

## §R RESEARCH

id|topic|finding|src
R1|patent search, binned reproducible summation|2026-11-27: 3 web searches (inventors Demmel, Ahrens, Hong Diep Nguyen; assignee terms; generic "reproducible floating-point accumulation") found papers & tech reports, ⊥ patent. web search ⊥ queries patent databases ∴ INCONCLUSIVE, ⊥ clear. binned method not used; exact accumulation instead|Demmel & Nguyen ARITH 2013; Ahrens, Demmel, Nguyen TOMS 2020 (doi 10.1145/3389360); UCB/EECS-2015-229
R2|patent search, exact float accumulation|2026-11-29, D44 sweep: Google Patents "long accumulator" & exact sum, ≥2007 → Huawei US20230092574A1 Kulisch accumulator (prio 2020, allowed ⊥ granted), Intel US11169776B2 (2019, lapsed 2025), Arm HPA family US9766857 & kin (prio 2015): all claim hardware circuits w/ anchor. ⊥ claim on software exact sum seen ∴ `repro_sum` CLEAR. ⊥ FTO opinion|Kulisch & Miranker 1981

## §V INVARIANTS

V1: `Rational` ops exact & normalised ∴ equal values → equal bytes when printed.
V2: `Interval` op result encloses true real result (outward rounding).
V3: `side_of` answers `Below`/`Above` only when WHOLE interval on 1 side; else `Straddles` (D39).
V4: `repro_sum` result independent of input order & platform; property-tested over permutations.
V5: ⊥ panic: overflow → big-int; divide by zero → error value, ⊥ inf, ⊥ NaN.

## §T TASKS

id|status|task|cites
T1|x|`Rational` w/ big-int fallback|V1,V5
T2|x|`Interval` outward rounding, `side_of`|V2,V3
T3|x|patent search for binned reproducible summation, dated, in §R: inconclusive (R1) ∴ T4 uses exact accumulation|-
T4|x|`repro_sum` by exact accumulation & 1 round to nearest|V4
T5|x|`exact_dot`|V5
T6|x|`Rational::parse` reads decimal & scientific literals, exactly (`1e-9` = 1/10^9)|V1,V5
T7|x|`Interval::from_rational`: nearest floats, widened until exact comparison shows enclosure|V2
T8|x|`ExactError` `Display` in plain words; callers print it ⊥ `{:?}`|-

## §B BUGS

id|date|cause|fix
