# Blind panel ledger

A panel that has been read is spent for selection purposes. Record every read here. Counts before 5 Dec are not reconstructed in this file: UNVERIFIED, the measurement owner fills them in from the notebooks.

| Panel | Pairs | Reads (who, when, result) | Status |
|---|---|---|---|
| m2 blind panel behind claude-469 / 477 / 484 | 128 | 51 (claude-469), 7 (claude-477/478), 21 (claude-484); others unverified | treat as spent |
| fresh strict-heldout (12 pairs x 2 orders = 24 reads) | 24 | none | to be created and sealed by the measurement owner |
| fresh blind panel (128 pairs) | 128 | none | to be created and sealed by the measurement owner |

## Bet 4 Step 0 (claude-495)
| Item | Owner | Hash / status |
|---|---|---|
| slot0 (generator A, vocab, trainer, scorer) at `c90eb41c`, sha256 over sorted `git ls-files` sha256sums: `12f9bc43551fe29c2420061eaa0d5c4fdbf0a43d3b561d26b141e37965b8b9b6` | claude (lead) | committed before panel B is written |
| panel B, 4 blocks x 400 real + controls, written against `docs/loop/tasks/m2-train-grounded-replies/claude-495/CONTRACT.md` | antigravity (cover deepseek) | NOT SEALED: bench to write, keep files out of the repo, publish only the SHA-256 per block here |
| reads of panel B | | none |
