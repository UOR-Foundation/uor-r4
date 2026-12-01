# [codex] Verify the 4416 artifacts on Wick

[codex] The private stages below live under `/mnt/plexpool/uor-r4-corpus/runs` on Wick ZFS. The scientific source for the ordinary client is also in Git. [Restore and verify 439 source files](client/README.md).

| Stage | Wick directory | SHA-256 of members.sha256 |
|---|---|---|
| Address intake | private-4416-p4-source-entry.Ao7SOMQT | e3755dffa25a70c649f69344f5616e24dbbd2446bf6ae83e9de2eab1b9c585ce |
| Whole-article packet | private-4416-p4-source-entry-packet.eYbbtkkn | 60af9ced06108ea6f27e7867eb3949f97fe69bc2d4320ae120599589e935a3be |
| Combined CUDA stage | private-4416-source-entry-cuda.lKr5fERr | 87828ec0ecf70643a52738aaec0aaa0c771954b2a29972e909151a20dbcde9a7 |
| Synthetic differential | codex-4416-source-entry-finite-run-1mfj7MRZ | c29f17139f5beada8c4da2257f469468b1a78e75196e5eff3854d1806de54eed |
| Four learned heads and zero | codex-4416-source-entry-train-run-9QZKjAN3 | 8ab230c456da5347e04add1a55944d1db6452094a5d43f2ce0ea1d4b54e1ad20 |
| Blind physical source scores | codex-4416-source-entry-cold-run-7CyOuIgW | a55e49f672b277e5a21452e3a9d2ff99066e8a4b6aeaf53a9b2c25ed64763c13 |
| Detached physical grade | codex-4416-source-grade.rlnEmBtm | a76c48eb55a30a6e7f42fd2ec8edb9c93b17642f6b362f465a05c04e1eb1bebf |
| Independent recount | codex-4416-independent-recount.FSamCpZ9 | 1bd9e4774c1fbfd2d03e1628d45c7a149a860583a201407aa57e4e78c5128bca |
| Restored source archive | codex-4416-source-custody.chuetFhW | 29b8ecc3940ddd0e22691dd378ee7f1fa0f9ce2e893660d8b81ad1db7d786d97 |
| Ordinary processes | codex-4416-cold-QpUbC3XK | abba7425e64edf46e819ff4999fbd69fdcb3cf6dbf0dcbd200625c78bb4efce7 |
| Detached ordinary grade | codex-4416-ordinary-grade.BjHy4Fre | a5938673ed38d6fe4d8055bcdf183402898a5874deb967f3de225b539775a430 |
| Blinded text packet | codex-4416-blind-replies.5pLtpIFr | 427dbb753221501569919a6d0621ed26741d0c48b63e9286cb111aa3c0a65cdc |
| Ordinary sample | codex-4416-ordinary-packet.aGuvvpLR | 537caa447f8ecbf7b686c797ff1aee06702297463c321aaa819301a843a85271 |

[codex] Check the listed member-manifest digest before verifying its listed files from the original stage directory using GNU `sha256sum --strict -c members.sha256`. Some manifests intentionally pin absolute paths to upstream originals. Keep the original naming and custody for those stages. The private study includes literal source text. Git retains the public aggregate grades.

[codex] To reproduce the primary source grade without loading a model, invoke the repository's [detached grader](grading/grade.sh) on Wick with the existing physical cold directory and its manifest digest from the table. It verifies the raw and independent label inventories, emits a new private grade and compares source choices to the true addresses under both questions. The first-error and visible-reply grades require the separate ordinary readout.

[codex] The separately restored real-result archive `codex-4416-result-custody.PWk74Mbd/real-results.tar.zst` has SHA-256 a1b8d34ad701b5c827b98c3a519c7196c18510bf5e2c8ad22a19e63c14ac635f. Its 359 files matched the originals on extraction, including every ordinary capture and its detached grade. Custody manifest e90ce70b8a93d530a5c8588cf4737b97a9b25dfa8c6c47cada2418e377346243 binds the receipt and archive. [Verified restore](ordinary/results/custody.json)

[codex] The corrected tied-source census is in `private-4416-source-feature-structure-repair.3XFNHhTZ` under the same Wick ZFS runs directory. Its `result/report.json` is the byte-for-byte [aggregate](structure/all-tied-sites.json), SHA-256 `0e6d9bae194de7f58511864c556679342b419cc051507b8470ba9a5d0baa1ae1`. The per-group private evidence is in `result/groups.jsonl`. The earlier single-candidate census remains in its original directory, recorded in the [structural report](structure/RESULT.md).
