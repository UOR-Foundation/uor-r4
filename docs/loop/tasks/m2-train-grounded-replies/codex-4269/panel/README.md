# Paired ordinary instruction and ending panel

The Wick panel root is `/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-window-pair-ending/panel`. TRAIN and held use independent families, values and leading value tokens. Each prompt begins with two current declarations whose order is counterbalanced. The facts contain physically different same-ID starts followed by different tokens so that copied words and addresses can be scored separately. The role request explicitly distinguishes the mentioned role from the one asked for first. Alternating replies of length three and four have identical first three sentences. Several ending templates include neutral text after the answer-length clause. Affirmative and nonoperative variants retain the same embedded command, with identical quote punctuation or negation words and changed assignment to the operative text. The byte tokenizer must yield the same complete token multiset on both sides of every admission, role and horizon pair. This lexical control does not by itself guarantee equal window matches.

| Split | Families | Fact pairs | TAKE | DEFER and narrow tasks | Role pairs | Ending pairs | Admission pairs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| TRAIN | 8 | 8 | 512 | 512 | 256 | 256 | 256 |
| Held | 4 | 8 | 256 | 256 | 128 | 128 | 128 |

The 16 earlier successes and 16 earlier stops are copied from the preceding signed freeze. They remain separate historical controls. The exact novelty scan compares the current prompt, full diagnostic wording fragments and values with the previous panels, archived utterances, signed parent TRAIN token tape, and visible and token-ID sequences in the signed artifact. It does not test whether new instructions are semantically related to earlier ones.

## Wick preparation

Copy the previous panel builder's pinned Cargo manifest and lock file into the current `builder`, copy `targets.rs` there as `main.rs`, and compile it with `cargo build --locked --release --jobs 2`. Stage this recipe under the panel root. The builder uses the bound tokenizer and no model execution. The TRAIN preparation additionally uses the signed stock greeting to reproduce actual protocol-2 history. The fitter receives only `train/teacher.jsonl` plus its bound runtime inputs.

```bash
bash "$panel/prepare-split-wick.sh" "$panel" train "$train"
# Only after the actual ordered, permuted and ending arms and controls are sealed.
bash "$panel/prepare-split-wick.sh" "$panel" held "$held" "$models_sha256"
bash "$panel/novelty-wick.sh" "$panel" "$train" "$held" "$novelty"
bash "$panel/freeze-wick.sh" "$panel" "$train" "$held" "$novelty" "$frozen"
```

Use a fresh output directory for any retry. Split preparation copies specified input identities, verifies the signed greeting and creates literal one-conversation script files plus a separate reference. Held preparation also verifies and records the already sealed artifact manifest before the first generation. Freeze verifies enrollment, permanently binds the scripts to the references, copies the prior byte-bound raw validators and scorer, and runs their finite grading controls.

## Ordinary measurement and readback

Every arm runs the same literal scripts with the 48-token limit, its own prior-turn generation, and the frozen tokenizer. First run the archived signed parent binary with its original signed model on the same data for the neutral baseline. The preceding joint model may be run as a separate historical reference. Run prepared arms sequentially, with up to four workers per capture.

```bash
bash "$frozen/recipe/capture-wick.sh" "$frozen" "$cohort" "$binary" "$artifact" "$tokenizer" "$raw"
bash "$frozen/recipe/grade-wick.sh" "$frozen" "$cohort" "$raw" "$grade"
bash "$frozen/recipe/pair-readback-wick.sh" "$grade_a" "$grade_b" "$arm_a" "$arm_b" "$readback" "$signed_stock_grade"
```

Capture supplies an individual literal script to the ordinary client, with no labels or opposite case. It checks plain/diagnostic agreement for every conversation and traces replay on four. Grading follows actual greeting EOS before scoring a second reply. It verifies native copy origins against the original user tape, cursor transitions, output identity and EOS. Process errors and divergence are preserved as instrument failures.

Pair readback reports eligible, reversed and correct flips separately from one-sided identical choices, missing choices and unreached rows. A strict opening flip needs both original-source copy cursors. An ending flip needs an exact shared prefix and three authenticated original periods on both sides. The additional strict ending reader metric also needs trace evidence that the ending transition was dispatched, that the selected route is the required stop or continue in the actual first-source group, and that the first attempt produced the expected EOS or founded continuation on the fourth original source. Correct fallback replies count only in returned metrics. Compare each defer and every historical row separately with the signed stock payload. Report stock-identical deferral, explicit zero-token defer and zero-token abstention on no match independently. Exact reply IDs through EOS and exact replies with authenticated physical sources are separate fields. First wrong token is scored on the generated stream, and first wrong physical origin is independently recorded even when its token ID matches. Report first and returned paths separately when fallback or retry intervenes. Signed stock may reach an ending with an authenticated original period, while still having zero learned ending dispatches. Baseline and arm costs use capture wall time, cold-process resource records and byte counts in the raw seals.
