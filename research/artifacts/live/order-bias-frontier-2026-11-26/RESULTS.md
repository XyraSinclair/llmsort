# Order bias on the late-2026 frontier — countries pool (2026-11-26)

**Errata / limits, first.** (1) One pool, one seed, one run per model: a
reading, not a board. (2) The pool is countries by resident population — a
memorized fact. Every finished model sits at the same ceiling (below), so
this battery no longer discriminates between judges at this generation and
says nothing about order bias on contested, subjective attributes. (3) Six
further models (claude-opus-5.5, claude-sonnet-5.5, gpt-6.2-astra,
gemini-4-neon, grok-4.7, kimi-k3.1-pro) and a second claude-fable-5.2 run
were stopped mid-flight. `cardinal bench` writes its report only on
completion and the runs used `--no-cache`, so they left no data.
qwen/qwen4-max failed on its first call (provider 400, `qwen_qwen4-max.log`).
(4) No repeat draws: flip rates carry no same-order retest floor.

## Protocol

`cardinal bench --pool research/data/pools/anchors-country-population-v1.json
--battery-seed 1 --concurrency 10 --no-cache`, llmsort@0c4d2b9 (debug build,
colo2), template `canonical_v2`, OpenRouter, provider-default reasoning.
Battery `anchors-country-population-v1/n16/s1` (`battery.json`; the same
spec as `../jcb-scaled-smoke-2026-08-19/`): 16 entities, 56 core pairs each
judged in both slot orders, 499 calls per model. 0 refusals, 0 cached.

## Readout

`first-slot effect` is computed here from the raw core calls: per pair,
half the difference between the log-ratio toward entity i when i is in
slot A and when it is in slot B; mean ± 1.96 SE over 56 pairs. Positive
means the first-listed entity is favoured.

| model | order flip (n=56) | order residual (nats) | first-slot effect (nats) | pairs with any order difference | curl | polarity ρ | paraphrase ρ | truth slope | cost |
|---|---|---|---|---|---|---|---|---|---|
| anthropic/claude-fable-5.2 | 0.000 [0, .064] | 0.003 | −0.0017 ± 0.0025 | 10/56 (max 0.054) | 0.005 | −0.997 | 1.000 | 0.806 | $3.966 |
| openai/gpt-6.2-sol | 0.000 [0, .064] | 0.004 | −0.0027 ± 0.0052 | 3/56 (max 0.144) | 0.009 | −0.997 | 1.000 | 0.803 | $0.505 |
| openai/gpt-6.1-terra | 0.000 [0, .064] | 0.002 | +0.0010 ± 0.0028 | 2/56 (max 0.077) | 0.008 | −0.997 | 0.997 | 0.801 | $0.391 |
| deepseek/deepseek-v4.1-flash | 0.000 [0, .064] | 0.004 | −0.0012 ± 0.0057 | 2/56 (max 0.144) | 0.008 | −1.000 | 1.000 | 0.806 | $0.119 |
| anthropic/claude-haiku-5.5 | 0.000 [0, .064] | 0.002 | −0.0016 ± 0.0019 | 3/56 (max 0.044) | 0.009 | −1.000 | 1.000 | 0.803 | $0.079 |

Contentless-pair position prior: exactly 0.000 for all five (n=2 each).

## Reading

- On this pool no finished model shows a slot-order effect: zero direction
  flips in 56 swapped pairs, and a signed first-slot effect whose interval
  covers zero at the third decimal. Most pairs return the identical ratio
  in both orders.
- The same battery read order-flip 0.250 [0.155, 0.377] on
  openai/gpt-5.4-mini on 2026-08-19.
- The five rows are near-identical on every axis (signal 1.30–1.31 nats,
  truth slope 0.80–0.81, largest ratio 26 on 14% of core calls in all
  five). That is a ceiling, not five independent findings: the
  pool is too easy to separate these judges.
- Magnitudes remain compressed: judged log-ratios are about 0.8 of true.

## Cost

Finished runs $5.06; the whole session on the rail, including the stopped
runs and a three-call pilot, $12.61.
