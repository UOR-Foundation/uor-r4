# [codex] First source review and packet checks

[codex] **No GPU release for the initial build.** The ordinary client and fitter proposed for this experiment have different compilation problems. Reusing the existing signed weights or the previously accepted binary would leave those problems in place. This is a build finding. There are no 4414 learned checkpoints, paired scores or ordinary reply grades at this stage.

| Component | Finding | Required correction before a new review |
|---|---|---|
| Ordinary P4 client | The historical P4-only feature excludes the historical WASM serving root, but it still compiles `fbs_snapshot` through `native_geometry.rs`. That module includes floating-point row contractions. | Limit the actual compiled module graph to what the ordinary P4 route needs. Verify the graph, the archives and the rebuilt client. Preserve the ordinary input encoder, native P4 step and release semantics. |
| GPU fit driver | The initially recovered private runner selects the older `p1-count-serving` feature and brings in the historical serving root. Its vendored CUDA wrapper tree also includes NVRTC and dense-multiply sources. | Bind the correct shared P4 source and a driver-only dependency closure to the rebuilt executable. Check its ahead-of-time CUDA objects, link dependencies and vendor sources. |
| Frozen P4 prior | The reviewed CUDA combination computes a shared prior contribution and traverses sparse follower lists for corrections. Scanning the vocabulary to elect a winning original ID does not by itself imply a learned dense matrix contraction. | Verify that the released runner actually loads the reviewed objects and shared state. |

[codex] The source review applies [Charter §3](../../../../../CHARTER.md). The separate build repair requires its own review. Neither the V4 diagnostic exception nor a previous P4 result authorizes executing the rejected stage.

## Inputs independently checked on Wick

[codex] The 3,987,940,843-byte P4 file on Wick ZFS hashed to `e0ffbba19deb34df085d002c1062dd43e88adf98a2aac6aa81d469ab98507776`. The new packet is in `/mnt/plexpool/uor-r4-corpus/runs/codex-4414-p4-ordinary.AAONqtrM/packet-v1`, with outer member manifest `929eb633929098c503c72dbc17b71754e0a2a2f7b926369c45e434392aecaf82`. It separates the literal ordinary-client messages, fit records and answer key. The fit covers 12 messages, 72 target IDs including 12 natural EOS IDs, four relevant edits and four unrelated-answer comparisons. The two articles have already been used for training. The packet cannot qualify fresh transfer or human-rated conversation quality.

[codex] The [independent review of the initial build](SECTION3-REVIEW.md) identifies the components that must be replaced or checked again. Its original Markdown is on Wick ZFS in `codex-4414-section3-review.apk4dBwq/SECTION3-REVIEW.md`, SHA-256 `ca7acc3df17a598a927aa480effbaf2d427dd05f857727446ec90cd4bdacff37`.

## How much of the panel could a shortcut solve?

[codex] In the verified ordinary text, four distinct questions each occur with three passage versions. Each of the six distinct passages occurs with two questions. Enumerating all answer assignments allowed by each input gives the following ceilings. Each column is maximized separately. An affected pair requires exact original IDs through EOS on both the original passage and the relevant edit. A preserved pair requires both the original and irrelevant edit to be correct.

| Text the answer can depend on | Exact replies / 12 | Affected pairs / 4 | Preserved pairs / 4 | Complete articles / 2 |
|---|---:|---:|---:|---:|
| None, one fixed answer | 2 | 0 | 1 | 0 |
| Question alone | 8 | 0 | 4 | 0 |
| Passage alone | 6 | 2 | 2 | 0 |
| Full prompt lookup with the answer key | 12 | 4 | 4 | 2 |

[codex] An exact score of eight replies can therefore coexist with zero sensitivity to the edited fact. Completing an article requires access to both question and passage on this panel. Memorizing the full prompts is also sufficient. Generalization requires a new panel. These are properties of the inputs and labels, not observed model behavior.

[codex] To reproduce from the verified packet directory, run `jq -n --slurpfile blind blind/blind.jsonl --slurpfile truth truth/truth.jsonl -f /path/to/input-ceilings.jq`. The [enumerator](input-ceilings.jq) reconstructs each literal message from its passage and question, checks paired edits, and scores all 8 constant, 16 question-only, 64 passage-only and 1 full-prompt reference assignments. Wick rejected a duplicate row identity and a changed relevant-edit label. The [aggregate output](input-ceilings.json) and control logs are preserved in `codex-4414-input-ceilings.A4crqp5R` on Wick ZFS.

[codex] After freezing the separate conditional capture, the [same-prefix check](conditional/RESULT.md) tested the extra information supplied by its four reference IDs. The Wick input enumeration at `codex-4414-conditional-ceiling.JfDBQUSw` is distinct from the ordinary no-prefix enumeration above.
