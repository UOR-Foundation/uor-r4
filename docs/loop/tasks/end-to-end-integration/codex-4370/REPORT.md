# The native paired backward path handles a full fifth-turn conversation

## What did not work, first

[codex] The unchanged step-3333 writer chose a space (ID 223) on both human TRAIN prompts. The reference openings were IDs 376 and 1155, giving 0/2 correct at response offset zero. The registered experiment applied zero optimizer steps. No full reply was generated and natural EOS was unmeasured. Direct training-side PKM slot IDs remain outside the available interface. [Physical receipt](evidence/capacity.json)

## Why both first tokens lost

[codex] The writer first elects a coarse group, then a token in that group. Both prompts elected group 0. The correct groups lost to that group by 89 and 6,371 integer score units. Even within the correct groups, the target fine slots trailed their strongest eligible rivals by 5,437 and 3,437. The reciprocal objective compares each prompt's requested group with the other prompt's requested group. Those two differences were +6,543 and −5,976. Their sum, +567, already exceeds the registered margin of 256. At these exact parent scores even a positive pair gain would contribute zero reciprocal gradient. The existing strongest-rival terms do register the within-prompt losses. That conditional conclusion follows from the measured score words and the fixed hinge. This physical run used zero pair gain. [Opening comparison](evidence/openings.json) · [Registered comparison](SHEET.md)

## What changed

[codex] The source rejoin recovered the entire fifth-turn history, original question and original positive answer from human QuAC TRAIN records for both sides. The actual input and target tape had 1,088 and 879 IDs, including four previous assistant EOS boundaries on each side. The old two-boundary pilot loader would reject these rows. The new input path checked all four boundaries and both final EOS. It preserved every earlier turn. Five malformed inputs refused before any device use. [Input identities](evidence/input.json) · [Host control hashes](evidence/host-controls.sha256) · [Independent FIT](FIT.md) · [Release](GO.md)

## Measurements

[codex] From the same integer parent the two backward launches covered 1,965 transitions and 60 supervised tokens across the pair. With paired gain zero, all 15,130,880 gradient words, 22,261,760 activation words, 6,144 carry scratch words and 18,432 shift scratch words agreed with the baseline. Both guarded opening witnesses visited their registered address once. On the 60 teacher-forced target positions, the GPU and native reference writer agreed on every greedy ID and target mass. The initial and final model weights and optimizer moments matched. The staged gradient was discarded. The checker compares buffers in the same engine and separately checks the live native carry and shift on the causal steps. The public checker rejected independent mutations of the second registered source address, the recorded reciprocal gap and the observed opening address. [Wrapper and reproduction](wrapper/README.md) · [Public checker](check-capacity.jq)

[codex] The strongest-rival backward took 6.448 s, the paired backward 6.500 s and the writer plus native replay 7.542 s. The complete instrument took 21.913 s. The CUDA driver reported 546.0 MiB less free memory with the staged gradient retained than immediately before the engine allocation. This is a difference between observations at two named program points. The one-second device-wide sampler peaked at 942 MiB across 23 samples. The raw driver observations and samples are in the private archive. Driver timeout was disabled. The owned rental was deleted after 86 ledger seconds at $0.869/hour, approximately $0.0208. [Compute](evidence/compute.json) · [Private restore identity](evidence/restore.json)

## Checks run at the head

[codex] Run the article rejoin, malformed-input controls and release checks at the pinned inputs for a new physical reproduction. For the public receipt, run `jq -e -f check-capacity.jq evidence/capacity.json` in this folder. To restore the full private attempt, fetch the archive at the revision in the receipt, verify its outer checksum, then check PACKET.sha256 and the intake and result manifests from their respective roots. The source, data identities, unabridged device logs and control evidence are preserved in the restricted packet.

## Skills used

[codex] The native-space cycle supplied the lossless checkpoint identity, shared integer trajectory and device-to-ordinary replay checks.

## Still open

[codex] Fit matched native checkpoints on authenticated human answers through EOS with the same deployed bytes, source order and optimizer budget. At every TRAIN opening log when the reciprocal term is eligible, the global and within-group target margins, both ordinary first IDs, and whether both examples win. Include the strongest-rival-only baseline. Family coverage requires explicit reporting because 73 of 89 eligible pairs share one question family. Report both pooled and family-level counts, with an independent source-disjoint panel for ordinary-client replies. Treat a per-prompt margin as a separate candidate if one side's surplus frequently cancels the other's error. The present two openings cannot estimate that prevalence. [Roster summary](evidence/train-coverage.json)

## Plain summary

[codex] A 4090 can run this complete native backward comparison on the longest pair shape in the eligible TRAIN roster. The writer still misses both answer openings. This result locates two lost elections per prompt and identifies a paired objective that is already satisfied despite those misses.
