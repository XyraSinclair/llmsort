# llmsorting.com — program

Sorting a list well is where judgement becomes action: every allocation,
priority queue, grant screen, moderation decision, and "which matters more"
is a sort. Language models can sort — sometimes, for some attributes, under
some presentations. This program exists to make *when* they can into a
measurement people can read, to make it cheaper to obtain, and to try every
trick in the book with evidence attached.

llmsorting.com is the technical and demonstrational hub. It does not host
the engine, the ledger, or the benchmark; it uses all three:

| Surface | Role | Repo |
|---|---|---|
| llmsort (engine) | pairwise-ratio elicitation, IRLS solve, uncertainty, active planning, evidence packs | this repo (`XyraSinclair/llmsort`, public, GitHub) |
| openpriors.com | the ledger: provenanced judgement records, cardinal scores fitted from ratio judgements, per-model reliability | a private repository (web surface `openpriors`) |
| pairwiseratio.org | the benchmark: Judge Coherence Benchmark — does the judgement survive order swaps, polarity, paraphrase, cycles | `sites/pairwiseratio.org/` in the same private repository |
| **llmsorting.com** | methods, tricks, robustness metrics, demos, evidence packs, and the program itself | `sites/llmsorting.com/` in the same private repository |

Status labels used throughout: **PLANNED** (designed, no run) · **IN FLIGHT**
(running or under review) · **EXECUTED** (observed after-state, evidence pack
committed).

## 1. The book of tricks (methods catalog)

Every method is a point in arity × scale × output-form (llmsorting,
`research/notes/FIRST_PRINCIPLES.md` §2). What each yields, what breaks, and its cost
shape:

| Method | Yields | What breaks | Cost shape |
|---|---|---|---|
| Pointwise rating ("rate 1–10") | ordinal-ish score per item | anchor drift, cluster at 7–8, no error bars | O(n) |
| Listwise ("sort this list") | an order, in one call | position bias, context limits, silent drops and hallucinated items | O(1) calls, O(n) tokens, unbounded error |
| Pairwise ordinal ("which is more?") | direction per pair | magnitude-blind; naive schedules O(n²) | O(n log n)–O(n²) |
| Comparison-sort with an LLM comparator (merge/quick/tournament) | an order in O(n log n) comparisons | one wrong comparison propagates; no uncertainty; assumes transitivity | O(n log n) |
| Pairwise ratio (llmsorting `canonical_v2`) | log-ratio measurement per pair → cardinal latents ± σ | needs a solver; ratio ladder must be native to the model | O(n) at 4·n default budget, active |
| Counterbalancing (both presentation orders) | position bias measured, not assumed | doubles calls unless planned | ×2, folded into budget |
| Repeat draws / temperature | choice probabilities per pair → stochastic transitivity | cost multiplies by draws | ×k |
| Logprob / PMF evidence (`ratio_letter_v1`, `ordinal_letter_v1`) | the model's whole answer prior in one call (≤ log₂ 52 ≈ 5.7 bits) | not every provider exposes logprobs; reasoning models often don't | same price as a point |
| k-wise nominal ("which is most") | 1 winner among k → k−1 implied dominations | lowering to pairwise loses magnitude | O(n/k · log) |
| Best–worst scaling (MaxDiff) | best AND worst of k → 2k−3 implied pairs per call | ordinal; PMF hard past small k | high info per call |
| **Setwise ratio with cached prefix** (E1) | k−1 independent log-ratios per call; entities cached, attribute swapped | shared-call correlation; provider cache thresholds | prefix paid once per subset, then attribute-only |
| Active pair selection (effective resistance) | spend the next comparison where it buys the most order information | must beat uniform random — measured, not assumed | planner overhead only |
| Attribute health probes (`--two-sided`, `--also-by`) | evidence the attribute even coheres for this judge | extra runs | ×2–3 |
| **Rating in a window on a typed judge** (E16) | one level per item among 24 labelled peers, window fixed effect; the whole PMF per item, no generation | the judge's knowledge ceiling, invisible per item; soft attributes of bare labels | O(n) per round, $.0012 per 200 items, ceiling in two rounds |

## 2. The grok gauge — when a model sufficiently groks a transitive attribute

Definition. A judge *groks* an attribute over an entity pool when its
judgements behave like noisy readings of one latent scalar: the root claim
`m(A,B) = s(A) − s(B)` in log space holds up to noise. Grokking is a property
of the triple (model, attribute wording, entity pool), never of a model alone.

The gauge is a small set of falsifiable readouts, each with a denominator and
a null. All of them already exist as engine diagnostics in llmsorting; the
program's contribution is a fixed protocol, a public presentation, and
calibration against ground truth.

