# [codex] The 289th token can change the elected ID on Wick

[codex] In the initial proposed test, disabling counts also changed the synthetic prior, and the short BOS example did not hash BOS into an active slot. The [independent reviewer](REVIEW.json) required matched priors, both shortened histories and a singleton BOS vote. The first bridge remains archived on Wick. The corrected [order](FINITE-ORDER.md), [sheet](FINITE-SHEET.md), [release](GO.json) and [FIT](FIT.json) bind the repaired executable. An outer preflight looked for the reviewer manifest under the wrong filename and exited before launching a model or CUDA work. The subsequent launch verified the actual review manifest.

[codex] Two 289-token histories differ in one distant ID while sharing all 288 following IDs. Both count readouts elected 701 for the first history and 702 for the second. Truncating the histories to their identical 288-ID tails made both elect 701 with identical full candidate records. With all counts disabled under the same nonzero synthetic prior, both intact histories also elected 701. Each read included all 4,095 eligible original IDs. [Physical result](result.json)

[codex] Physical CUDA and the Rust reference agreed on fixed counters, candidate records, elections, ties and the 584 serialized bytes. A BOS-only history cast an EOS vote in order-1 slot 9. The device also passed the masked-vote, collision, overflow, cap and EOS controls. The Wick process took 0.29 s on the owned 4090. The fixture used synthetic priors and opened zero real prompts. It establishes the count mechanism can detect this distant change under the stated conditions. Its effect on language still requires measured literal replies. [Time](elapsed.txt) · [Output manifest](members.sha256)

[codex] Restore the raw result and source stages under Wick ZFS /mnt/plexpool/uor-r4-corpus/runs. Verify each stage manifest before use. The ordinary executable is common to all prospective endpoints. The byte subtotal of carrier, tokenizer, executable and one nonempty attachment is 3,990,252,764.

| Stage | Directory | Manifest SHA-256 |
|---|---|---|
| Native frequency reference | codex-4415-frequency-v2.G0Q7oowK | d5eb81e2603e1a66dcfffef3031cafc2a3452b06ccdbdbce678d34ccc15cdfab |
| CUDA object and adapter | private-4415-frequency-v2-aot.niQ49UVC | e0e03db36bae6cdbb8308e671fcd545aeaa119b0a5b12cce9da678937f5da0d7 |
| Corrected synthetic bridge | private-4415-frequency-finite-v2.kXLpehfx | 20f70a8074c0c96ee6e53608383276a1e8458271a00562abb6fe43963056d791 |
| Independent FIT (review-members.sha256) | private-4415-finite-fit-review.ahcqRS3v | 44f5f55a55613c4f04d803eec651e8344ab7c2de67426ffed8b6c4da4ac8d673 |
| Physical result | codex-4415-frequency-finite-run-JGEyXy3Z | a8f3cd3f8841a83e4d16297a0cc45aae95ca9b7b608c901a71c9b7e766d0da2e |
| Common ordinary client | codex-4415-frequency-client.NpAPOrGn | 6aa3e997e256210e27f050f7e8e1204e83530d8964e9c08c8eafc85437df65ce |
