# October backup custody and Hub storage

The current-tree move recovered **0 bytes of quota**. The subsequent owner-authorized LFS purge recovered **11,145,610,752 bytes**. Project restore instructions reached GitHub `main` via [PR #4157](https://github.com/UOR-Foundation/uor-r4/pull/4157) before the Hub tree changed.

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
| Private usage across both account datasets | 99,999,996,119 | 99,999,996,119 |

The tree delta is 11,145,609,409 bytes, accounting for the three files and the 1,343-byte index. All 26,085 retained paths matched the original Git blob IDs, sizes and, where applicable, LFS hashes. Hub readback of the index matched its local SHA-256. All 3,731 LFS objects and the commits at the two historical pins remained listed. See [the full tree comparison](hf-main-readback.json).

The reader audit found no executable references in five project worktrees or in the SpiralCore and LexLean checkouts. A historical Q4 order refers to the laptop tar as a source. The Wick copy provides the same bytes. Fresh HTTP range reads at the parent commit and at the earliest retained commit, `1255168e2db446709b79998d486c9f968587b0b9`, returned the expected sizes and identical first 512 bytes for all three tars and the retained `home-loose.tar` control. See [the historical data-plane checks and private account usage](hf-post-main-probes.json).

After the move, Wick forced a complete download of all three payloads from the parent revision into a new directory with a separate Xet cache. All 11,145,610,752 downloaded bytes passed [full SHA-256 readback](hf-historical-full-readback.txt) using the original archive manifest.

## Quota recovery

After the owner selected “Reclaim the 11.15 GB after verification,” both Wick copies and their member lists passed a fresh SHA-256 check. A [fresh Hub preflight](hf-lfs-purge-preflight.json) verified the exact object IDs, current tree, branch, and quota. The Hub [accepted the request](hf-lfs-purge-accepted.json) to remove those three LFS objects with `rewrite_history=False`.

The [first metrics read](hf-lfs-purge-first-metrics.json) still reported the prior quota. The [subsequent live verification](hf-lfs-purge-inventory-and-data-plane.json), before any uploads, showed the store's `usedStorage` at **80,748,286,075 bytes** and private account usage at **88,854,385,367 bytes**. The LFS inventory fell from 3,731 to 3,728 objects. The three approved IDs were the only inventory differences, and their sizes sum to the measured quota reduction.

The prior head, earliest retained commit and tree-move commit remained in Git history. Fresh byte requests for the three purged payloads at both historical pins returned HTTP 403. Retained `home-loose.tar` and the earlier pinned Codex count artifact still returned HTTP 206. The original tar bytes continue to be available through both verified Wick copies.

## Evidence upload and remaining quota

The authenticated Wick upload succeeded at [Hub commit `56301f7a`](https://huggingface.co/datasets/caseyallard/uor-r4-store/commit/56301f7a82c5ebf2f3a9b6fc78b81a8aca44052c). It added the assistant-next and home-handoff evidence, plus the form-order evidence, writer source, and checksum manifest. The [upload receipt](hf-evidence-upload.json) identifies all five files, their sizes, and SHA-256 digests.

Wick then forced a full download of all five pinned files into a new directory with an independent Xet cache. The [fresh readback](hf-evidence-fresh-readback.json) verified each size and SHA-256, totaling 796,417,010 bytes.

The [final tree and quota audit](hf-final-quota-and-tree.json) found only the three authorized removals and six expected additions, including the restore index. All 26,085 retained original files matched their prior identity. The four compressed uploads added 796,416,839 bytes of LFS quota usage. The 171-byte checksum manifest is a regular Git blob.

| Private quota measure | Bytes |
| --- | ---: |
| Baseline across both datasets | 99,999,996,119 |
| After purge and before uploads | 88,854,385,367 |
| After uploads | 89,650,802,206 |
| Net recovered from baseline | 10,349,193,913 |
| Room under the 100 GB limit | 10,349,197,794 |
