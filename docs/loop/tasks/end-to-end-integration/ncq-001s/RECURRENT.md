# NCQ-001S.2: native causal-prefix reciprocal-source diagnostic

**Authority:** CPU-only experiment on Mac, frozen NCQ `kv-ptr.uorbfy04` checkpoint. Research branch `ncq/001s-holistic-mechanism-20261201`, based on main `ed6d901b89ee99d08987f278b884547b660ced6c`. No model fitting, promotion, training, production changes, or GPU qualification. CI and PR deferred at owner's request.

## Inputs and reproducibility

The original Codex-4403 `projection.json` from Wick was verified bytewise against its published SHA-256 `e9e31fb4c76bb49d75cbf4eed1702053b147ca08ecd3afeb9dfedcb3e9a10d7e`. All 128 complete projection prefixes were independently checked against their `truth.jsonl` `prefix_u16le_sha256` receipts. The frozen NCQ model digest was verified as `672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e`. See `recurrent-inputs.sha256`; inputs deliberately remain external to the repo. These historically exposed human-question prompts do NOT constitute a prospective or independent generalization test. The NCQ checkpoint is **not** Codex-4403's trained reader.

Run from the checkout:

```sh
cargo test -q -p uor-r4-native-vector --example ncq001s_recurrent
cargo test -q -p uor-r4-native-vector source_reader --lib
cargo run -q -p uor-r4-native-vector --example ncq001s_recurrent -- ~/uor-r4-ncq-inputs/001s ~/uor-r4-ncq-inputs/kv-ptr.uorbfy04 > /tmp/ncq001s-recurrent.jsonl
python3 docs/loop/tasks/end-to-end-integration/ncq-001s/recurrent-summary.py /tmp/ncq001s-recurrent.jsonl
```

The native experiment steps the exact common prefix of each same-passage question pair once, clones that native session, then steps the actual original dialogue suffix of each question. The frozen model's integer sparse attention query, original source-key scores, positive sparse weights, lexical opening, recurrent carry/shift history and coarse/fine final hidden states are captured. The gold start and partner start are only used **after** inference to calculate reciprocal source-address margins, never as serving input. Every resolved source entry is checked against the corresponding original prefix token. This is a causal *prompt-boundary* diagnostic, not self-fed generation.

## Observations

| Metric | Fit 16 pairs | Historically held 16 pairs |
|---|---:|---:|
| Nonidentical carry/shift/coarse/fine state | 16/16 each | 16/16 each |
| Raw correct-source score exceeds paired alternative | 17/32 | 16/32 |
| Both questions have positive reciprocal margin | 1/16 | 0/16 |
| Correct source receives positive sparse weight | 0/32 | 1/32 |
| Expected opening token elected | 0/32 | 2/32 |
| Expected opening despite no correct-source support | 0/32 | 1/32 |

New native test 1/1 passed; existing source-reader tests 4/4 passed. Initial instrumentation used the full projected query vector when native `kv_forward` scores only the first `KV_KEY_DIM` coordinates. Corrected to native slice before completed measurement. Initial failed run produced no valid measurements. Corrected complete run exited 0 and emitted all 32 pair records. Raw `recurrent.jsonl` and deterministic `recurrent-summary.jsonl` are retained.

## Interpretation and falsification

The frozen recurrent state reacts measurably to question changes, falsifying the narrow claim that all such prompts yield identical recurrent state. This **does not demonstrate semantic encoding** or usable question discrimination. Only 1/32 question pairs achieved reciprocal raw source preference; only 1/64 sides gave the gold occurrence positive sparse support. Positive raw *relative* score does not imply selection among all prompt source keys. The principal observed break is between recurrent state change and attention-supported source election; lexical election adds further uncertainty. Two correct openings do not establish causal use of the gold source, since one occurred without gold source support. Per-token causal propagation, learned boundary release, and retention are NOT assessed here.

## Next strict experiments

1. Instrument original source **absolute top-K rank**, sparse threshold and distractor provenance (not just score versus partner), with native-score parity checks, without changing selection.
2. Controlled question exchange at identical source and matched positions; report the best competitor, positive support and lexical token before attempting any new learner.
3. Trace self-fed dynamics over multiple steps, including address/age/termination, on a separate prospective population; retain ordinary dialogue controls.
4. Do not tune this historical evaluation set. All promotion requires prior retained capability and independent authority.
