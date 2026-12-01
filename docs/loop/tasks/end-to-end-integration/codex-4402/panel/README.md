# [codex] SQuAD TRAIN passage pairs

The host-only panel reads four SHA-pinned members of the released 4383 packet.
The source is SQuAD 2.0 TRAIN. It joins each of the 371 published-positive
fixed-passage pairs to the 287 released ordinary records, checks the article,
component, paragraph, question and both annotated byte ranges, and independently
encodes every ordinary prefix and full answer with the deployed literal-role
tokenizer. Each ordinary record uses the original passage and human question as
one user turn. Each reference is the exact human-annotated answer span followed
by EOS. Both references are visible in both records of each pair.

Eligibility requires different normalized question and answer texts, different
opening IDs, different annotated starts, at least two lexical IDs and at most
32 IDs including EOS, and at most 1,078 prompt IDs. The deterministic selection
orders eligible rows by released component then pair ID and admits the first
16 with unique passages, normalized questions and normalized answers. It then
takes the first 16 under the same restrictions from components and articles
absent from the fit. This preserves sixteen distinct same-passage contrasts in
each cohort. The historical internal reserve is outside the input.

Wick replay from a checkout holding this source:

```sh
set -eu
umask 077
base=/mnt/plexpool/uor-r4-corpus/runs
unit="$base/codex-4402-natural-weight.mKabBrQd"
packet="$base/20261128-codex-4383-run.kjLsaBXd/custody-final/packet"
tokenizer="$base/codex-4390-paired-rank.a00BWXhJ/inputs/tokenizer.json"
panel=docs/loop/tasks/end-to-end-integration/codex-4402/panel
CARGO_TARGET_DIR="$unit/panel-target" cargo build --locked --offline --release \
  --manifest-path "$panel/Cargo.toml"
"$unit/panel-target/release/v4-natural-reply-panel" "$packet" "$tokenizer" "$unit/NEW-SQUAD-PANEL"
diff -r "$unit/squad-panel-v1" "$unit/NEW-SQUAD-PANEL"
```

The private fit roster binds answer IDs to fit prompts. The ordinary projection
contains only original messages and their prefixes. The separate truth holds
the two assignments, answer source details, and recorded historical exposure.
Run the terminal weighting comparison on development records held out only
from this fit. An earlier experiment already studied every selected question,
and its separate trained reader saw 32 of 32 fit and 31 of 32 held questions.
The prior 4330 fit saw 10 fit and 8 held questions, and 28 passages per cohort.
Generalization to unseen sources outside these historical studies remains open.
