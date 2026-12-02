# [codex] NCQ-001S.22 · Switching the question still selected the same fact

**Negative on the registered development gate.** Each arm scored 0/4 strictly reciprocal articles on both schedules, including on TRAIN. All 80 development observations of an article in one order (4 articles × 2 orders × 5 arms × 2 schedules) selected the same member of the two candidate facts for both questions. Each such observation had one positive and one negative individual margin. The six prospective S22 TEST articles and the original S21 TEST received zero model forwards. [Order](S22-ORDER.md) · [Derivation](S22-MATH.md) · [Raw native rows](s22/evidence/train-dev.jsonl) · [Independent reconstruction](s22/evidence/verified.json)

## Development results

Each schedule has 16 questions, four per article across both presentation orders. Strict success requires the A question to prefer A and the B question to prefer B in both orders. “First” ranks the requested value against every visible entry of the native reader. “Mass” counts requested source occurrences with positive native sparse weight. Each pair of numbers gives schedules 41 and 73, respectively. They use the same checkpoint and articles.

| Training condition | Strict articles /4 | First /16 | Positive sparse mass /16 | Correct vs partner /16 |
|---|---:|---:|---:|---:|
| Frozen reader | 0, 0 | 0, 0 | 1, 1 | 8, 8 |
| S20 strongest passage rival | 0, 0 | 8, 8 | 16, 16 | 8, 8 |
| Paired facts, correct labels | 0, 0 | 0, 0 | 0, 0 | 8, 8 |
| Paired facts, exchanged labels | 0, 0 | 0, 0 | 0, 0 | 8, 8 |
| Zero credit, optimizer enabled | 0, 0 | 0, 0 | 1, 1 | 8, 8 |

On TRAIN, S20 produced 9/16 first-place choices at either endpoint. Each of the other four arms produced 0/16. No arm bound even one TRAIN article. Weight deltas were nonzero in the paired arms. The zero-credit arm had zero gradient at every step and tracked optimizer-only changes.

## Why the two labelings moved together

In the frozen reader every question preferred the first-listed fact, across all eight TRAIN and eight DEV article orders. Every absolute margin exceeded the hinge threshold of 1,024. On the first update of schedule 41 the frozen margins for the A and B questions were +35,304 and −31,319. With correct labels only the B question incurred a loss (32,343). With exchanged labels only the A question incurred a loss (36,328). Both updates thus favored physical source B. With schedule 73 the first margins were −4,697 and +2,360, and the corresponding losses were 5,721 and 3,384. Both updates favored A.

| Matched first-update diagnostic | Schedule 41 | Schedule 73 |
|---|---:|---:|
| Cosine of correct vs exchanged gradients | 0.9341 | 0.9349 |
| Cosine of their actual optimizer updates | 0.9122 | 0.9103 |
| Shared component as fraction of shared plus difference squared gradient norms | 96.63% | 96.73% |
| Cosine of S20 vs correct paired gradient | 0.0704 | −0.0236 |

On DEV the correct-label and exchanged-label endpoints made identical pairwise choices on all 16 questions at each schedule. Both favored the later source in 7/8 article orders in each schedule. This supports a concrete explanation for this configuration. A different question activates the loss under each labeling, yet both reward the same change in source preference. These observations leave open whether native position itself, another feature correlated with order, or both produce the preference.

For each article in one order define D = mA + mB and B = mA − mB. Answering both questions correctly requires D > |B|. For correct-label training the median D was +2,358.5 and +2,096 across the eight DEV orders, while the median |B| was 20,051 and 18,422. For exchanged labels those figures were +2,646 and +2,522 versus 16,490 and 18,165. Averages alone cannot adjudicate binding. No individual rounded margin among the 320 graded TRAIN/DEV prompts changed sign relative to the unrounded projected dot contrast. The closest DEV margin to zero was 1,983 native units. Quantization at the last score did not explain these decisions.

## Implementation, execution and audit

The research runner replays the native recurrent V4 forward with ordinary token IDs. Its training-only hinge directs the integer WQ/WK adjoints to the requested and rival key occurrences at their actual causal steps. Each step sums both questions' adjoints before applying the existing optimizer. A finite regression witness covers opposite-signed margins with a positive sum. The runner uses the existing sparse reader, serialization and optimizer. The shipped serving path is unchanged. [Training code](s22/src/train.rs) · [Grading code](s22/src/grade.rs)

The experiment ran on the owner's Apple M1 under D84 from 06:01:26 to 06:01:46 UTC on 2026-12-02. Eight steps × four optimizer arms × two schedules produced 64 updates, 128 training forwards, and 320 endpoint forwards. Wall time was 19.84 s, user CPU 18.87 s, system 0.39 s. Endpoint evaluation consumed 7.13 s, inter-step replay 2.81 s, post-update hash and serialization checks within steps 6.54 s, endpoint serialization 1.23 s, backward calls 1.11 s and optimizer application 0.021 s. Some administrative work falls outside the measured sections. Profiled cost is specific to this small geometry and sequence length.

