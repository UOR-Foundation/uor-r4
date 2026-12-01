# Crossed-TRAIN fit readback

```text
readback.sh SEALED_RUN SEALED_TRAIN SEALED_EVAL PINNED_4404_OBSERVATION NEW_REPORT
```

The report uses the 24 training-wording histories across both fact assignments, including the reversed assignment omitted from single-arm supervision. The frozen sweep identifies the strongest eligible coarse rival cell and strongest eligible original ID inside the target cell. Final single-arm sweep ranks are available for original-fact supervised boundaries. Final crossed-arm sweep ranks cover both fact assignments. The physical teacher audit supplies the target's full-field original-ID rank, winner, and exact margins at every boundary across all arms. A strict head win has positive margin. A zero margin is a tie. Failure is classified by the winning cell before considering fine rank in the target cell.

The collision census checks all 108 distinct TRAIN feature boundaries. A coarse conflict requires exactly equal coarse words and different target cells. A fine conflict requires exactly equal fine words and two eligible targets in one cell. A joint conflict requires equal features in both heads and distinct original targets. Comparisons use the complete signed arrays.

The first ordinary error is matched against the same boundary in the frozen and current checkpoint's conditional scores. Only the ordinary arm actually reaching the supplied target prefix is verified against the conditional state hash. Held discriminating boundaries are included when the crossed arm completes at least one TRAIN pair. Their conditional choices and margins against the strongest rivals are reported separately from the actual free trajectories. The decisive head is coarse for different target cells and fine for alternatives in one cell. A positive strongest-rival margin proves strict preference for the target at that head. If the opposite cell or ID is the elected strongest rival, its direct margin also resolves a tie or strict opposite preference. Other comparisons remain unresolved from these observations.

This is an exploratory readback of registered, sealed measurements. It runs no model and changes no acceptance rule.
