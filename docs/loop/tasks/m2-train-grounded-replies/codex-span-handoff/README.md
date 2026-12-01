# [codex] Learned span copy in the ordinary P4 client

The opt-in client uses the existing P4 source reader to choose an original address. The compact interval reader scores possible word-aligned ends from that address using the original geometry-trained keys and signed weights. A unique best end must beat the learned NoRead score. The existing authenticated cursor then commits each original ID and feeds it back through the same ordinary session. Extractive mode explicitly emits EOS when the cursor reaches the predicted end. Without a unique accepted interval the ordinary writer continues. Opening text and span lengths are never supplied by a caller as labels.

## Use on Wick

Pass the full passage and question as one user message on standard input. The installed script prints the actual text through the ordinary client. For example, from the repository root:

```sh
jq -jr '.rows[] | select(.id | startswith("025d587")) | .messages[0].content' docs/loop/tasks/m2-train-grounded-replies/codex-span-handoff/replies.json |
  ssh wick 'bash /mnt/plexpool/uor-r4-corpus/runs/codex-learned-end-client.GAKeBqqx/ask-on-wick.sh'
```

To try different text, replace the first command with `cat your-message.txt`. For source addresses and termination, use the underlying `uor-chat` invocation in [the wrapper](ask-on-wick.sh) with `--p1-trace` and retain the JSON. The option applies to single-user protocol-2 messages. The interval scorer accepts up to 512 framed tokens, enumerates spans up to eight tokens, and uses the trained tokenizer's word-boundary conventions.

## Rebuild or restore

[The patch](learned-end.patch) applies at the source root printed by the [existing client restore script](../codex-4418/client/restore.sh). On Wick, apply it in an isolated writable copy of that source, then run:

```sh
cargo build --locked --offline --release -p uor-r4-integer --no-default-features \
  --features p4-source-writer-client --bin uor-chat --bin pack-p4-interval-end
target/release/pack-p4-interval-end \
  /mnt/plexpool/uor-r4-corpus/runs/20261127-codex-grounded-interval/cold-v1/geometry.actual.d11 \
  geometry.end
```

The packer takes the pinned trained artifact and creates a new file. It exports the 4,096 signed interval words and the checkpoint's 4,096 four-byte token roots. The client checks the 24,584-byte result against SHA-256 `476ce32a3d6bce7fee720402e857c179d64167949da460dc69c322cdf6d1acd7` before use. Only this small file is additional to the ordinary P4 deployment. The original 1,202,185,782-byte interval artifact is needed to regenerate it. This does not shrink P4 itself or qualify browser performance.

[codex] No training updates, paid rentals, or GPU evaluations. The initial full-artifact integration and compact implementation selected the same spans and produced identical prompt IDs, output IDs and stops on the original, edited and unsupported engineering examples. Five existing ordinary-client tests passed in the feature build on Wick. See [observed outputs](replies.json) for the captured cases.

## What changed on the eleven conversations

[codex] The incumbent reached its 32-token limit on all eleven. Four replies changed. Two answered the passage question correctly in plain language and stopped (“Genome composition” and “Jordanes”). Two stopped with incorrect answers (“hat” and “incumbents of some sees”). The second asserts the opposite of what the passage says in response to a negated question. The seven remaining replies kept the incumbent's exact token IDs and stop reason. This comparison exposed no loss of a previously correct reply. It contains no previously successful replies with which to establish retention. None of the ten cases with a canonical full-sentence target matched it through EOS. These reused examples and one engineering control are development evidence. The option remains opt-in.
