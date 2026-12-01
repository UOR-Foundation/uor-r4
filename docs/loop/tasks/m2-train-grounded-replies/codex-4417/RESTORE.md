# [codex] Restore the 4417 writer data on Wick

[codex] All following directories are under `/mnt/plexpool/uor-r4-corpus/runs`. Verify the named SHA-256 and all manifest members before using any stage. The literal material is private and comes from the previously opened TRAIN universe.

| Stage | Contents | SHA-256 |
|---|---|---|
| `codex-4417-natural-qualified.sM1iN3Ie` | Original selection, literal references, edit definitions, detached initial packets and intermediate stages; `members.sha256` | `80baf9b592fe82eb6ba15c8668c06b7eaaac8dea56963a20bca6e4a8fbe3a567` |
| `codex-4417-independent-replies.YDtcOOAQ` | First independent ballot, `independent-ballot.jsonl` | `c4360aadaf3d2ad55edca63fa66fec6d67a36e2078d5b0321f709ae8637f4db1` |
| `codex-4417-mixed-ballot.vrBForGv` | Mixed-ticket independent ballot, `ballot.jsonl` | `6c0d09321475e6a547e6ab3ff94c57ef9aa9ebb13b3076cbb74a1b02a6f5e045` |
| `codex-4417-edit-annotation.RZdO0zkK` | Edited-passage independent ballot, `edit-answers.jsonl` | `d300b3033581f931ee5ef37e416ebffd990b4b0789ddc929381441b5320a99c1` |
| `codex-4417-invariant-adjudication.UGCRkQdx` | Initial 9/11 invariant adjudication, `adjudication.jsonl` | `60adf52ba046577d95c4cc29a6fa9bdf3a32327dd8c14652f063d08abd63e7d7` |
| `codex-4417-invariant-final.zFTFSoGO` | Corrected full text, 36 fit and eight internally reserved turns, `members.sha256` | `e7dc14792aa4e3c1ddcc899aba22404d624b6e896dda522391b4580d791bc565` |
| `codex-4417-invariant-final-adjudication.TW2iWt80` | Final 11/11 invariant adjudication, `adjudication.jsonl` | `76acd11742f9cd087fed40814fbe07d1029835cdf95dcf75024f5c6b9e9694c2` |

[codex] Run [the source replay](references/replay.sh) on Wick. It reconstructs the first selection, article and family split, answers, and edits into a unique directory and compares the outputs byte for byte. The final common targets are a separate stage. Running `jq -en --slurpfile rows ../codex-4417-natural-qualified.sM1iN3Ie/admitted.json --rawfile terms common-qualified.tsv -f common.jq` inside the final stage reproduces its `writer.json`. Final fit and internal diagnostic material must use this stage and the matching typed ID derivatives. The first draft has different targets. [Tokenizer and original ID receipts](targets/README.md)

[codex] The training-ready original IDs are in `codex-4417-writer-target-admission.Cznrkyir/packet`. Its parent member manifest SHA-256 is `741cd931bfa95dc8e618dcfe6ba8b4b252a5f2422ea1fd2b7cc926c63b80c7a4`. The `fit.input.jsonl`/`fit.truth.jsonl` pair has 36 rows each and the `internal.input.jsonl`/`internal.truth.jsonl` pair has eight each. The aggregate SHA-256 is `c620560477bab9eb686e2d226d118b5c1da941fc7ccaa68275441e7f4ab75a6c`. The future ordinary dispatcher passes only the messages to the client and joins the authenticated input and saved reference afterwards. See [the typed packet replay](targets/recount-writer.sh).

[codex] The final full-roster family checker is in `private-4417-joint-split-strict.G8r1nFBI`, member manifest `b295075457b6f8f86e30dc148db4f58eabcefaeb55c566713cebd647370d112c`. Its `result/report.json` matches [the aggregate](split/aggregate.json). Two earlier stages remain at `private-4417-joint-split.iQCsEZAG` and `private-4417-joint-split-revised.2Ct8NgJv`. The final checker joins the ten authentic duplicate questions across packets. It rejects unknown family keys before writing a roster or counting outcomes and rejects invalid ordinary IDs before classifying targets.
