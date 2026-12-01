# [codex] Released QuAC TRAIN roster for full replies

The Rust instrument checks all 178 released rows against the SHA-256-pinned
4390 tape, role records, candidate digest ledger and tokenizer. It independently
encodes each prompt using the ordinary client's literal-role v2 assistant prefix.
It then appends the original human answer as an assistant turn and requires that
the document encoding reproduce the exact prefix followed by the complete
answer and EOS. The fit masks start at the first future token, including for
histories that already contain assistant turns.

Both references must fit 2–32 IDs including EOS. The first token whose decoded
bytes contain a non-ASCII-whitespace byte must differ between the references.
A pair is excluded if either earlier assistant history contains its own answer
as an exact source string or as one contiguous content-token sequence in one
turn, without the trailing EOS. The selection takes the first eight eligible
pairs in ascending original numeric pair-ID order. It reads no checkpoints,
generation captures or model scores.

Replay on Wick from the repository root. Keep `roster.json` and `masks.json`
in private custody. The old 4390 projection and numeric IDs identify the
label-free prompts for ordinary replay. The separate mask file carries one
original and one exchanged token-position mask for each prompt. A mask entry
scores the token at that position from its preceding causal state. Neither
the masks nor the answer arrays are part of the ordinary replay prompt.

```sh
set -eu
umask 077
panel=docs/loop/tasks/end-to-end-integration/codex-4395/panel
source=/mnt/plexpool/uor-r4-corpus/runs/codex-4390-paired-rank.a00BWXhJ
scratch=$(mktemp -d /mnt/plexpool/uor-r4-corpus/runs/4395-panel-replay.XXXXXXXX)
CARGO_TARGET_DIR="$scratch/target" cargo build --locked --offline --release \
  --manifest-path "$panel/Cargo.toml"
"$scratch/target/release/v4-full-reply-panel" "$source/inputs" "$scratch/one"
"$scratch/target/release/v4-full-reply-panel" "$source/inputs" "$scratch/two"
diff -r "$scratch/one" "$scratch/two"
cmp "$scratch/one/receipt.json" "$panel/receipt.json"
```

The public receipt records pair identities, sequence lengths and digests,
common prompt-prefix and prompt-suffix lengths, and per-row exact token
occurrences by role. Across the 16 selected rows, 15 own answers occur as
complete contiguous content tokens in a user message. Zero partner answers
occur there. Neither side's first content ID occurs in the shared final question
in any selected row. Two own opening IDs and zero partner opening IDs occur
in earlier assistant content. The filter excludes answer repetition from prior
assistant turns while retaining authentic evidence in user messages. These
occurrences are input properties and do not determine what the model uses.