| Readout | Test | Null (what a non-grokking judge shows) | Engine seam |
|---|---|---|---|
| Order invariance | same pair, slots swapped: direction agreement; mean \|Δ ln r\| | 50% agreement (coin flip) | counterbalanced pairs; openpriors "order agreement" |
| Reciprocity | "how many times more" vs "how many times less": ln r₊ + ln r₋ ≈ 0 | drift ≫ 0 | JCB reciprocity |
| Direction transitivity | over triads with repeat draws: WST/MST/SST violations deeper than 2 SE | cycles beyond sampling noise | `experiments/src/transitivity.rs` |
| Multiplicative closure | triangles: ln r_ab + ln r_bc + ln r_ca ≈ 0 — cyclic residual fraction (Hodge curl), frustration | curl mass ≫ noise floor | `rating_engine` Hodge split |
| Polarity | negated attribute: correlation of latents ≈ −1 | ≈ 0 (attribute ignored) or > 0 | JCB polarity |
| Paraphrase | reworded attribute: rank correlation ≈ +1 | low | JCB paraphrase / `--also-by` |
| Signal | spread of latents beyond posterior noise | flat | signal gate |
| Null calibration | irrelevant attribute: no phantom structure | structure appears anyway | JCB null |

Composite (JCB): signal × mean coherence, so a constant judge scores 0 and a
decisive incoherent judge scores low.

Legibility for people. Three bands, stated as conventions to be calibrated
(PLANNED, E2): **grokked** (order agreement ≥ 0.9, zero WST violations
beyond 2 SE, curl fraction ≤ 0.1, polarity ≤ −0.8, paraphrase ≥ 0.8),
**partial**, **not**. The bands are earned, not decreed: E2 runs the gauge
on the anchor tier (countries by population, rivers by length — attributes
with known true ratios) where grokking is externally checkable, and adjusts
the thresholds until the gauge agrees with truth there. Only then does it
get applied to attributes without ground truth. Every band shown carries its
denominators (pairs, triads, swapped pairs, runs) next to it.

## 3. Experiment ladder

Each experiment produces one evidence pack (report.json, trace.jsonl,
RESULTS.md with denominators) and one page here.

- **E1 — setwise ratio with a cached entity prefix.** k ∈ {3,4} entities in
  the prompt prefix, attribute in the suffix; k−1 independent log-ratios per
  call lowered to pairwise evidence; counterbalanced by pivot rotation; solve
  and compare against the canonical pairwise sort on the same items; report
  cache_read_tokens fraction, pairwise-equivalent observations per dollar,
  Spearman/top-k agreement. Design in §4. **EXECUTED** 2026-08-15
  (llmsorting `experiments/examples/setwise_cached.rs`, pack
  `research/artifacts/live/setwise-cached-2026-08-15/`, llmsorting@412bd3d):
  gpt-4.1-mini, 372/372 calls parsed, $0.209. Caching confirmed — 75–78%
  cached fraction on tail-attribute calls; 5,370 pairwise-equivalent
  obs/$ vs 2,049 pairwise (2.6×). Pathology found: pivot halo — 795/870
  ratios < 1 (mean −0.95 nats), pivot rotation flips 80–93% of implied
  directions (pairwise positional flips: 6–38%). Agreement ρ 0.29–0.81
  by attribute. Next: reciprocal-frame prompt or per-call pivot-effect
  term in the solver before k-wise earns a promotion.
