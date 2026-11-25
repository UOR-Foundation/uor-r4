# Joint prototype margins for whole requests

Lab codex, 25 November 2026. This [order](../../loop/tasks/m2-train-grounded-replies/codex-4272/ORDER.md) tests #2853 toward M2 #2030. The signed D11 already supports taking a job or home from the original turn, advancing to its period and emitting EOS. The question is whether native reader training can select those actions on both sides of a wording change.

## Base artifact

Use the [preceding signed artifacts and client](../../loop/tasks/m2-train-grounded-replies/codex-4269/RESTORE.md). Pin all input files. Keep the 376 source-action rows, signatures, signed parent, tokenizer, opening, copy, retry, release rules and 48-token cap fixed. Both learned arms use the same integer representation, ordered window displacement of 4 at up to 32 starts for admission and first role, and all width-three starts from one request for each physical release role. Only the two points per decision change. Round-trip every deployed reader, including eight excluded-family readers per arm. Report D11 bytes.

## Data split

Cross eight whole wording families, eight fact groups, two declaration orders, quoted/negated contrast type, before/after position of the same neutral clause, admission, first job/home and stop/continue. The target is 4,096 matched TRAIN conversations plus census sentinels. Both members of each comparison have the same other factors and token multiset. Direct or narrow census sentinels supply no search support. Exclude all examples, positions, both labels, points and pairing support of a given family from the fit used to score it. Score all folds. Also serve one preassigned fact group per family with all 64 conditions (512 ordinary conversations). The original 16 positive conversations are a separate retention gate. Fix the design for four unused wording families and two unused fact groups for a subsequent 512-conversation run. Keep those prompts unopened pending eligibility. Compare against historical literals to detect accidental overlap.

## Steps

For each fold, decision and label, collect distinct native i16 points in TRAIN row/slot order in each remaining family. Prioritize points absent from the opposing training class. Take at most 16 per class/family, evenly distributed by floor of index times population size over the selection size, filling spare slots from the shared points. Globally deduplicate, retaining earliest origin. Record per-fold sources. Apply the same support and nearest-distance table to both fits. The independent comparison selects each point by within-class distance sum minus opposite-class distance sum, then within-class sum, then earliest origin. The joint comparison enumerates the Cartesian product. For labels 0 and 1 its two signed margins are d1(x0)−d0(x0) and d0(x1)−d1(x1). Maximize the number of pairs with both margins strictly positive, then the sum over pairs of the lesser margin clamped to [−64,64], then earliest ordered origins. Each decision counts matched pairs once. The two release banks learn only from a witnessed third original-source period on both TRAIN members; label by the physical first role. Score all pairs including unreached releases and ties as failures for the end-to-end metric.

## Bar

Compare newly served signed baseline, equal-byte independent and joint fits. Replay the previous ordered reader on the 16 also. Report abstentions separately from positive defer/stop, authentic first original role and two-sided three/four choice, and for each cohort the first wrong emitted token (one-based offset, expected and actual IDs/pieces), exact through EOS, and original-source-exact through EOS. For a deferral use a separately served signed stock parent on the identical script. No truth/labels, prompt comparison, supplied cursor, or family selector enters live reading; cross-validation selects the frozen fold artifact before launching each process. Count pair-exact only when both endpoints pass. Cross-tab by neutral position and excluded family.

## Stop rule

No looking at fresh before the full joint reader keeps the literal signed reply including EOS on all 16 retained cases and excluded-family diagnostics show at least one strictly correct two-sided transfer for each of quoted admission, negated admission, first role, and ending. The original 16 use signed fallback and have a token/EOS reference. Record their routing and retries separately. Require original user address chains on grounded OOF and future fresh take cases. If retention or transfer fails, report all 16 and all independent excluded-family results, seal the fresh design unopened and keep the signed baseline. No adjustment of pools, terms, tie breaks, folds or thresholds using retention or held results. Require finite distinguishing, swap and tie controls, strict train/held exclusion, authentic trace/plain agreement and compared artifact identity. Distinguish an instrument failure from a reader result.

## Cost

Run ordinary serving, builds and preservation on Wick ZFS. Physical Wick RTX 4090 is primary, using the shared exclusive lock and yielding priority to the earlier submitted replay. Stage a supplemental short charter-managed RTX 4090 only if occupied, under $1.50/h and $0.75 estimated total, with a live watcher and verified export before release. Label each device independently. The four-pod and $8/h shared caps apply. Allow 35 GiB of Wick ZFS. Project code runs no model work on the laptop.

## Minimum test power

At both neutral positions the ordinary excluded-family panel exercises 512 conversations with 128 quoted pairs, 128 negated pairs, 128 eligible first-role pairs and 128 eligible ending pairs, subject to physical source reach for grounded decisions. Always retain the full denominator. Eight folds plus a full fit per arm; sixteen per-case retention results per artifact. These are paired descriptive measurements on the registered wordings.

TEST FITNESS: FIT under the [independent pre-run review](../../loop/tasks/m2-train-grounded-replies/codex-4272/eval/FIT.md). The [pre-run authorization](../../loop/tasks/m2-train-grounded-replies/codex-4272/PRE-RUN.md) pins the frozen panel and score gates. The fresh exposure rule is unchanged.
