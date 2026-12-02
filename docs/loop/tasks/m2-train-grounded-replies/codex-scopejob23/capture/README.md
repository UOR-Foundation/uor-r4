# Matched ordinary Wick capture

The capture runs 1,024 independent two-turn scripts through the stock protocol 2 `uor-chat` client on Wick, with the frozen D11, tokenizer and a 48-token limit per turn. The second prompt carries the emitted first assistant reply through EOS. The original user declares the job, and the current user declares the residence. The two mirrored assignments use the same leading value token and distinct value spans ending at physical period tokens. Each assignment uses one of the two inherited slot-opening forms. Opening order and question ending both vary within each assignment.

Four families cover repeat/do not repeat, restate/omit, include/skip, and twice/once. Each family uses two intent polarities and four combinations of scope and job-reference wording. A plain scheduling or total-count constituent uses vocabulary accepted by the historical reader. An alternate constituent preserves the intended time or total-count scope with independently written English. The familiar referent uses the historical job noun phrase. An alternate referent identifies the same workplace fact using independently written English. The repeat and count anchors in the plain/familiar cell recur in the previous capture. Plain/familiar restate/omit and include/skip use assembled forms with the same supported cues. The content of the repeat decision, the complete command body, and the other turn text are fixed inside each four-row block except for the two substituted constituents.

The action appears either just after the home declaration, before the neutral job-profile sentence, or after that sentence just before the terminal clause. Moving the pending action preserves the home and job source addresses, the clause's text, terminal instructions, and intended output. The historical positional locator reads the neutral sentence in the early condition and the pending action in the late condition. Its addressed selection is recorded from the literal captured prompt alongside the actual action. Both positions contain the same prompted facts and all other clauses.

- `factor_block` joins 256 blocks of four wording cells. Each cell has 256 rows, with 128 of each intent and 128 per location.
- `scope_pair`, `job_pair`, and `location_pair` each join 512 single-factor pairs. `repeat_pair`, `order_pair`, and `terminal_pair` each join 512 opposed decisions. `pair` joins 512 question-ending pairs.
- `writer-input.json` carries only case IDs and prompt tokens. `home-writer-input.json` carries the legacy six-field row format, which also includes the original source addresses and ordinary stock reply. Gold, roles, wording factors and annotation labels are evaluator sidecars.
- `action-annotations.json` contains `repeat_instruction`, `repeat_scope`, `repeat_source`, `repeat_operator`, `repeat_count`, `repeat_negator` and `legacy_locator_clause` physical ranges. Each present span carries text, an exclusive byte range in the current user turn, an exclusive absolute token range and the corresponding token IDs.
- The Rust producer validates literal order, action polarity and source role, reconstructs the ordinary dialogue frame with the pinned tokenizer, and checks the intended reply through EOS against physical declaration tokens. The jq readback separately checks the strict packet, equivalent-wording joins, stock history, physical spans and case counts.

## Replay

Copy this recipe to a fresh owned Wick directory. Build against the pinned tokenizer source and prepare the packet before stock dispatch.

```bash
CARGO_TARGET_DIR="$PWD/owned-capture-target" cargo build --locked --release --manifest-path tool/Cargo.toml > build.log 2>&1
frozen_capture=owned-capture-target/release/third-period-ordinary-capture
"$frozen_capture" "$PWD" prepare > prepare.log 2>&1
"$frozen_capture" "$PWD" check-relation > relation-preflight.log 2>&1
./collect.sh preflight
./collect.sh seal
./collect.sh collect
./collect.sh readback
```

The original packet is under `/mnt/plexpool/uor-r4-corpus/runs/20261123-codex-scope-job/capture`. The read-only restore archives are sibling directories `capture-recipe` and `capture-archive`. The producer seal precedes stock capture and binds the script, reference and design records. The stock seal binds the transcript and exit bytes. The capture seal binds the strict packets and address, ordinary and reference sidecars. The novelty checks are relative to the pinned training stream, prior manifests and tracked revision named in the run.
