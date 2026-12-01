# [codex] What can any 64-token suffix policy represent on these articles?

[codex] On 19 of the 24 TRAIN articles, editing the year leaves the complete final 64 prompt IDs identical for the affected question. A deterministic reader restricted to those IDs elects the same next token on both versions. Appending the same token preserves equality of the last 64, so self-feeding cannot make the replies diverge later. All 19 remain indistinguishable at the offset where the reference year must switch. A complete fact pair on any of these 19 would demonstrate sensitivity to context outside that suffix, provided the two ordinary inputs, stock outputs and fresh state are authenticated. This diagnostic uses released TRAIN identities and establishes no transfer result. [Full counts](../evidence/train-suffix-capacity.json)

[codex] The bound below grants unlimited storage and lets an oracle choose any next ID for each suffix of the indicated depth. Every supervised original ID, including EOS, contributes one constraint. A key asking for two distinct next IDs cannot satisfy both. For a whole article, all four replies must be consistent on every gold prefix. For a collection of articles, all of their constraints must also be mutually consistent. The verifier finds an exact maximum collection and checks the consistency of its witness. Assigning its required IDs to the distinct keys would reproduce those references by induction from the ordinary prompts. This is a consistency calculation on labels. No fitted model or count table is opened or scored.

| Maximum suffix depth | Maximum teacher-forced IDs | Maximum complete four-reply articles |
|---:|---:|---:|
| 16 | 630/654 | 0/24 |
| 32 | 630/654 | 0/24 |
| **64 (deployed count limit)** | **635/654** | **5/24** |
| 128 | 641/654 | 11/24 |
| 256 | 648/654 | 18/24 |

[codex] The minimum depth that makes all 654 labels simultaneously consistent is 353. Increasing the actual model's depth to that value would still have to meet the deployed byte budget, learn the right successors and generalize. None of these figures supplies a measured score for the released count deployment. In particular, 635/654 is an upper bound on next-ID accuracy with gold prefix feedback. The complete-reply bound is much lower.

[codex] The Rust checks reject unregistered TRAIN input hashes. The fixtures exercise an impossible within-article switch, incompatible but individually feasible articles, and a choice where retaining the first article loses two compatible articles. A separate Wick calculation compared every pair of target events via the length of its longest common suffix and enumerated all feasible group subsets at depth 64. It reproduced the same five zero-based article ordinals (1, 5, 8, 9, 18) and the 353-ID threshold. The locked package passed its tests and Clippy with warnings denied. Run `cargo run --bin suffix_capacity --locked --offline --manifest-path count-comparison/Cargo.toml -- SEALED_4411_TRAIN_DIR`. The build and independent readback are sealed under `suffix-capacity.g88hOJWq` in the Wick 4411 stage.