- **E10 — the family sweep instrument (NORTH's native unit of work).** Per
  pair over one prefix: {A, A′, ¬A} × both orders; the scaling evidence and
  the reliability reading (paraphrase ρ, negation ρ, order residual, null
  calibration) from the SAME calls. Mechanical gate closed: attribute-LAST
  ratio-letter twin (`ratio_letter_attrlast_v1`, same alphabet/parser,
  pair-keyed provider cache routing). **EXECUTED** 2026-08-29
  (`experiments/examples/family_sweep.rs`, pack
  `research/artifacts/live/e10-family-sweep-2026-08-29/`, 960 calls,
  $0.25, gpt-4.1-mini, 3 pools × 2 template orders): (1) cache economics
  CONFIRMED where the floor allows — long entities (arxiv12) attr-last
  reads 38.5% cached input, $0.046 vs $0.065 attr-first (−29%); short
  pools cache 0% under the ~1024 floor either way, and attr-first can
  never cache long-entity pools (its shared prefix is only
  system+attribute). (2) The cache-native shape is NOT free: attr-last
  roughly halves truth accuracy on countries (ρ 0.28 vs 0.64, replicated
  0.30/0.74), drops arxiv paraphrase coherence (0.23 vs 0.55), and is the
  only variant that refuses (21–25 battery refusals vs 0) — the judge
  attends worse when the question follows the entities. (3) The reading
  works: nulls exactly 0.000, order residual 0.04–0.28 nats, negation
  coherence exposed as the weakest judge axis (wrong-signed on countries
  attr-last), with visible run-to-run ρ noise at n=20–32 pairs. Next: can
  a cheap attribute PREVIEW line (before entities, byte-stable across the
  family? it is not — measure the trade instead) or a two-phase read
  recover attr-first accuracy at attr-last prices; negation-coherence
  cell on a stronger judge.
- **E9 — NORTH head-to-head: single-token PMF vs JSON rail.** The 10x-core
  decree's premise, measured (design: research/notes/NORTH.md). `llmsort sort` on 6
  items x 24 comparisons, gpt-4.1-mini, both templates, pack-local
  replayable caches. **EXECUTED** 2026-08-19 (pack
  `research/artifacts/live/north-e9-2026-08-19/`): at identical cost
  ($0.0048 vs $0.0044), ratio_letter_v1 reads stat error +-0.020 vs
  +-0.464 (23x), order residual 0.034 vs 0.178 nats (5x), rank risk 1.88
  vs 2.79; rankings agree rho 0.886. Flag: frustration HIGHER on the
  letter rail (16.9% vs 11.5%) — instrument sensitivity vs judge
  cyclicity, E10 must separate. Next: E10 family sweep (cached pair
  prefix x {A, A', not-A} x orders → scaling + reliability reading from
  the same calls). Addendum 2026-09-05 (deconfounded, within-call):
  E9 compared two templates, so prompt and readout were entangled;
  the production ledger's ratio_letter rows carry PMF moments AND the
  plain verdict from the same call, so the ablation runs confound-free
  (`research/notes/logprob-efficiency-2026-09-05/`, 72,813 rows, 37
  gemma4-12b runs). Split-half Kendall-tau budget curves: sign-only
  needs 1.4–2.8× the comparisons at small budgets, and past ~30% of
  production budget it cannot match at all — on near-tie pools
  (|mu| ~ 0.02–0.06 nats) the binary channel saturates at tau 0.16
  where moments reach 0.49 (reversal rate 0.39 vs 0.24). Point/sign
  arms were built from the PMF mean, so the gaps are lower bounds.
- **E8 — whitespace-jitter repeat probes.** Probe the same structured
  judgement K times, probe k widening 1-3 seed-chosen word gaps in the
  attribute prompt (deterministic, blake3(text,k)) so each probe is a
  distinct cache key: draws accumulate and replay instead of colliding
  into the one cached judgement; pooled by `repeat_pooling` (DL
  heterogeneity floor). **EXECUTED** 2026-08-19 (`cardinal probe`,
  experiments/src/probes.rs, pack
  `research/artifacts/live/whitespace-probes-2026-08-19/`): 6 entities x
  6 probes x ring, 36 calls, $0.003, deepseek-v4-flash. Jitter moves the
  answer on most repeat draws (duplicate rate 17-40% across two runs);
  one pair split on DIRECTION across probes in both runs — single-probe
  elicitation hides that class entirely. sigma_b2 > 0 even at n=6.
  Next: K-vs-precision curve; jitter-vs-plain-resample A/B (no-cache
  rail); opt-in repeat mode in sort.
- **E2 — grok gauge calibration on anchors.** Anchor entity pools with true
  ratios; several models; the gauge's bands tuned where truth exists.
  **EXECUTED** 2026-08-15 (llmsorting `experiments/examples/anchor_gauge.rs`, pack
  `research/artifacts/live/anchor-gauge-2026-08-15/`, llmsorting@2927642):
  3 pools x 16 entities x {gpt-4.1-mini, gpt-5.4-nano}, 768/768 calls,
  $0.107. Bands separate models (mini partial everywhere, nano not
  everywhere — matching truth-rho order in every pool) but the composite
  loses component resolution (truth rho 0.965 and 0.350 both "partial");
  no cell reached grokked — order>=0.90 and polarity<=-0.80 too strict at
  a 64-comparison budget. Evidence-backed proposal on file: gate on
  curl<=0.10 AND order>=0.70 (6/6 separation here), polarity demoted to
  diagnostic. Judges compress true log-ratios ~1/3 (slopes 0.55-0.68)
  wherever rank is good. WST unmeasured (no repeat draws) — next
  calibration round adds repeat-draw triads and a higher budget arm before
  bands are adopted.
- **E3 — attribute-swap economics.** A attributes over one fixed entity block:
  measured cost per attribute as A grows, versus pairwise per attribute.
  **PLANNED** (falls out of E1's harness).
- **E4 — comparator-sort zoo.** Merge sort, quicksort, tournament, and the
  active planner over an LLM comparator with measured noise: comparisons to a
  certified top-k, error under intransitivity, on simulation and one live
  pool. **PLANNED.**
- **E5 — listwise vs pairwise vs setwise.** Folded into E6 as its `order`
  arm (2026-08-22): the consumer's decision is best–worst vs plain listwise
  vs pairwise at adequate agreement per dollar, so listwise is E6's
  efficiency denominator, not a separate sweep. **FOLDED.**
- **E6 — best–worst scaling instrument.** The highest-value missing cell in
  the instrument grid. Design climbed 2026-08-22 (parsimony climb, 5 rounds,
  18 accepted deletions; ledger in hill-climb-parsimony@afa53e4). Target use:
  reranking web-search results under a custom user prompt where an adequate
  quality adjustment, not a certified order, is the bar. Shape: a diff to
  `experiments/examples/setwise_cached.rs`, no new file — `--answer
  {ratio,bw,order}`; `ratio` is the existing pivot-ratio arm on the existing
  pair-cover design, untouched; `bw` (two slot letters: best, worst) and
  `order` (full order of the k slots) are point answers, no logprobs, on a
  chunk design derived from the mode: `--presentations` rounds of seeded
  shuffle → even split into ⌈n/k⌉ groups, call count printed up front. One
  parse target `Slots(Vec<usize>)` (length 2 or k, distinct; anything else
  is malformed, never a default); one tier-lowering — tiers
  [[best],[rest],[worst]] for `bw`, singletons for `order` — emitting every
  cross-tier pair as an ordinal `Observation` at the existing
  `FIXED_BUCKET` magnitude into the same `RatingEngine` (2k−3 and k(k−1)/2
  fall out). `SyntheticJudge` gains one branch (perturb latents per slot,
  sort; `order` emits the order, `bw` the two ends). Readouts added:
  `first_by_slot`/`last_by_slot` histogram (position bias, measured) and
  `SolveSummary.components` surfaced — arm flagged `disconnected` when > 1
  (no silent drops; the harness had no such flag). Everything else —
  pairwise baseline arm, Spearman/top-k, SpendMeter cap, trace, pack — is
  the existing harness. Offline synthetic judge first ($0), then live under
  the cap on the DeepSeek V4 Flash lane. Rejected deletion, recorded as an
  invariant: the `order` arm stays — it is the denominator of the
  efficiency claim. **EXECUTED** 2026-08-22 (llmsort@b956445, pack
  `research/artifacts/live/best-worst-2026-08-22/`): deepseek-v4-flash,
  n=24, k=8, three attributes (two rubrics + one plain user-prompt string),
  two pools, m∈{3,6}; 216 setwise calls, 216/216 parsed, all graphs
  connected, $0.27 total. `order` (plain listwise, 9 calls/attribute) agrees
  with the 96-comparison pairwise sort at ρ 0.64–0.92 (median 0.80) for ~¼
  its dollars per item, against a pairwise test–retest ceiling of 0.83–0.94;
  its own test–retest (m=3 vs m=6) is 0.88–0.94. `bw` at the same price:
  ρ −0.18–0.76 (median 0.25), test–retest 0.46–0.85 — refuted as built (13
  obs/call vs 28, worst-pick is weak). Position bias measured: last slot
  ranked last 2.2× fair share (order), 1.9× (bw); first slots under-picked.
  Reading: in the adequate-adjustment regime the listwise arm the climb kept
  as the denominator is the instrument; the "highest-value missing cell" is
  not. Addendum 2026-08-23 (llmsort@328d212, +$0.13): `--repeats` yields an
  **order-sensitivity gauge** — direction-flip rate across shuffled
  re-presentations of the same subset — the first thing to run in a new
  domain; live it separates flaky attributes (impact_per_dollar ~0.34) from
  stable ones (user-prompt ~0.14) and flags exactly the cell where k = 12
  collapsed. k sweep: k = 6–8 is the band; $/item ~flat in k, so take the
  largest k the flip rate tolerates. Robustness matrix 2026-08-23
  (llmsort@78d2a85+37ca9e4+bb41bd6, +$0.87, 9 runs): delimiter
  {xml,bracket,dash} is a free parameter; entity size 400–8000 chars holds
  (~100-token entities are the flakiest cells and the gauge says so);
  the instrument transfers to gpt-4.1-mini and gemini-2.5-flash and to a
  second corpus family (150 arXiv abstracts, paper-native attributes) —
  weak cells move with (model, attribute) and the gauge screens them
  one-sidedly: over all 38 live cells, flip < 0.20 ⇒ ρ ≥ 0.64 (median
  0.79); every ρ < 0.61 had flip ≥ 0.21. gemini emits partial orders on
  one attribute (strict parse rejects; 6/36 calls). Remaining caveats:
  single-run pairwise baselines on the new cells; no PMF arm (E7).
  **Graduation gate** (making README's "graduates only on evidence"
  specific for `order`): the recipe — r = 2 flip-rate gauge first, then
  k = 6–8 listwise → tier-lowering → solver — enters the crate's promised
  surface (a mode beside `sort_documents`) when: ≥ 2 model families at ρ
  inside the same-model pairwise test–retest band at ≤ ½ pairwise $/item
  on the same pool ✅ (deepseek at its 0.83–0.94 ceiling;
  **gpt-5.6-luna** — the search repo's model — pairwise band
  0.94/0.95/0.94 with order at that ceiling on the stable attributes,
  0.89/0.92, at ~⅓ the $/item, gauge flagging the one below-band cell;
  gpt-4.1-mini is the cautionary third point: its pairwise baseline
  itself broke, 0.61, on the gauge-flagged attribute); ≥ 2 corpus
  families ✅; an entity-size map ✅ (400–8000, soft at ~400); delimiter
  verdict ✅ (free parameter); the gauge shipped as part of the recipe,
  not an optional extra ✅ — **gate closed 2026-08-24**:
  `rerank::setwise` (`sort_texts_setwise`/`sort_documents_setwise`,
  llmsort@9eda99c) ships the recipe with the gauge built in and the
  measured thresholds in its module docs; direct live verification
  (`setwise_api_check`, $0.01): 12/12 parsed, connected, flip 0.04, ρ
  0.88 against the harness's independent luna run — inside the
  instrument's own test–retest band. Bonus measured on luna's repeat
  run: identical prefixes hit the provider cache and the setwise arm
  cost 10× less — the cache-native prompt geometry paying off live.
- **E11 — anchored-ring chunk design.** The disjoint chunk design needs
  ≥ 2 rounds only to connect the observation graph; a cyclic design whose
  consecutive groups share `overlap` anchors (last window wraps) is
  ring-connected in ONE round — ⌈n/(k−o)⌉ calls instead of 2·⌈n/k⌉.
  Question: does structural connectivity substitute for a second round of
  observations? `setwise_cached --design ring --overlap 2`
  (llmsort@04c299a). Offline (n = 24, k = 8, synthetic judge): ring
  m1r1 = 4 calls/attr, connected, ρ 0.78–0.89 vs disjoint m2r1's 6 calls
  at 0.78–0.90 — same adequacy, ⅔ the calls; ring m1r2 = 8 calls with
  the gauge vs disjoint m2r2's 12 (0.81–0.94 vs 0.89–0.92). **EXECUTED**
  2026-08-24 (llmsort@37aba66, +$0.18): live on deepseek AND luna, ring
  m1r2 (8 calls) matches the 12-call disjoint agreement (0.81–0.91);
  ring m1r1 (4 calls) is the connected adequacy floor, ρ 0.70–0.79,
  gauge-blind. Structure substitutes for the second round. Shipped: ring
  is now the crate default (`SetwiseDesign::Ring`, llmsort@b3534f9) —
  a 24-item sort through the promised API costs $0.0054, verified live.
- **E7 — PMF evidence per instrument.** Where providers expose logprobs,
  separation per dollar versus point answers, per instrument. For the
  `order` instrument (2026-08-24, `--logprobs`): each implied pair enters
  the solver through the measured-precision channel
  (`Observation::from_log_ratio_moments`) as a two-point mixture at the
  fixed magnitude m — right with probability q = max(0.5, √(p_i·p_j))
  from the emitted letters' token probabilities — mean m(2q−1), variance
  4m²q(1−q); deterministic emission recovers the point lowering, hesitant
  positions shrink with inflated variance. The q form is a stated modeling
  choice; the experiment measures whether it buys agreement or gauge
  robustness per dollar against the unweighted twins (E11 ring-m1r2,
  run8 ax150-ring2). **EXECUTED — REFUTED** 2026-08-24 (run10, $0.21,
  RESULTS.md addendum): logprob coverage was total (344/344 calls, both
  models), and the weighting made agreement WORSE in 10 of 12 cells
  (median −0.09, worst −0.30; flips unchanged). Sequence-position token
  probability measures continuation confidence, not judgment correctness;
  mid-list pairs get systematically down-weighted. PMF evidence stays
  where E9 measured it paying: single-token answer rails. The order
  instrument keeps its plain lowering; `--logprobs` stays in the harness
  as the recorded refutation apparatus.
- **E14 — the funnel (screen → refine), the top-k product recipe.** What
  reranking users actually want is "the best 10 of 150", not a full order.
  Two-stage: a whole-pool screen (setwise ring rounds=2 — or pointwise, the
  folk contender whose tie blocks should hurt exactly at the slice cut),
  then the pairwise path with certified `top_k` on the top-30 slice.
  Composed from the promised surface (`experiments/examples/funnel_topk.rs`),
  judged against run7/run8's full-pairwise references and the pw17~pw18
  top-10 overlap ceiling. 12 cells: 2 stage-1 kinds × 3 attributes ×
  {deepseek, luna}, n=150, seed 18. **EXECUTED** 2026-08-24 (run9, $0.42,
  RESULTS.md addendum): the meta-finding is the ceiling — full pairwise
  reproduces its own top-10 at only 0.3–0.7 across seeds, so top-10-of-150
  on subjective attributes is intrinsically unstable at a 4n budget for
  every method. The funnel brackets that ceiling in every cell at 0.3–0.6×
  the cost; refinement beats screen-alone everywhere; the screen must be
  setwise (slice recall 0.7–0.9 vs pointwise's erratic 0.3–1.0 — the E12
  tie blocks bite exactly at the slice cut). Recipe: setwise rounds:2
  screen → top-3k slice → pairwise `top_k` refine.
- **E12 — the folk baselines, measured + truth anchors.** What a person
  tries first is pointwise "rate 0–100" (one entity per call) and
  single-call listwise (paste the whole list, one call); the book of tricks
  §1 asserts their failure modes on authority, with no measurement. Harness
  (llmsort, 2026-08-24): `--answer point` (strict integer 0–100 parse;
  scores ARE the latents, no solver; `--ks 1`; missing scores imputed
  loudly, never silently) and `order --ks n` (slot alphabet extended A–Z,
  order output cap scales with k), plus `--min-entity-chars` so
  intrinsically short corpora don't collide with the truncation knob. The
  truth arm: the E2 anchor pools (countries by population, rivers by
  length — bare names, ultra-short entities) as harness corpora with
  committed truth files (`data/anchors_*.json`), so every instrument gets
  an ACCURACY reading against external truth, not just agreement with the
  same model's pairwise sort. Cells: {point, single-call listwise, ring
  k=8 r=2, pairwise} × {manifund n=24, countries n=16, rivers n=16} ×
  {deepseek-v4-flash, gpt-5.6-luna}. **EXECUTED** 2026-08-24 (run7 with
  E13, $0.79 total, pack `research/artifacts/live/best-worst-2026-08-22/`
  RESULTS.md addendum): pointwise's tie pathology measured (deepseek: 3
  distinct values over 16 rivers, truth-ρ −0.19; luna finer, 0.75–0.93 vs
  pairwise on manifund — competitive on stable attributes, no magnitudes,
  tie-block top-k); single-call listwise holds at n=24 only where the
  gauge is clean and broke parse once at k=24; truth anchors: ring
  truth-ρ 0.91/0.86 vs pairwise's own 0.87/0.97 on countries, and on the
  close-packed rivers pool pairwise itself collapses (0.31/0.10 vs truth)
  while setwise arms degrade gracefully (0.55–0.71) with the gauge
  flagging the worst cell. The folk methods are special cases the
  instrument dominates: same or worse accuracy, no warning light.
- **E13 — n-scaling.** Every prior cell is n=16–24; people's lists are
  50–500. Ring k=8 r=2 and pointwise at n=150 (the full arXiv corpus,
  3 paper attributes) against the full pairwise baseline (600
  comparisons/attr): does the recipe hold at 6× the n, what does the cost
  curve do, and single-call listwise cannot even express n=150 (26 slot
  letters) — that boundary is itself the table-stakes reading. **EXECUTED**
  2026-08-24 (run7): at the SAME per-item budget as n=24 (2.67
  slot-appearances/item), ring agreement falls (luna 0.81–0.91 → 0.55–0.71)
  and the gauge says so (flips 0.15–0.28); pointwise at n=150 is
  ρ-competitive with ring (luna 0.51–0.77) but with 26–38-way tie blocks;
  the instrument triangle (ring~point 0.31–0.61) shows no arm is a clean
  gold at this budget — the 600-comparison pairwise baseline covers 5% of
  pairs. Per-item budget does not transfer across n: graph diameter grows
  with n/(k−overlap). Close-out (run8, seed 18, $0.66): the n=150 pairwise
  ceiling is itself 0.68–0.89 (test–retest at 600 comparisons), and ring
  `rounds: 2` (100 calls/attr, ~5.3 slot-appearances/item) lands within
  0.02–0.07 of that ceiling on every attribute for both models (luna
  0.77/0.87/0.79 vs 0.80/0.89/0.85) at ~1/6 the pairwise cost. Scaling
  recipe for n ≫ k: `rounds: 2`, everything else unchanged.
- **E15 — degenerate pools: does the gauge stay one-sided?** Every measured
  cell so far is a pool of genuinely distinct items; real user lists carry
  near-duplicates, boilerplate, and mixed quality. The gauge's promise
  (flip < 0.20 ⇒ trust) was measured only on distinguishable pools — a
  near-duplicate cluster could produce *stable-but-arbitrary* orders (low
  flips, meaningless ρ inside the cluster), which would break the
  one-sidedness silently. Design: take the arXiv n=150 frame, build three
  corrupted variants — (a) 30% exact-duplicate items under new ids, (b) 30%
  paraphrase near-duplicates (one cheap model pass, committed to the pack so
  the corpus is frozen), (c) 30% empty/boilerplate stubs — and run ring k=8
  rounds=2 + the gauge on each, same seeds/models as E13 (deepseek, luna).
  Readings: (1) does flip-rate rise on the corrupted cells (the gauge
  noticing) or stay low (the failure mode); (2) within-cluster order
  stability across seeds vs across-cluster ρ — the honest split; (3) does
  ±σ from the solver widen on duplicates (the pairwise path's answer to the
  same corruption, for the decision table). Verdict shape: either the gauge
  screen extends to degenerate pools as-is, or the docs gain a named
  precondition ("gauge assumes distinguishable items") with the measured
  counterexample. Budget ≤ $1 (6 corrupted cells × ~100 calls at E13 unit
  costs). **EXECUTED** 2026-08-25 (run11, 13 cells, $1.07, pack
  `research/artifacts/live/e15-degenerate-2026-08-25/`): (1) the gauge does
  NOT notice — corrupted-pool flips 0.11–0.24 sit at/below the clean run8
  baseline (0.15–0.25); ~45 degenerate pairs cannot move an aggregate over
  ~1,300 re-presented pairs. (2) Within-cluster order is seed noise: twin
  sign agreement across seeds 21–29/45 (chance 22.5), stub-cluster
  across-seed ρ ≈ 0, identical texts a median 10–17 ranks apart — while
  kept-105 across-seed ρ stays 0.73–0.92 and stubs sort to mean rank
  126/150. (3) σ covers it: twin gaps exceed joint 2σ in only 0–4/45 pairs
  per cell; mean σ unchanged vs clean (setwise 0.226 vs 0.227, pairwise
  ~0.57 both). Verdict: gauge thresholds unchanged; named precondition —
  the gauge certifies pool-level order, never item-level distinctions.
  Rank gaps smaller than the error bars are presentation, not measurement;
  read ±σ before trusting adjacent-pair distinctions. Anomaly logged:
  luna dup cells lost 4–24% of calls to transport errors (unattributed);
  para/stub clean.

- **E16 — the typed judge: what a 0.6B prefill-only reranker (hosted Jev,
  TypeSafe `jev-latest`, $0.042 per million input tokens, no generation)
  can sort, and the one recipe that wins.** Three packs, $4.2 in total.
  `research/artifacts/live/jev-bits-2026-09-19/` (bits per dollar per
  question form), `jev-highdim-2026-09-19/` (three prose cohorts × twelve
  attributes against two independent Fable reads and a gemma-4-31b setwise
  judge: Jev +.10 on abstracts, within .07 on prose; the definition beside
  the question is worth +.1–.2 ρ), and `jev-sortlab-2026-09-21/` —
  `report.html` is the one document, `report.py` regenerates it with no
  key from the committed traces. **EXECUTED** 2026-09-21 → 22. Sortlab
  ran eleven recipes round by round on 198 countries by true population
  and 150 arXiv abstracts by novelty, then six more fact cohorts, a
  two-day re-ask, eight wordings, 169 first names by four perceived
  attributes, and closed with a grid of 29 judgment designs × four cohorts
  × every budget: pairwise yes/no and ratio (all pairs, cycles, two-item
  states), triples, choice of highest / highest+lowest, per-item yes/no,
  ratings at 3–10 levels, k 2–48, two formats. Verdict: **a 24-item
  labelled state with one ten-level standing question per item, random
  windows, window fixed effect in the fit, repeated** — ρ .97 on countries
  for $.0024, composite .837 at $.005 over the grid, never beaten by more
  than .027 ρ anywhere (inside the judge's .03 wobble) while every other
  family loses to it by .05–.35 somewhere, worst on soft attributes, where
  pairwise forms ceiling .4–.6 against its .75. Level count is ordinally
  irrelevant (3 ≈ 10) and sets the cardinal slope; k = 48 adds nothing over
  24; choice-of-one collapses past k = 8; two-item states are the worst
  dollar. Anchored wide ratio (three pinned anchors, 1/100…100 ladder) is
  the cardinal recipe (slope .76 vs .40 free) and the best first round
  where the ceiling is under .9. Answers do not drift (r .995+ two days
  apart): cache forever. Jev cannot flag its own wrong items
  (confidence→error .02–.24): choose Jev or a frontier judge per attribute
  from a 24-item pilot; bare-name social attributes ceiling .6–.75 against
  Fable and escalate whole. Wording: one definition-carrying wording
  repeated; rewordings are a validity probe, never a way to buy accuracy;
  negation is not read, a persona replaces the construct. Not in the crate:
  llmsort has no typed-judge gateway; the recipe lives in the pack
  (`grid.py`, `lab.py`) until one graduates.

## 4. E1 design: setwise ratio, cached prefix

Prompt geometry (cache-native). Provider prompt caches key on an exact byte
prefix, so the byte-stable part goes first: system instructions, then the
`<entities>` block (k texts under slot letters). The attribute is the last
thing in the prompt. Swapping the attribute never touches the prefix, so
after the first call per (subset, presentation) every further attribute pays
only for the suffix and the answer. Provider facts to lean on and to
measure, never assume: Anthropic caches at explicit breakpoints with a
minimum cacheable prefix (≈1024 tokens; larger for the smallest models),
reads at ~10% of input price; OpenAI caches automatically for prefixes ≥1024
tokens, reads at 10–50% depending on model. Entity texts must clear the
threshold — that is a design input, not an accident.

Answer shape. Pivot slot A; the model returns `{"ratios":{"B":r_B,"C":r_C,
…},"confidence":c}` or `{"refused":true}`. Strict parse; a malformed answer
is a recorded failure, never a default.

Lowering. Each call yields k−1 independent observations `ln r_i` (slot i vs
pivot), weighted like a canonical point judgement. Implied non-pivot pairs
are linear combinations and are not added twice. The shared-call correlation
is an honest caveat, quantified later by comparing posterior widths against
the pairwise path.

Counterbalancing. Every subset is asked in ≥ 2 presentations (rotate pivot
and slot order); pivot-rotation disagreement is the position-bias readout.

Design. n = 8, seeded random k-subsets until every unordered pair is
covered ≥ 2 times; then A = 3 attributes over the same subset list.
Comparator: `sort_texts` with `canonical_v2` at the default budget on the
same items and attribute. Readouts: Spearman ρ, Kendall τ, top-1/top-3
agreement, calls, tokens, cache_read/write tokens, nanodollars, pairwise-
equivalent observations per dollar. Offline synthetic judge first ($0), then
live under a hard cap.

## 5. The Manifund campaign (three months of GPU work, scheduled)

Operator mandate 2026-08-16: the local judges must never starve. The campaign
is a manifest (`research/campaigns/manifund-3mo.json`) walked by a box-resident runner
on colo2 (`research/scripts/campaign_runner.py`, idempotent via `--resume-ledger` —
restarts re-buy nothing). Supply axes, all committed:

| axis | size | file |
|---|---|---|
| attributes | 1,010 Fable-authored subtle attributes (~39 families) | `research/batteries/fable_subtle_1000.txt` |
| entity pool | 40 curated → 1,263 full-corpus proposals | `research/data/manifund.txt`, `research/data/manifund_full.txt` |
| judges | gemma4-31b (live) · qwen38-27b · gemma4-26b-a4b (lanes activate when served) | manifest `base_url` per phase |
| phrasings | bare now; elaborated forms next Fable pass | `research/batteries/fable_subtle_1000_elaborated.txt` (pending) |
| repeat draws | seeds 2–3 with `--no-cache` (independent samples, not cache replays) | manifest phases |

Measured throughput: gemma4-31b 6.4 judgments/s (one 240-budget attribute
≈ 38 s; one full-pool 5,000-budget attribute ≈ 13 min). Ladder ETAs at that
rate: 40-pool passes ≈ 0.4 d each; full-pool passes ≈ 9 d each per judge per
seed. The manifest as committed schedules ≈ 55–75 days on the gemma lane
alone; the qwen and A4B lanes add ≈ 35 d when their serves are up.

What the data is FOR (the fascinating part — each lands as an analysis over
`ratiometer.judgments`, no new elicitation needed):

1. **Attribute quality at scale.** Cross-judge direction agreement over 1,010
   attributes ranks which subtle questions LLMs can actually answer — the
   32-attribute pilot already separated 'technical depth' (0.94) from
   'counterfactual impact' (0.62). Now with denominators in the thousands.
2. **The geometry of judgment space.** 1,010 latent scores per proposal →
   factor structure of what LLM judgment actually spans. Are 'poshness',
   'institutional insiderness', and 'quiet prestige' one axis or three?
   How many effective dimensions does a 31B judge have?
3. **Elaboration effect at scale.** The 12-attribute pilot showed +0.2
   agreement on the vaguest attributes and −0.1 on 'earnestness'. Over 1,010
   attributes this becomes a rule for when elaboration helps, not an anecdote.
4. **Grok-gauge distribution.** Curl, order-invariance, and WST (from the
   seed-2/3 repeat draws) per attribute — the E2 gauge applied over a
   thousand attributes instead of six cells.
5. **Ground truth (pending).** Funding outcomes are not checked in. Until they
   are, the campaign cannot claim which subtle attributes predict funding or
   where judges and funders disagree.

Public surface: **openpriors.com/manifund** (the private repository's route
`web/src/routes/manifund/+page.svelte`) renders the 40-pool slate re-rankable
by every judged attribute. Its dataset is a committed static snapshot
regenerated by `research/scripts/manifund_page_data.py` (extend `RUN_TAGS` as phases
land, then commit `web/static/manifund/data.json` in the private repository and
redeploy the `nucleus-web` scope).

## 6. Deployment

Static site, `site/` → colo2 `/srv/llmsorting`, served by Caddy
(`/etc/caddy/llmsorting.caddy`, `tls internal`, Cloudflare-proxied zone
`llmsorting.com`, zone id `15d09d3f83294e1a59691f1f1ba87f96`). `./deploy.sh`
rsyncs and verifies the live page. No build step; no framework.
