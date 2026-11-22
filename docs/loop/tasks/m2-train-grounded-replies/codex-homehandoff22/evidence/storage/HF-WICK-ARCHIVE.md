# Historical Codex artifacts on Wick

The private Hugging Face dataset `caseyallard/uor-r4-store` was inventoried at main commit `c90876ab3ea4b93ad5e84d284fc4e8d3a1a0792f`. Four former experiment outputs totaling 1,172,810,961 bytes were downloaded directly to Wick on 21 November 2026 Eastern time. The destination is `plexpool/uor-r4-corpus` on ZFS with about 40 TB available at intake. Wick holds the pinned inventory and download logs at `/mnt/plexpool/uor-r4-corpus/archives/hf-uor-r4-store.cKyUWqw9/`. The files under `payload/` preserve their exact Hugging Face paths.

| File under `payload/` | Bytes | Hub LFS SHA-256 | Historical Hub revision |
| --- | ---: | --- | --- |
| `results/codex/20261118-paired-role-fence-count/count/count-primary-10.tar.zst` | 343,432,485 | `533794843140bb037c19bc76304fac634812331d03ae35e58e8ee297a3f671a4` | `8d6fba843d6506848fd62491d3a27d8ae4dd8dd4` |
| `results/codex/20261118-paired-role-fence-count/count/count-primary-100.tar.zst` | 443,070,945 | `7e559e6be98720fe75baec4dcdf7338badcdc675b36f37691396687eabe6d073` | `cb6d98f9f67e44ba8422e4f4227680352b11d479` |
| `results/codex/paired-role-fence-count-20261118/writer-wick.tar.gz` | 7,083,871 | `1cadb3750c782cf7b2055211c8893c2f89a7ef017a54608538f2d5af641eac55` | `7b179448847e05ae59ace917f10b728ac6262002` |
| `results/codex/s2-replay-20261118/cuda-freeze/s2-one-percent.d11` | 379,223,660 | `640fa6884d258343e38804282405820999f40f23554848b0d2561b9833d478d9` | `37a6eaf572208a336f2af894be99d28a61ec4081` |

Wick read each regular file back with `sha256sum` and verified its exact byte count against the Hub inventory. The archive includes `SHA256SUMS`, `candidates.json`, `tree.json`, `codex-tree.json`, `source.json`, `historical.tsv` and the independent readback logs. The candidate writer archive also has the byte-identical main-tree alias `results/codex/content-support-count-20261118/writer-wick.tar.gz`.

Reader checks covered fresh project main `59b724a1eaf5e973bdfe9b4ba50bc6b35ac87429`, the open Codex PR #4139 head `1f20f4ab9f528b79047061a8af3a532cda0ccd70`, and the source, launch and active recipe areas of five listed Git worktrees. The exact hosted paths occurred in the historical codex-10 and codex-12 evidence records, which use the pinned revisions above. The count-replay rerun recipe accepts a new output path. It does not retrieve the archived D11. The finite diagnostic and other hosted model and training inputs were outside the selection. The status command showed no pods but explicitly omitted Vast because its provider adapter was absent.

Retrieve on Wick by running `cd /mnt/plexpool/uor-r4-corpus/archives/hf-uor-r4-store.cKyUWqw9/payload && sha256sum --check ../SHA256SUMS`. Copy the verified file from that root using the table path. For historical Hub retrieval, use `hf download caseyallard/uor-r4-store FILE --repo-type dataset --revision REVISION --local-dir DESTINATION`, substituting the path and pinned revision from the table.

Each historical revision was force-downloaded into a separate directory on Wick and compared byte for byte with its ZFS payload copy. All four comparisons passed. The forced readback of the writer alias also matched byte for byte. Those checks are recorded in `historical-readback.log` and `alias.log`.

The four exact file paths were removed from Hub `main` in a parent-conditional commit at `7e60f9da0bf63317956418e53492433fe598f556`. The post-commit lookup found the writer alias at that head and verified all four historical paths at their original revisions, including matching byte counts and LFS SHA-256 values. The full file tree went from 26,092 to 26,088 entries. Each remaining blob ID, size, and LFS hash matched the source tree. The post-removal download endpoints also returned the original revision, SHA-256 and size for each archived object. The removal kept Git history intact.

| Hub storage API field | Before | After |
| --- | ---: | ---: |
| `mainSize` | 110,614,844,243 | 109,442,033,282 |
| `usedStorage` | 91,893,896,827 | 91,893,896,827 |

Hugging Face rejected the subsequent upload of the authenticated assistant Next archive with HTTP 400 for storage quota. The tested archive is 43,277,528 bytes with SHA-256 `c9f1279d3a55ea60cc5665bb279968675fb8a80d54fb5da8d61b59ee8d465192`, verified on Wick against its `SHA256SUMS` at `/mnt/plexpool/uor-r4-corpus/archives/codex-assistant-next-20261121/`. The rejected upload left the Hub head at the archival commit.

[Hugging Face archival commit](https://huggingface.co/datasets/caseyallard/uor-r4-store/commit/7e60f9da0bf63317956418e53492433fe598f556)
