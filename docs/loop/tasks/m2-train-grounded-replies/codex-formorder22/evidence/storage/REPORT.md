# October backup custody and Hub storage

The current-tree move recovered **0 bytes of quota**. The Hub stores the three archived payloads for older revisions and includes them in `usedStorage`. Project restore instructions reached GitHub `main` via [PR #4157](https://github.com/UOR-Foundation/uor-r4/pull/4157) before the Hub tree changed.

## Wick custody

Three October backup tars, totaling **11,145,610,752 bytes**, and their three member lists were downloaded directly to Wick from Hub revision `7e60f9da0bf63317956418e53492433fe598f556`. Each tar matched the exact size and SHA-256 in the Hub inventory and the original GitHub archive manifest. A copy on a separate physical ZFS pool on the same machine independently passed checks for all three tars and member lists.

- Primary copy on the mirrored Plex pool: `/mnt/plexpool/uor-r4-corpus/archives/hf-sweep2-20261122.9SoPHGx0`.
- Separate NVMe pool copy: `/mnt/nvme2tb/staging/uor-hf-sweep2-20261122.9SoPHGx0`.
- The primary copy includes `SHA256SUMS`, `INVENTORY-SHA256SUMS`, `objects.tsv`, and `readback.log`. The secondary copy has matching manifests and its own `readback.log`.
- Sample restores from all three tars matched their recorded member lengths and agreed byte for byte between GNU tar extraction and a separate streamed tarfile read. The primary copy has both `restore-probe.log` and `restore-probe-streamed.log`. The tars retain their original macOS attributes.

## Hugging Face current tree

A parent-conditional commit removed the three specified tar paths and installed the checked [Wick retrieval index](WICK-RESTORE.md) in the same directory. The [commit on the private dataset](https://huggingface.co/datasets/caseyallard/uor-r4-store/commit/c6ca355a828e5fe652935e60f1bf5461cd76bc3a) is `c6ca355a828e5fe652935e60f1bf5461cd76bc3a`. Its exact additions and removals are in [hf-main-move.json](hf-main-move.json).

| Metric | Before | After |
| --- | ---: | ---: |
| `mainSize` | 109,442,033,282 | 98,296,423,873 |
| `usedStorage` | 91,893,896,827 | 91,893,896,827 |
| Private usage across both account datasets at baseline | 99,999,996,119 | 99,999,996,119 |

The tree delta is 11,145,609,409 bytes, accounting for the three files and the 1,343-byte index. All 26,085 retained paths matched the original Git blob IDs, sizes and, where applicable, LFS hashes. Hub readback of the index matched its local SHA-256. All 3,731 LFS objects and the commits at the two historical pins remained listed. See [the full tree comparison](hf-main-readback.json).

The reader audit found no executable references in five project worktrees or in the SpiralCore and LexLean checkouts. A historical Q4 order refers to the laptop tar as a source. The Wick copy provides the same bytes. Fresh HTTP range reads at the parent commit and at the earliest retained commit, `1255168e2db446709b79998d486c9f968587b0b9`, returned the expected sizes and identical first 512 bytes for all three tars and the retained `home-loose.tar` control. See [the historical data-plane checks and private account usage](hf-post-main-probes.json).

After the move, Wick forced a complete download of all three payloads from the parent revision into a new directory with a separate Xet cache. All 11,145,610,752 downloaded bytes passed [full SHA-256 readback](hf-historical-full-readback.txt) using the original archive manifest.

The purge of the three server-side LFS objects is pending authorization. The operation affects downloads for older references to those objects. The installed Hub client defaults to rewriting Git history, so an authorized purge must explicitly use `rewrite_history=False`. Successful quota recovery would reduce the store's `usedStorage` to 80,748,286,075 bytes before any concurrent writes. Verification requires the live object inventory, retained control reads, measured quota, and an authenticated upload that previously exceeded quota.