The protocol commit is `eff49a2673fac1ff76606d58278820f801790b91`. Non-author pre-run FIT approved the frozen code and roster commit `1e9e1503a119746708667c462ccb665b11a4f3cc` before fitting. The original files were hashed again after execution. [Input and implementation hashes](s22/evidence/preflight.json) · [All model endpoint hashes and DEV gate](s22/evidence/TRAIN-DEV-LOCK.json)

| Receipt | SHA-256 |
|---|---|
| Original checkpoint | `672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e` |
| Original tokenizer | `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377` |
| Public S22 roster | `b3c1b2b29c6cfd89d9dafd7552370389811d1ca6b9b7113eea83db25934e493c` |
| 597 raw TRAIN/DEV records | `748b2a175bc201a537e354e8106f62961101912865491729716b25e4e929c324` |
| Sealed DEV decision | `a88881a9264767a805dd37daf6d94322835c5fbc4f9346999e1939aee3116437` |

**Validator correction.** The pinned jq verifier expected a stored cosine. The runner had deliberately recorded the five integer operands from which it is derived. After the run we corrected the verifier to compute that cosine directly, retain the squared-norm identities and check the Cauchy bound. Independent arbitrary-precision arithmetic checked all 24 gradient/update comparisons. A deliberately inconsistent dot product failed validation. No model run was repeated and the scoring rule, gate, labels, raw data and original verifier revision were preserved. Initial verifier SHA-256 `8ec162ac790e05e5c35150d6eb6408d127a795f1e8ab6e32353bf5b33a3f1c3f`. Corrected verifier `fc7d4427378729efe6324201751a67885526d94ba4a64c87b33dbcb414449136`.

To reproduce the evidence summary from a checkout, run the following at repository root. The last command compares the reconstructed report with the committed copy.

```sh
set -e
study=docs/loop/tasks/end-to-end-integration/ncq-001s/s22
data="$study/evidence"
digest() { shasum -a 256 "$1" | cut -d' ' -f1; }
jq -es --slurpfile lock "$data/TRAIN-DEV-LOCK.json" \
  --arg evidence_sha "$(digest "$data/train-dev.jsonl")" \
  --arg roster_sha "$(digest "$study/src/roster.rs")" \
  --arg dev_lock_sha "$(digest "$data/TRAIN-DEV-LOCK.json")" \
  --arg opened_sha "" -f "$study/verify.jq" "$data/train-dev.jsonl" > /tmp/ncq-s22-verified.json
diff "$data/verified.json" /tmp/ncq-s22-verified.json
```

The original native command was `ncq001s22 fit TOKENIZER CHECKPOINT OUTPUT_DIR` using the release binary built with `cargo build --offline --locked --release --manifest-path "$study/Cargo.toml"`. For a TRAIN/DEV replication use the pinned runner at `1e9e1503a119746708667c462ccb665b11a4f3cc`, matching inputs, and a fresh private output directory. The subsequent S21b delivery adds error handling to the native optimizer. The integrated runner propagates the new error and therefore has a different source identity. The recorded measurements retain their original pinned implementation. Both test-opening markers and the test evidence file were absent in the registered original directory after the negative gate. Raw observations contain hashes and measurements. The checkpoints remain on the workstation.

A later [cross-project diagnosis](S22-DIAGNOSIS.md) applies two post-hoc bounds to these same sealed rows and compares the result with the Wick and auxiliary reader studies.

## Scope and ranked next research

We chose four synthetic training articles, four development articles, two schedules from one checkpoint, eight paired-question updates, and a matched zero-credit optimizer control. This design tests the direction of the local hinge signal. It has one question template and one exposure to each training article/order per schedule. The reverse path supplies a local source-credit surrogate with a frozen trunk. The stored norms/dots support direction and consistency checks, while per-coordinate gradient vectors were not archived. The same data in the two schedules limit independent replication. The architecture's absolute capacity, GPU behavior and transfer to prose remain open. No self-fed generation, EOS, permission behavior, retention, or conversational milestone was scored.

1. **Isolate the update that reverses with the labels.** Compute the correct and exchanged adjoints at the same native state. Pre-register an integer update proportional to their difference, a common-component control and exchange symmetry tests. Test whether the questions can choose different facts on TRAIN before spending another blind panel.
2. **Trace where the two questions lose influence.** Measure the difference between the two query states at successive native recurrent steps and WQ projections. Hold source keys fixed for an offline intervention. Locate whether the loss of discrimination precedes the read.
3. **Separate source identity from order.** Cross identity and location independently using fresh positions and neutral intervening text. Track the same factual relationship under relocation and determine which geometric variations predict the change in preference.
4. **Test the omitted recurrent training path.** Compare the local surrogate against native credit reaching the recurrent trunk on a matched budget, with finite perturbation and ablation controls. Claude's earlier [controlled trunk-credit result](../claude-467/REPORT.md) gives an independent reason to test it here.
5. **Bridge a successful reader to an actual answer.** Once reciprocal source choice transfers on an independently drawn panel, test an ordinary self-fed native artifact on fresh short prose, opposite questions, value swaps, memory ablation and EOS. Score the complete answer as well as the source.
