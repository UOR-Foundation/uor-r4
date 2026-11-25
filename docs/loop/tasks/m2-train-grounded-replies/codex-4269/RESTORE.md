# Restore the Wick measurements

The Wick ZFS archive contains 49,433 files with 3,956,028,753 logical payload bytes and manifest SHA-256 `36cce155f169c46a787611731c72ab09019eb68f711862f68dcba6abadb1321e`. It uses same-dataset hardlinks for the signed reference D11s, seven window-policy D11s, exact executables, frozen panels, GPU fit artifacts, ordinary protocol-2 streams, and independent comparisons. It also preserves the supplemental RTX 4090 output under its own host directory. The physical Wick replay was pending when the main archive sealed. [Archive receipt](evidence/zfs-archive.json)

The frozen source snapshot under `payload/authority/source.tar.zst` was bound to revision `f8756688b1c37517fe5122aa29e2de988171b4c5` with SHA-256 `4f23920981e753bdedef26a75d7c9a8407c4af64b2ff19ed39183c2d7c72d3a1`. The archive includes the separate revised-client readback, which matched all 4,352 traced captures.

The private packet contains three files totaling 118,591 bytes and 199 checksummed members. The compressed member archive has SHA-256 `e4e7d439447fbb4c0fddd5b3f3e3156254b1ed0cada124bf7f9a38d7ddaf2f49`. Wick downloaded the three files from the pinned revision and compared them with the upload. Appending the signed parent (`2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302`) to each prefix reconstructed all seven 120,792,394-byte D11s with their original SHA-256 hashes. [Pinned private packet](https://huggingface.co/datasets/caseyallard/uor-r4-store/tree/87dd3d47958dc213ba02851b7987e3e46287ec3b/results/codex/window-pair-ending-20261125-e4e7d439447f) · [Download receipt](evidence/private-packet.json)

From a fresh directory on Wick, place the three downloaded files `SHA256SUMS`, `MEMBERS.sha256` and `measured.tar.zst` in `packet`.

```bash
archive=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-window-pair-ending-archive
script="$archive/payload/delivery/archive-wick.sh"
(cd "$archive/payload" && sha256sum --strict --quiet -c ../files.sha256)
bash "$script" verify packet "$archive/payload/signed/parent.d11" restored
bash "$script" replay "$archive" restored/models replay ordinary-v1
```

The clean replay used those downloaded model prefixes and the archived executable, tokenizer and scripts. It served both sides of the retained job/home pair under ordered and permuted arms, plain and traced. The ordered arm gave both exact replies through EOS, while the permuted arm opened with home on both sides. All eight processes matched archived stdout, stderr and exit status byte for byte. [Clean replay receipt](evidence/restore-replay.json)
