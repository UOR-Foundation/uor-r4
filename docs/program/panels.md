# Blind panel ledger

A panel that has been read is spent for selection purposes. Record every read here. Counts before 5 Dec are not reconstructed in this file: UNVERIFIED, the measurement owner fills them in from the notebooks.

| Panel | Pairs | Reads (who, when, result) | Status |
|---|---|---|---|
| m2 blind panel behind claude-469 / 477 / 484 | 128 | 51 (claude-469), 7 (claude-477/478), 21 (claude-484); others unverified | treat as spent |
| fresh strict-heldout (12 pairs x 2 orders = 24 reads) | 24 | none | to be created and sealed by the measurement owner |
| fresh blind panel (128 pairs) | 128 | none | to be created and sealed by the measurement owner |

## Pause status

The 3 Dec 14:37Z owner pause on training and blind panels was lifted by Casey on 5 Dec 15:23Z (verbatim in DECISION-LOG.md). Scheduled reads: Mon 7 Dec (bet 2 native read, fresh strict-heldout panel) and Fri 18 Dec (blind M2 read, fresh 128-pair panel). Each uses a fresh sealed panel created by the measurement owner and recorded in the table above before it is read; the DEV-test panel stays sealed.
