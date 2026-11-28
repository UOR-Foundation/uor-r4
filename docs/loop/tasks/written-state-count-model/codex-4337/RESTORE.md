# Restore the original-interval fit and ordinary-client evidence

The 6,372,936-byte private packet retains the sealed gate, full fit and held tapes, original
source annotations and author inputs, finite integer certificates, label-blind
feature captures, device tapes and returned scores, repeated training words,
device image audit, cold parity and selection reports, and ordinary client and
causal-control records. It contains the source and lockfiles for the exact
integer client and the analysis tool, alongside the collection client and
packer executables. The packet retains the earlier failed coverage and GPU
preflight evidence. The balanced parent and six full fitted artifacts remain
external. The 8,192-byte word tables and pack receipts reconstruct each fitted
artifact from the same parent. [Revision-pinned private packet](https://huggingface.co/datasets/caseyallard/uor-r4-store/resolve/32ed13a7da5e69f076f06d6f1d7b47ea71ead438/results/codex/grounded-interval-fit-20261127/interval.tar.zst) · [Packet receipt](evidence/archive.json)

Use Wick with the pinned system Rust 1.93.1 for the collection runtime and
Rust 1.97.1 for the fit analysis tool. Both builds use the populated offline
Cargo cache. The restore also needs GNU core utilities, Git, `jq`, `tar`,
`zstd` and the authenticated `hf` client. Use fresh absolute paths for
`DOWNLOAD`, `RESTORE` and `REPLAY`. The balanced artifact and tokenizer follow
their existing revision-pinned restore instructions. [Balanced artifact](../codex-4322/RESTORE.md) · [Tokenizer](../codex-4330/RESTORE.md)

```sh
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH"
RUNS=/mnt/plexpool/uor-r4-corpus/runs
BALANCED="$RUNS/20261127-codex-period-margin/cold-v1/balanced/artifact.d11"
TOKENIZER="$RUNS/20261127-codex-whole-turn-fit/archive-readback-v1/tools/tokenizer.json"
receipt="$UNIT/evidence/archive.json"
repository=$(jq -er .repository "$receipt")
revision=$(jq -er .revision "$receipt")
packet=$(jq -er .path "$receipt")
hf datasets info "$repository" --revision "$revision" --expand private,sha --json |
    jq -e --arg revision "$revision" '.private == true and .sha == $revision'
hf download "$repository" "$packet" --repo-type dataset --revision "$revision" \
    --force-download --local-dir "$DOWNLOAD"
bash "$UNIT/archive/restore.sh" "$DOWNLOAD/$packet" "$receipt" "$RESTORE"
bash "$UNIT/archive/replay.sh" "$RESTORE" "$BALANCED" "$TOKENIZER" "$REPLAY"
```

The restore authenticates the compressed packet before extraction and checks
every member. The replay authenticates the external parent and tokenizer,
checks the retained Git base tree and source patch, and builds the client and
analysis tool afresh. The collection runtime embeds its absolute build-source
path. The relocated build therefore has a different executable hash. The
replay checks the retained collection binaries against their original digests,
then runs both the retained and rebuilt clients. Each must produce the same
artifact receipt, all held geometry-actual candidate and device-score results,
and the same raw ordinary record for the changed member of a reciprocal
question pair.

The revision-pinned forced download matched the upload, and all 587 members
passed strict digest verification on a fresh restore. The captured and rebuilt
clients both reproduced the artifact identity, held geometry-actual features,
all 3,240 recorded scores across 30 prompts, and one changed-question ordinary
record. A same-length packet with one altered byte was refused before extraction.
The archive retains 272 fitted records, 86 causal records, 30 balanced reference
records, and the review of 42 visible unsupported outputs. [Verification receipt](evidence/archive.json)

The cold receipt retains compact parity and selection reports for all measured
arm and split combinations and the raw held geometry-actual capture used in
this replay. Regenerate the other cold capture streams from the label-blind
inputs, frozen word tables and the documented [cold parity command](fit/README.md).
`fit-device-v1` contains the complete prepared binary device inputs. Recreate
the full TRAIN feature streams using the frozen input and the pinned client
with `--interval-features`, and compare against their original manifests.
The raw ordinary client and causal records preserve original addresses and
actual committed IDs. Supplied-source, supplied-stop and peer-swap controls
retain their individual action tapes, captures and grades. The visible-output
review retains its blind prompts and replies, verdicts, and arm mapping.
The same fresh prompts also have a reference capture from the verified
#4336 balanced client. [Earlier runtime packet](../codex-4336/RESTORE.md)

The next-supply census retains the pair index, summary and manifests. Rebuild
the full natural candidate pool with [the held tape preparation](data/README.md)
using the `held` command without an author file or an adjudication selection.
The retained supply scripts match source commit
`55b3ab6fe77618501d7bec0158656614bdea9979`. They exclude all ten held human
articles before counting pairs. This inventory supports a later split.

```sh
mkdir -p "$REGENERATED/data"
cp -a "$RESTORE/data/held-v1" "$REGENERATED/data/held-v1"
"$prep/target/release/whole-turn-supervision" held "$RUNS" \
    "$REGENERATED/data/held-candidates-v2"
bash "$RESTORE/supply-tools/count.sh" "$REGENERATED" \
    "$REPLAY/collection-bin/uor-chat" "$BALANCED" "$TOKENIZER" "$REGENERATED/supply"
(cd "$REGENERATED/supply" && sha256sum --strict -c "$RESTORE/next-supply-v1/OUTPUTS.sha256")
```
