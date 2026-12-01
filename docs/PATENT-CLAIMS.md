# Patent claims, element by element

This page backs the verdicts in [`PATENTS.md`](PATENTS.md). For every live
patent and pending application the screens found, it splits independent
claim 1 into its elements and says, for each one, what puzzlith's code
does. A claim reads on code only if the code has **every** element, so one
absent element is enough for a "does not read" verdict. The tables mark
the deciding elements, and they also mark the elements puzzlith *does*
have, so the closest calls are visible rather than hidden.

**This is not legal advice** and not a freedom-to-operate opinion. Element
wording below is a short paraphrase. The patent text is the authority:
follow the number to Google Patents.

How it was read:

- Claims and legal events were read on Google Patents on 2026-11-30 and
  2026-12-01, one page about every two minutes. Chinese and Japanese
  filings were read in Google's machine translation.
- Only claim 1 was split. Where a patent has other independent claims,
  they are usually the system or storage-medium form of the same method.
- "Status" is the status on the read date. Pending applications can still
  change their claims before grant, so they must be read again when they
  are granted (see [Rechecking](#rechecking)).

## The code each technique lives in

| Technique | Code |
| --- | --- |
| SplitMix64 stream | [`synth/mod.rs`](../synth/mod.rs) `SplitMix64`: one 64-bit state word, a fixed Weyl increment and a fixed mix. `synth` creates one, from the seed the user gives, and draws from it on one thread. |
| Counter-keyed draws | [`oracle/mod.rs`](../oracle/mod.rs) `mix` and `Model::draw`: no stored generator state. A draw is a hash chain of the model number, the function's name and its arguments, each step SplitMix64's finaliser. One thread. |
| Exact float sum | [`exact/sum.rs`](../exact/sum.rs) `repro_sum`: each `f64` becomes an exact integer multiple of 2^-1074 in a software big integer (`num-bigint`), the integers are added, and the total is rounded once. No floating-point unit, no hardware register, no dot-product of floats. |
| Fuzzing | [`fuzz/fuzz_targets/parse.rs`](../fuzz/fuzz_targets/parse.rs), run by stock `cargo fuzz` (libFuzzer) in the test gate only. Not part of the published crate. |
| Lenses | [`lens/mod.rs`](../lens/mod.rs) `brief` translates the data through a map **the user wrote**; `gather` maps each answer back and checks it against the original rules. puzzlith never writes a map and never solves a puzzle. |
| Suggestions | [`suggest/mod.rs`](../suggest/mod.rs) `count` and `closer`: integer counts of each puzzle's structure, compared by exact cosine, and the three closest catalogue names printed. No training, no user data, no GUI, no solver run. |

## SplitMix64 stream (`synth`)

### EP3362887B1, Oracle

Nonlinear mixing of multiple subsidiary PRNGs. Priority 2015-10-12.
Status: granted, active (annual fees paid 2025).

| Claim 1 element | puzzlith |
| --- | --- |
| Advance the states of **two or more** subsidiary PRNGs with distinct state spaces | **Absent.** One generator, one state word. |
| On request, nonlinearly combine two or more component numbers, one from each subsidiary PRNG | **Absent.** One word is mixed; nothing is combined. |
| Return a response based on the combined number | Present only in the general sense that a number is returned. |

Does not read: the first two elements are absent.

### US10922052B2, Oracle

The US member of the same family. Priority 2015-10-12. Status: granted,
active (4th-year fee paid 2024), expected expiry 2036-01-28.

| Claim 1 element | puzzlith |
| --- | --- |
| Parallel processing hardware; a first process on it produces a set of statistically independent numbers | **Absent.** `synth` runs on one thread. |
| For each number, advance the states of two or more subsidiary PRNGs with independent state spaces | **Absent.** One generator. |
| Nonlinearly and asymmetrically combine two or more component numbers | **Absent.** Nothing is combined. |

Does not read.

### US11392350B2, Oracle

Parallel PRNGs with "brined" initial states. Priority 2019-06-18. Status:
granted, active (4th-year fee paid 2026-01), expected expiry 2040-07-17.

| Claim 1 element | puzzlith |
| --- | --- |
| Generate a salt value comprising a pseudorandom number | **Absent.** The seed is a number the user types; nothing pseudorandom is generated to seed anything. |
| Create each PRNG of a collection from a brine value: part of the salt plus an index unique to that PRNG | **Absent.** One generator, no collection, no index. |
| Run two or more of the PRNGs in parallel on two or more threads | **Absent.** One thread. |

Does not read.

## Counter-keyed draws (`oracle`)

### EP3987389B1, Oracle

The EP member of the brined-states family above. Priority 2019-06-18.
Status: granted, active (annual fees paid 2026-07). Unlike the US claim,
EP claim 1 has no parallel-threads element, so it is the **closest claim
the screens found**, and it is set out in full.

| Claim 1 element | puzzlith |
| --- | --- |
| Receive a request to create a collection of PRNGs | Arguable at most. `Model { number, .. }` is built per model checked, and each model's draws are distinct; nothing is requested as a "collection of PRNGs". |
| Generate a **salt value comprising a first pseudorandom number** | **Absent.** `Model::draw` starts from `mix(self.number)`, the model's own number. No pseudorandom salt exists, and none is shared across models. |
| Create each PRNG from a brine value comprising (a) part of the salt and (b) an index unique to that PRNG | **Half present.** The model number is an index unique to each model. Part (a), the salt, is absent, so the brine value as claimed is absent. |

Does not read: the salt element is absent, and the brine value is defined
by it. **The deciding fact is the missing salt.** Adding one (for example,
mixing a random or per-run value into every model's draws) would close the
gap and must not be done without a new screen.

### US10474432B2, Red Hat

Repeatable distributed pseudorandom number generation. Priority
2017-11-02. Status: granted, active (4th-year fee paid 2023), expected
expiry 2037-12-27.

| Claim 1 element | puzzlith |
| --- | --- |
| A plurality of PRNGs including a first and a second | **Absent.** No stored generator in `oracle`; one in `synth`. |
| A seed engine generating as many seed values as there are PRNGs, one assigned to each | **Absent.** |
| Combine the number sets from the PRNGs into a combined set | **Absent.** |

Does not read.

### US10503475B1, Florida State University

Forensically reproducible random numbers. Priority 2016-11-09. Status:
granted, active (4th-year fee paid 2023), expected expiry 2037-11-16.

| Claim 1 element | puzzlith |
| --- | --- |
| An unpredictable (true) random number generator alongside a parameterized one | **Absent.** puzzlith has no source of unpredictable numbers; determinism is a design rule. |
| Store the unpredictable numbers, select one, and seed the parameterized generator with it | **Absent.** |

Does not read.

### US10133575B2, IBM

A machine instruction for pseudorandom generation. Priority 2013-03-14.
Status: granted, active; a maintenance-fee reminder was mailed in 2026-07.

| Claim 1 element | puzzlith |
| --- | --- |
| Obtain and execute a machine instruction whose opcode names a pseudorandom-number operation | **Absent.** Plain Rust arithmetic; no such instruction is used. |
| A parameter block with a reseed counter, hashing blocks of a memory operand | **Absent.** |

Does not read.

### US10481872B2, Colossio

Cryptographically secure random numbers. Priority 2017-08-29. Status:
granted, active (4th-year fee paid 2023).

| Claim 1 element | puzzlith |
| --- | --- |
| Collect entropic data from entropy sources into per-source pools | **Absent.** No entropy is collected. |
| Encrypt, with a counter, one pool's data with a hash of another pool's | **Absent.** No cipher. |
| Compare the output with a history in a data cloud and regenerate on a repeat | **Absent.** |

Does not read.

### US11537362B2, Cassy Holdings

Modular uncertainty random value generator. Priority 2009-07-31. Status:
granted, active (4th-year fee paid 2026-05), expected expiry 2034-10-29.

| Claim 1 element | puzzlith |
| --- | --- |
| An edit stream of uncertain random values that are **not** pseudorandom | **Absent.** Every value puzzlith draws is pseudorandom by design. |
| A random edit process editing input streams per the edit stream | **Absent.** |

Does not read.

## Exact float sum (`exact`)

### US20230092574A1, Huawei (pending)

Single-cycle Kulisch accumulator. Priority 2020-05-30. Status: pending
application, notice of allowance 2026-05-31, not yet granted.

| Claim 1 element | puzzlith |
| --- | --- |
| Receive two sequences of floating-point numbers at a **floating-point unit** and compute their dot-product **by the FPU** | **Absent.** `repro_sum` adds one sequence in software big integers. `exact_dot` multiplies integers, not floats. |
| Add exponents, compute a shift as the one's complement of the low exponent, multiply and right-shift mantissas | **Absent.** `units` shifts one number's mantissa by its own biased exponent, on a big integer, for a sum, not a product. |

Does not read as published. Recheck the granted claims.

### US9766857B2, Arm

Programmable significance data. Priority 2014-11-03. Status: granted,
active (8th-year fee paid 2024), expected expiry 2035-08-10.

| Claim 1 element | puzzlith |
| --- | --- |
| Processing circuitry performing arithmetic | Present only as a general-purpose CPU running Rust, which any software has. |
| A storage element holding **programmable significance data** naming which powers of two the result's bits represent | **Absent.** The scale (2^-1074) is a fixed constant, not programmable data in a storage element. |
| The circuitry responds to that data to give the result that significance | **Absent.** |

Does not read.

## Fuzzing (`syntax`)

The fuzz target runs only in the test gate and does not ship. Each claim
below needs something stock libFuzzer does not do.

### US11620129B1, CyberArk

Detecting fuzzing activity. Priority 2022-05-20. Status: granted, active.

| Claim 1 element | puzzlith |
| --- | --- |
| A monitoring agent in a **kernel module** watching a target program's processes | **Absent.** |
| Score patterns to detect that someone *else* is fuzzing | **Absent.** The gate fuzzes; it detects nothing. |

Does not read.

### EP3660684B1, CyberArk

Fuzzing past "barriers". Priority 2019-01-15. Status: granted, active in
some states; lapsed in several contracting states during 2026.

| Claim 1 element | puzzlith |
| --- | --- |
| Modify the tested program's **source code** to insert barrier-tracking commands | **Absent.** Coverage comes from the compiler's instrumentation; source is not modified. |
| Run a fuzzer that applies random changes to input | Present (libFuzzer). |
| Analyse output to find **uncrossed barriers** and solve them | **Absent.** |

Does not read.

### US12602311B2, Samsung SDS

Dormant-coverage instrumentation. Priority 2022-07-07. Status: granted
2026-04-01, active, expected expiry 2043-12-23.

| Claim 1 element | puzzlith |
| --- | --- |
| Run instrumented code and record which points executed | Present (libFuzzer's coverage). |
| A **dormant-coverage metric** per instrumentation point | **Absent.** |
| Dynamically add, remove or disable instrumentation at run time | **Absent.** Instrumentation is fixed at compile time. |

Does not read.

### US12282412B2, Bosch

Coverage through hardware breakpoints. Priority 2021-11-09. Status:
granted, active, expected expiry 2043-06-02.

| Claim 1 element | puzzlith |
| --- | --- |
| A hardware target with **breakpoint registers**; set a breakpoint and check whether it is hit | **Absent.** |

Does not read.

### US11366748B1, Irdeto

Ranked seed queues. Priority 2020-11-30. Status: granted, active
(4th-year fee paid 2025-12).

| Claim 1 element | puzzlith |
| --- | --- |
| A target test count per callable unit from **security vulnerability metrics** | **Absent.** |
| A **ranked plurality of queues**, seeds taken from the highest non-empty one | **Absent.** libFuzzer keeps one corpus. |

Does not read.

### US11868238B2, Samsung Electronics

Resource-access feedback. Priority 2020-06-18. Status: granted, active.

| Claim 1 element | puzzlith |
| --- | --- |
| Identification pairs of resource-request and resource-access instructions | **Absent.** |
| Queue inputs by whether they access a **new resource** | **Absent.** libFuzzer keeps inputs by new code coverage. |

Does not read.

### US10095610B2, Google

Format-aware input generation. Priority 2016-11-23. Status: granted,
active (8th-year fee paid 2026-04).

| Claim 1 element | puzzlith |
| --- | --- |
| A **recurrent neural network** trained on a corpus of the input format | **Absent.** No model of any kind. |
| Choose the next text element by comparing its probability with a threshold | **Absent.** |

Does not read.

## Lenses (`lens`)

### US10901693B2, Michigan State University

Cost-aware secure outsourcing. Priority 2016-06-15. Status: granted,
active (4th-year fee paid 2024).

| Claim 1 element | puzzlith |
| --- | --- |
| Server computers generating a **GUI** with task-submission and strategy controls | **Absent.** Command line only, no server. |
| An outsourcing strategy that masks the task with a diagonal, permutation, band or sparse **matrix** | **Absent.** A lens is a user-written renaming map, not an affine mask. |

Does not read.

### US10346748B2, Harvard

Compiling problems for a quantum processor. Priority 2013-07-29. Status:
granted, active (4th-year fee paid 2023), expected expiry 2036-04-20.

| Claim 1 element | puzzlith |
| --- | --- |
| Solve by a **quantum processor** with coupling limits | **Absent.** |
| Choose ancilla tuples for terms of three or more variables, optimised for coupling precision | **Absent.** |

Does not read.

### US8195726B2, D-Wave

Problem-solving system with an analog processor. Priority 2006-06-20.
Status: granted, active (12th-year fee paid 2023), expected expiry
2031-04-05.

| Claim 1 element | puzzlith |
| --- | --- |
| A digital processor tracking requests and their processing **cost** | **Absent.** |
| An analog **quantum processor** with qubits, couplers and bias devices | **Absent.** |

Does not read.

### US10977111B2, Amazon

Constraint-solver service. Priority 2018-08-28. Status: granted, active
(4th-year fee paid 2024), expected expiry 2039-10-12.

| Claim 1 element | puzzlith |
| --- | --- |
| Receive a request to evaluate a logic problem from a service-provider user | **Absent.** A local command, no service. |
| Select solvers and run them in **container instances** provisioned by a container manager | **Absent.** puzzlith runs no solver for a lens; the user solves the brief. |

Does not read.

### US12705250B2, Oracle

Verifiable reasoning with generative AI. Priority 2025-01-31. Status:
granted 2026-07-29, active.

| Claim 1 element | puzzlith |
| --- | --- |
| Generate logical steps with a **generative AI model** | **Absent.** No model in the core (a design rule). |
| Check each step with theorem provers and proof checkers in parallel | **Absent.** `gather` checks a finished answer against the original rules by evaluation, not by proof. |
| Regenerate steps from the feedback until verified | **Absent.** |

Does not read. Of the lens claims this is the nearest in spirit (an answer
is only believed once checked), but every claimed element is absent.

### CN122133800A, Beijing Zhipu Huazhang (pending)

Retrieval of logically isomorphic problems with a large model. Priority
2026-03-03. Status: pending, substantive examination since 2026-06-19.

| Claim 1 element | puzzlith |
| --- | --- |
| S1: build a knowledge base offline from **generated logical summaries** | **Absent.** The catalogue is plain puzzle files the user supplies. |
| S2: retrieve parameterised reasoning skeletons by **generative** isomorphism | **Absent.** No generative model; `suggest` counts structure. |
| S3: map the new problem's values to the skeleton's variable slots | Similar in spirit to a lens map, but the user writes the map; puzzlith never builds one. |
| S4: fill the values in and generate the output under the skeleton | **Absent.** puzzlith generates no answer. |

Does not read as published. Recheck if granted.

### CN122433858A, Beihang University (pending)

Solving large optimisation problems with similar small subtasks. Priority
2026-03-06. Status: pending, substantive examination since 2026-08-07.

| Claim 1 element | puzzlith |
| --- | --- |
| Generate an initial population by a **swarm optimisation** algorithm | **Absent.** |
| Build lower-dimensional subtask populations and **co-evolve** them in a network | **Absent.** |

Does not read as published. Recheck if granted.

## Suggestions (`suggest`)

### US10657574B2 and US11354720B2, Adobe

Item recommendation. Priority 2016-09-13 (both). Status: granted, active
(4th-year fees paid 2023 and 2025-12); expected expiry 2038-09-04 and
2036-11-26.

| Claim 1 element | puzzlith |
| --- | --- |
| Positive-interest information from **users' interactions** with items | **Absent.** No user data. |
| A similarity matrix modelled as a **product of two rank-limited matrices** | **Absent.** Similarity is a direct cosine of counts; nothing is factorised or learned. |
| Pick items to display from the similarity values | Present only in the general sense that the closest names are printed. |

Does not read.

### US9547821B1, IBM

Deep learning for algorithm portfolios. Priority 2016-02-04. Status:
granted, active (8th-year fee paid 2024).

| Claim 1 element | puzzlith |
| --- | --- |
| Turn a problem's text into a **grey-scale image** and rescale it | **Absent.** |
| Train a **convolutional neural network** to pick solvers | **Absent.** |

Does not read.

### US8874629B2, D-Wave

Remote quantum problem solving. Priority 2006-06-20. Status: granted,
active (12th-year fee paid 2026-04), expected expiry 2028-07-09.

| Claim 1 element | puzzlith |
| --- | --- |
| A **quantum processor** with qubits and couplers | **Absent.** |
| Remote access over a network, with an accounting manager | **Absent.** |

Does not read.

### US11132422B2, Fujitsu

Automating NP problems on annealers. Priority 2019-06-20. Status:
granted, active (4th-year fee paid 2025), expected expiry 2039-12-17.

| Claim 1 element | puzzlith |
| --- | --- |
| Display a **user interface** of problem-taxonomy options | **Absent.** Command line only. |
| Call an **optimisation solver machine** to solve | **Absent.** `suggest` solves nothing. |
| Construct an NP formulation by mapping the parameters to solver attributes | **Absent.** puzzlith never writes a map. |

Does not read.

### CN121412643A, Beihang University (pending)

Scheduling SMT solvers. Priority 2025-10-27. Status: pending, substantive
examination since 2026-02-13.

| Claim 1 element | puzzlith |
| --- | --- |
| S1: extract a feature vector from each problem instance | **Present in kind.** `count` makes an integer structure vector per puzzle. |
| S2: **cluster** the vectors and store cluster centres | **Absent.** Nothing is clustered. |
| S3–S4: tune solver sequence and time hyperparameters by **Bayesian optimisation** | **Absent.** |
| S5: match a new instance to the nearest centre and **run** the tuned solver schedule | **Absent.** The nearest names are printed; no solver runs. |

Does not read as published. Recheck if granted.

### CN122797851A, Wuhan University of Science and Technology (pending)

Recommending flow-shop scheduling algorithms. Priority 2026-06-08.
Status: pending, published 2026-09-22.

| Claim 1 element | puzzlith |
| --- | --- |
| **Run every candidate algorithm** on every instance and label the best | **Absent.** |
| Extract meta-features per instance | Present in kind (structure counts). |
| Train a **Stacking** meta-learner on the labelled features | **Absent.** No training. |

Does not read as published. Recheck if granted.

## Not in force

These were read too. None can be infringed today, so their claims are not
split here.

| Number | Holder | Status on the read date |
| --- | --- | --- |
| US9659253B1 | IBM | Lapsed for an unpaid fee, effective 2021-05-23 |
| US7587376B2 | IBM | Lapsed for an unpaid fee, effective 2013-09-08 |
| US7890439B2 | Microsoft | Lapsed for an unpaid fee, effective 2023-02-15 |
| US7664720B1 | MathWorks | Lapsed for an unpaid fee, effective 2022-02-16 |
| US11169776B2 | Intel | Lapsed for an unpaid fee, effective 2025-11-09 |
| US20150095389A1 | Oracle | Application abandoned, 2017-11-28 |
| WO2020179624A1 | NTT | Ceased; no national phase entered |
| CN113095466A | Dalian University of Technology | Application deemed withdrawn, 2026-03-06 |

## Rechecking

A "does not read" verdict holds for the claims read on the date above.
Recheck when:

- **A pending application is granted:** US20230092574A1 (allowed, grant
  expected), CN122133800A, CN122433858A, CN121412643A and CN122797851A.
  Read the granted claim 1 again; claims are often narrowed, sometimes
  reworded.
- **The code changes an absent element into a present one.** The closest
  calls are marked above: a pseudorandom salt in `oracle` draws (Oracle
  EP3987389B1), clustering or solver runs in `suggest` (CN121412643A), or
  any model in `lens` or `suggest`.
- **A lapsed patent is restored.** The USPTO can accept a missed fee late
  if the delay was unintentional, and a petition filed more than two years
  after the lapse needs a further showing. The most recent lapse here is
  Intel US11169776B2 (2025-11). Look again at the legal events of any
  lapsed patent before relying on it.
