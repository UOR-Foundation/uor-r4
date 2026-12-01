# [codex] What directing source credit changed in the trained weights

[codex] Stock and zero redirection produced the same checkpoint and the same training trajectory over all 128 steps. Omitting the requested source or its rival changed the applied K and V gradients at all 128 updates, and the two resulting update states differed from one another at every step. Each saved checkpoint reloaded with its recorded SHA-256. The ordinary reply comparison is scored separately. [Verified comparison](receipt/cross-arm.json) · [Owner's diagnostic scope](../DIAGNOSTIC-SCOPE.md)

| [codex] Weight update | Steps | Supervised original IDs incl. EOS | Process wall time | Checkpoint SHA-256 prefix |
|---|---:|---:|---:|---|
| Stock | 128 | 3,072 | 376.21 s | 2ad99993e917 |
| Redirect zero positions | 128 | 3,072 | 794.45 s | 2ad99993e917 |
| Omit requested source | 128 | 3,072 | 748.32 s | 166b0753fb56 |
| Omit rival source | 128 | 3,072 | 746.77 s | 6bbbedbf72b3 |

[codex] The 4090 fit supervisor ran on Wick from 17:50:22 to 18:34:48 UTC on 29 November 2026, including the 47-second suspension during the zero arm. The experiment used no rental. Each arm saw 512 EOS targets. These counts include repeated training on the same 12 conversations. Only the layer-four K/V parameter slices could change. The source-time masks were available for training; the ordinary client receives only the messages.

[codex] The ZFS recovery package is in Wick's /mnt/plexpool/uor-r4-corpus/runs/codex-4413-fit-custody.FiBdyq6R. All 20 fit files were restored byte-for-byte, including the four models and full step ledgers. The fit member manifest hashes to 66fe16923f8f7900d2df7c2125fde1d927eb1179c7ed9bf309366c555772cd38, the compressed recovery archive to 7dad03f2f8879bf42c1bac93ed858cda5c790543dd1a9e58c6c177feb1908ec3, and the custody manifest to 0045f382936c92209d08966a36358bfe46de2c25ee16251e134dd30b682efd32. The recovery package includes the private fits, release and supervisor records. [Fit file identities](receipt/fit.members.sha256)
