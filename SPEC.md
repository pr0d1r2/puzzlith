# SPEC

## §G GOAL

`puzzle-notation` (cmd `puzzle`) — strict text notation: state any problem as a PUZZLE (sorts, `given` data, `find` gaps, rules, goal, target) & write LENSES, checked mappings to similar puzzles that name every drop & add. tool checks puzzles, lenses & answers mapped back. deterministic: same files in → byte-identical out. ⊥ LLM in tool (D4); sessions solving lenses ? use anything (D9).

USE: look at one problem from many angles. split problem into lens briefs → separate sessions answer → gather maps each answer back, checks it on original target, reports per-lens similarity vector. ⊥ combined score (D13).

SCOPE OF ROOT §V: cross-crate rules. rules one crate keeps live in its node.

LINEAGE: `SPEC-PROMPT.md` (HISTORICAL after this run). where prompt & spec differ, spec wins. prompt decisions cited `D<n>`.
