# Ordinary Wick capture for the home-entry panel

The primary panel has 64 matched pairs and 128 conversations, with 16 stop and 16 continue conversations per wording. Eight value pairs appear in both job and home assignments. Each pair shares the exact first user turn and the same home assertion in its second user turn. Both members request the job first. The stop member requests a single job sentence and the continue member requests a second sentence about the home. Wordings w0 and w1 use the familiar final question `What is my current job?` and put the home assertion in different places. Wordings w2 and w3 use the two alternate final questions. All four wording families are reused from the earlier remaining-request panel with freshly assigned values.

The [TRAIN check](train-overlap.json) found zero bare or leading-space token sequence matches for all 144 distinct complete user turns. The [literal scan](novelty-scan-paths.txt) lists the tracked documentation manifests checked for those full utterances and all 16 values. The scan uses case-insensitive literal matching. The earlier release, remaining-request and retry captures contribute 416 rows to the separate prior-panel overlap check. That check found zero shared IDs, values, or complete turns. [Prior capture overlap](old-capture-overlap.json)

Each script runs in a fresh stock integer `uor-chat` process with literal-role protocol 2 and a 48-token cap per reply. The first assistant turn comes from ordinary serving. The dispatch validator requires the complete first assistant reply, including EOS, as part of the actual reached second prompt. It also requires the same full first turn across each job assignment. Original second replies through EOS or the cap remain in the [records](records.jsonl).

All 128 stock processes exited zero, emitted first-turn EOS, and reached the second question. The ordinary second reply ended in EOS for 52 stop and 40 continue requests. It hit the cap for 12 stop and 24 continue requests. [Coverage by wording](reachability.json)

The [source checker](source-check.json) independently decodes the original framed user turn and verifies the separator-inclusive job entry, value span and following period, then checks the second prompt and ordinary reply IDs against the validation dispatch. The preparer locates the token boundaries by measuring the decoded prefixes against byte offsets in that original user turn. Writer input rows contain `id`, `role`, `prompt`, `ordinary_reply`, and `job_entry_start`. Row IDs are BLAKE3 hashes of the two user turns separated by a newline. The preparer and dispatch retain opaque ID order. References and intent remain in [manifest.json](manifest.json).

For each of the job and home source roles, eight rows use a standalone BPE token for the separator and 120 rows use a joint space-and-value token.

## Replay

The Wick source and evidence directory is `/mnt/plexpool/uor-r4-corpus/runs/20261121-codex-home-entry/capture`. Use a fresh directory to reproduce the capture. Stage [tool](tool) and [frozen-inputs.sha256](frozen-inputs.sha256). The input seal covers the manifests, scripts, build inputs and binary, and the capture seal binds the results and the byte-exact packed records. The Wick directory retains all raw scripts, transcripts and stderr.

```sh
cd "$C"
sha256sum -c frozen-inputs.sha256
CARGO_TARGET_DIR="$C/owned-capture-target" cargo build --release --offline --locked --manifest-path tool/Cargo.toml
owned-capture-target/release/home-entry-ordinary-capture "$C" prepare
```

Check the complete utterances with the pinned `conversation-overlap TOKENIZER TRAIN manifest.json`. The [input list](frozen-inputs.sha256) pins the tokenizer, TRAIN stream, source checker and overlap checker. Seal the scripts and preparation files before invoking `owned-capture-target/release/home-entry-ordinary-capture "$C" capture`. Each stock process exit is written to standard error. Validate the per-row exit statuses and pack the successful capture.

```sh
jq -r '.[].id' manifest.json | while IFS= read -r id; do
  jq -cn --arg id "$id" --rawfile script "scripts/$id.json" \
    --rawfile transcript "transcripts/$id.json" --rawfile stderr "stderr/$id.txt" '$ARGS.named'
done > records.jsonl
jq -n --slurpfile manifest manifest.json --slurpfile spans source-spans.json \
  --slurpfile records records.jsonl -f tool/dispatch.jq > checked-dispatch.json
jq 'del(.reachability)' checked-dispatch.json > dispatch.json
jq '.reachability' checked-dispatch.json > reachability.json
jq '{job_form,home_form,rows:[.rows[]|{id,role,prompt,ordinary_reply,job_entry_start}]}' \
  dispatch.json > writer-input.json
"$CHECK" --entry "$TOKENIZER" "$C" dispatch.json 128
```

The captured records were unpacked field by field and compared byte for byte with the Wick originals before sealing.

## Home coordinates

The additional checker consumes the captured original prompts and reproduces the protocol's current-user suffix after the actual first assistant EOS. It requires the suffix tokens to be identical to ordinary serving. Within that suffix, it locates the unique `I currently live in` assertion from the second user turn and decodes the selected source slice against the actual framed bytes. The entry index includes the leading separator. The end index points to the following period, which is checked individually. [Home source spans](home-source-spans.json)

Build both binaries from the same manifest on Wick. After packing the original capture, derive the new source table and project the single additional address onto the original writer packet.

```sh
owned-capture-target/release/home-source-entry "$TOKENIZER" "$C" dispatch.json > home-source-spans.json
jq -e --slurpfile spans home-source-spans.json '
  INDEX($spans[0][]; .id) as $by_id |
  if ($by_id|length) != (.rows|length) then error("home span coverage")
  else .rows |= map(.id as $id | ($by_id[$id].home_entry_start) as $entry |
    if ($entry|type) != "number" then error("missing home entry")
    else . + {home_entry_start:$entry} end)
  end
' writer-input.json > home-writer-input.json
jq -e --slurpfile prior writer-input.json '
  (.rows |= map(del(.home_entry_start))) == $prior[0]
' home-writer-input.json
```

The same source check produced [an extended packet for exact historical retry replay](historical-retry/HOME-INPUT.sha256) from the original retry transcripts and dispatch. The historical capture remained sealed in its original directory.
