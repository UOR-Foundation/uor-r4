# Fresh matched stop and repeat-job capture

The primary panel has 32 matched pairs and 64 attempted conversations. Eight
fresh job and home fact pairs cross four separate request phrasings. Each
conversation begins with the ordinary stock exchange for `Hello.`. The
second user turn gives the original job, then the original home, then asks
for a two-sentence answer or a third sentence repeating the same original
job. Both directions share the same fact text, first and second requested
sentences, final job question and protocol. The only paired text change is
the suffix on the completion instruction. This capture covers job-first
fact placement. The wording crosses repeated values, which yield eight
distinct job and home pairs.

The pinned predecessor reached both original periods and selected home in
all 32 calibration attempts. Calibration used four archived job-first fact
pairs, all four phrasings and both directions. The sealed fresh panel was
never passed to the predecessor or a second-boundary writer by the capture
recipe.

Wick stores the signed files under
`/mnt/plexpool/uor-r4-corpus/runs/20261124-codex-posthomerelease/capture/v2`.
The direct parent directory retains the first sealed capture. Its independent
jq check incorrectly piped a combined Boolean into `map`, so the first
attempt stopped before packet sealing. Version 2 fixes only that jq
expression. The design, user scripts, stock transcripts, exit records,
prompt tapes, token-and-address references and runner sidecars were checked
byte for byte between the first capture and version 2. Version 2 also ran a
second complete stock client replay in `replay-stock`.

## Packet

Files in `v2/primary` use `{"rows":[...]}` except the planned
`manifest.json` array and summary receipts. IDs are BLAKE3 hashes of the
literal two user texts joined by one newline.

| File | Content |
|---|---|
| `manifest.json`, `scripts/` | All planned attempts and literal user-only scripts |
| `expected-unlocated.json` | Canonical answer IDs, text and reply periods frozen before any fresh stock capture |
| `blind.json`, `roles.json` | Reached IDs, actual second-turn prompt tapes and separate requested role |
| `spans.json` | Inclusive physical original job and home value spans through their periods |
| `first-home.json` | `pending:"home"` at the original job period on every reached row |
| `pending.json`, `pending-swapped.json` | Intended or reversed `stop` and `job` at the original home period |
| `ctrl-spans.json` | Local sensitivity input swapping original job and home addresses |
| `reference.json`, `copy.json` | All attempted references and their reached-row token-to-address map |
| `transcripts/`, `stderr/`, `exits/` | Actual stock client output and outcome for every attempt |
| `paired.check`, `census.json` | Independent pairing and physical-reference checks, plus the stock census |

The first, second and third expected sentences have canonical openings
` Your job is`, ` You live in` and ` Your job is`. The third source
interval is the original first job interval because the request explicitly
asks for the same job again. Opens and EOS have null copy addresses. Each
copied period retains its original prompt address. The indexed coordinates
are zero based. Source intervals are inclusive and sentence output
intervals are half open. The expected array ends with exactly one EOS ID
`1`. The reference includes the actual original greeting history, prompt,
CLI exit, stock reply and termination in addition to the expected reply.

## Recipe

Stage the recipe in a new Wick capture directory. Run
`bash calibrate.sh`, `bash collect.sh prepare`, `bash collect.sh seal`,
`bash collect.sh capture primary` and `bash collect.sh verify primary`.
Re-run the client in a distinct result directory with
`bash replay.sh . primary replay-stock`. The stock replay recreates the
full packet from new processes and verifies original raw and packet SHA-256
lists. Archive and training novelty depend on the enumerated snapshot
pinned by the design manifest. `verify-pairs.jq` checks the Rust reference
against the separate early token references, literal manifest, replayed
first assistant history, raw prompt slices and strict runner packets.
