# Restore the Wick measurements

The full ZFS archive is `/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-instruction-admission-phase-archive`. Its file manifest covers 21,445 members and has SHA-256 `bdfaa47a182fbdc12d9a1ffb6dbcb5c5b546de9220bf932464c17cc878502a10`. It contains the two signed reference models, the measured policy D11s, the frozen train and held data, source archive, exact executables, raw ordinary results, withheld-family device traces, independent grading, and all policy replay receipts. It uses same-dataset hardlinks. The archived evidence remains readable independently of the original run directory.

The pinned compact packet contains three files totaling 1,507,563 bytes. Its SHA-256 is `bbc0172d63872d4bad851c85d031a56b84ae56a67a7d27bd9befeaa44db3f424`. The compressed packet retains the gate records, fitted integer words, 138 checksummed members, ordinary summaries and original prefix bytes for each eligible artifact. Given the signed parent D11 (`2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302`), the included script reconstructs both complete D11s and checks their hashes. [Private immutable packet](https://huggingface.co/datasets/caseyallard/uor-r4-store/tree/f07670bf63056eaa546d425232e5a6aef2b21456/results/codex/instruction-admission-phase-20261125-bbc0172d6387) · [Download receipt](evidence/private-packet.json)

Wick downloaded all three files from that revision, compared the downloads byte for byte, verified each extracted member and reconstructed both 120,791,830-byte D11s. A clean ordinary rerun used the downloaded model prefixes, the archived signed parent, tokenizer, executable and scripts. The first complete TAKE/DEFER pair by stable pair ID, plus one historical retention case, were served in all four arms, plain and traced. All 24 processes matched their original stdout, stderr and exit codes. [Clean ordinary replay](evidence/restore-replay.json)

From a new directory on Wick, use the signed parent saved under the archive's `payload/signed/`. `packet` here contains the downloaded `SHA256SUMS`, `MEMBERS.sha256` and `measured.tar.zst`.

```bash
archive=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-instruction-admission-phase-archive
script="$archive/payload/delivery/archive-wick.sh"
bash "$script" verify packet "$archive/payload/signed/parent.d11" restored
bash "$script" replay "$archive" restored/models replay
```

The original TRAIN source archive is inside `payload/instrument/source.tar.zst`. Its exact source revision is `1ba1d14a91a04f979ea893b4aea88155e96ffb44`. The supplemental interval reduction, ordinary results and restoration scripts are separately bound in the archive.
