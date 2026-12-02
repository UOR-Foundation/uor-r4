# Wick stock capture and address witnesses

The 720 ordinary two-turn conversations contain 576 fresh instances of the #4205 layout and 144 matched relocations of the original `I currently live in ….` sentence. The relocation pairs have identical first user tokens, actual first assistant tokens, first-turn EOS, reply order, declaration values and expected reply. Removing the declaration from each current-user tape leaves identical token IDs in both members. The moved declaration retains its original marker and value tokens. [Design census](design.json) · [Historical layout comparison](historical-layout-census.json)

| Declaration placement | Moved rows | Original home value starts |
| --- | ---: | --- |
| Standard, after the opener | 0 | 69, 72, 78, 80 |
| Before the opener | 48 | 47, 49, 50 |
| Between qualifier clauses | 48 | 93–112, 14 distinct |
| After both qualifier clauses | 48 | 120–143, 15 distinct |

Each relocation placement contains six rows per combination of opening order, terminal instruction and qualifier order. The packet includes 360 matched stop/home pairs, 288 standard opening-order pairs, and 144 matched home-location pairs. The terminal sentences include a non-declaration `live` token in every row. The first opener family also mentions `home fact`. All source values come from separate user turns. The original job value always begins at address 11. [Relocation census](matched-relocations.json) · [Pair verification](pairs.check)

| Original job value | Original home value | Shared initial token |
| --- | --- | ---: |
| brown clock foundry | brown fern alcove | 1730 |
| red gauge workshop | red birch terrace | 677 |
| white spool factory | white meadow bungalow | 1605 |
| dark lens studio | dark willow cabin | 1269 |

Each pair of source values diverges at the second value token, before the period. The reference is tokenized from the declared facts and reply instructions before stock dispatch. The readback reconstructs each original declaration from its literal text and the stock tape in its own authenticated user turn. This checks both source values against the independently constructed reply and detects a substituted declaration address or value token. The separate grader can derive its own offsets from the framed prompt. [Value witness census](witness-census.json) · [Witness mutations](witness-negative.check)

All 720 first assistant replies reached EOS and the stock client replayed them verbatim in their second prompts. These first replies used one distinct token sequence. Second replies reached EOS on 437 rows and hit the 48-token cap on 283. The longest prompt had 186 tokens. The stock client completed 0 of 720 exact references through EOS. All four complete fact pairs, every full user turn and each case ID were fresh against 69,440 prior Codex rows from the scanned 21–23 November Wick captures. The pinned training-stream scan found zero occurrences of complete values, full turns and the held qualifier strings. [Stock recount](stock-recount.json) · [Readback](readback.json) · [Prior overlap](prior-overlap.json) · [Training checks](training-novelty.check)

## Transport and reproduction

- The Wick capture is `/mnt/plexpool/uor-r4-corpus/runs/20261123-codex-homelocate/capture`. Pass `blind-writer-input.json` alone to the discovery arm. Its top-level fields are `home_form`, `job_form` and `rows`. Each row contains exactly `id`, `job_entry_start`, `ordinary_reply`, `prompt` and `role`. `home-writer-input.json` carries the additional `home_entry_start` for the supplied-coordinate controls. `reference-with-history.json`, `source-spans.json`, `conditions.json`, `value-addresses.jsonl` and `matched-pairs.jsonl` are verification artifacts. [Input seal](INPUT.sha256) · [Reference seal](REFERENCES.sha256) · [Witness seal](WITNESSES.sha256)
- Stage `collect.sh`, `panel.rs`, `stock-tool.patch` and the five `.jq` recipes from this directory in a new capture subdirectory on Wick. In that directory, run `bash collect.sh prepare`, `bash collect.sh seal`, `bash collect.sh collect`, then `bash collect.sh readback`. The script verifies the #4205 toolkit and the pinned stock client, tokenizer, D11 and training-stream scanner. [Capture recipe](collect.sh) · [Capture seal](SEAL-ROOTS.sha256)
- The first stock readback stopped at a witness that treated the declaration marker as three tokens. The actual eight-token marker was verified from the captured tape. The preserved attempt is `/mnt/plexpool/uor-r4-corpus/runs/20261123-codex-homelocate/capture-first-readback`. The corrected recipe issued a fresh blind seal before its second stock capture. The archive audit compares the two attempts case by case and checks the standard layouts against #4205. [Audit recipe](audit-wick.sh) · [Audit seal](AUDIT.sha256)
