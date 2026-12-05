# Patent considerations

This page explains how puzzlith checks its techniques against patents, what
the checks found, and what a contributor must do before adding a new
technique.

**This is not legal advice.** It is the record of a screen run by the
maintainers, not a freedom-to-operate opinion from a patent attorney. If
puzzlith matters commercially to you, get your own opinion.

## The rule

The root spec holds the rule ([`SPEC.md`](../SPEC.md) §C, decision D44). A technique, or a combination of
techniques, first published less than 21 years ago needs a dated patent
search before it ships. The result is recorded in the `§R` table of the
module that owns the technique.

- **Why 21 years.** A patent usually lasts 20 years from filing in the US
  and at the EPO. A US inventor may file up to a year after publishing,
  hence the extra year. Anything older is usually expired or prior art,
  but not always: see [Limits](#limits).
- **Why combinations.** The base ideas may be decades old, while a later
  patent claims one particular way of putting them together.
- **What counts as a search.** It must query a patent database (Google
  Patents, Espacenet, USPTO). Web search alone does not count. The claims
  and legal status of the closest filings must be read.
- **What the row records.** The date, the databases and the verdict, and
  which kinds of element the live claims needed that the code lacks. It
  does not name patents.

## How the screen is run

For each technique:

1. Query a patent database with terms, CPC classes and a priority-date
   filter (the 21-year cutoff).
2. For the closest hits, read independent claim 1 in full.
3. Compare the claim element by element with what the code does. If any
   element is missing from the code, the claim does not read on the code.
4. Read the legal status and events: granted, pending, lapsed for an
   unpaid fee, withdrawn or ceased.

Patent sites refuse fast automated access, so pages are fetched one at a
time, about two minutes apart. Espacenet, the EPO register and Lens.org
refuse automated access entirely, so non-US filings were read through
Google Patents' copies and machine translations, and Espacenet was
searched by hand for the two random-number techniques.

## What was found

On 2026-11-29 exact float accumulation, SplitMix64 and fuzzing were
searched in Google Patents, while the lens, oracle and suggest screens
relied partly or wholly on web searches. On 2026-11-30 those three were
searched in patent databases and the closest claims read. On 2026-12-01
the remaining filings the screens named were read from their patent
pages, with their legal status; each filing's claims were read on one of
those dates. For most hits only independent claim 1 was read (see
[Limits](#limits)). Binned reproducible summation is the exception: it
was searched on the web only (2026-11-27), stays `INCONCLUSIVE`, and is
not used.
In the claims read, no live patent or pending application read on
puzzlith's code. Each row below links to its spec record.

| Technique | Where | Published | Result |
| --- | --- | --- | --- |
| Exact float accumulation | [`exact`](../exact/SPEC.md) R2 | 1981 (Kulisch) | The nearest filings claim hardware: a floating-point unit datapath, or a register of programmable significance. No claim read covers an exact sum in software. |
| Binned reproducible summation | [`exact`](../exact/SPEC.md) R1 | 2013 | **Not used.** Searched on the web only, so `INCONCLUSIVE`; puzzlith accumulates exactly instead. |
| SplitMix64 stream | [`synth`](../synth/SPEC.md) R1 | 2014 | SplitMix's own filing was abandoned. Claim 1 of each closest live filing needs two or more generators combined, a pseudorandom salt, parallel threads or a hardware seed generator. puzzlith uses one stream. |
| Counter-keyed SplitMix64 draws | [`oracle`](../oracle/SPEC.md) R1 | 2011 (Random123) | Claim 1 of each closest live or pending filing needs an element the code lacks: several generators, a pseudorandom salt, an entropy source, a machine instruction or a cipher. The closest pairs an index with a salt; puzzlith has the index but no salt. |
| Coverage-guided fuzzing | [`syntax`](../syntax/SPEC.md) R1 | 2013 (AFL) | Claim 1 of each closest live filing needs something stock libFuzzer lacks. The fuzzer runs only in the test gate and is not part of the published crate. |
| Checked reformulation, answers mapped back | [`lens`](../lens/SPEC.md) R1 | unknown for the combination: see note | The closest US patent lapsed in 2021. Claim 1 of each closest live or pending filing needs affine masking, quantum hardware, solver containers, a generative-AI loop, an LLM-built knowledge base or swarm co-evolution. |
| Structure counts and cosine ranking | [`suggest`](../suggest/SPEC.md) R1 | 1975 (Salton) | The closest patent lapsed in 2023. Claim 1 of each closest live or pending filing needs a learned model, a GUI, user data, a quantum processor, clustering, or tuning and running a solver. |

Note: the lens check combines ideas that are each old: abstract
interpretation (1977), refinement and CEGAR (2000). No source dating the
combination itself was found, so its date is recorded as unknown and it
was screened as if it were recent.

Every other module (`canon`, `eval`, `map`, `measure`, `cli`) uses only
techniques published well over 21 years ago: canonical forms, rule
evaluation, Tanimoto and IoU, cross-checking (1986) and robust arithmetic
(1997). Root [`SPEC.md`](../SPEC.md) R26 records the whole sweep.

## Why patents are not named here

A public page naming a live patent is dated proof that the project knew of
it. In the US, that knowledge is the precondition for enhanced damages for
wilful infringement. The maintainers keep the full record (patent numbers,
each claim split element by element against the code, legal status on the
read date) privately, and recheck it when a pending application is granted
or when the code gains an element a claim needed.

## Limits

- A screen is not a guarantee. A database misses filings, a search misses
  terms, and pending applications may still change their claims before
  grant.
- Espacenet, Lens.org and the EPO register refuse automated access, so
  most non-US filings were reached only through Google Patents.
- Only independent claim 1 was read for most hits. Other independent
  claims are usually the system or medium form of the same method.
- The 21-year cutoff can miss a patent still in force. A US term can run
  past 20 years by patent term adjustment for office delays (35 U.S.C.
  154(b)) or term extension, which is mostly for drugs and medical
  devices (35 U.S.C. 156). The techniques skipped here were first
  published decades before the cutoff, so it does not change their
  result.

## The licence

puzzlith is MIT licensed. MIT gives no express patent grant. Contributors
license their contributions under MIT, but nothing in it speaks to
patents a contributor may hold.

## Adding a technique

1. Find the earliest publication of the technique, or of the combination
   you are adding.
2. If it is less than 21 years old, ask a maintainer to run the screen
   above before the change is merged. The owning module's `§R` table gets a
   dated row naming the databases and a verdict, without patent numbers:
   - `CLEAR`: claims read, none reads on the code
   - `RISK`: a claim may read on the code
   - `INCONCLUSIVE`: why the screen could not finish
3. A `RISK` or `INCONCLUSIVE` row blocks the change until a maintainer
   decides. Often a pre-cutoff technique does the same job.

## If you know of a patent

If you hold or know of a patent you think reads on puzzlith, report it
privately, the way [`SECURITY.md`](SECURITY.md) describes, not in a public
issue. Name the patent and the code you think it covers. The maintainers
will check it against the code, change the code, or record why it does
not apply.
