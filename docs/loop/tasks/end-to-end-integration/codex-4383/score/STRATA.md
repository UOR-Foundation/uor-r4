# Within-TRAIN source-start strata

Run the independent supplement after the three label-blind prediction files
are frozen. Pass the TRAIN-only grade, input-freeze and exact fit schedule
alongside those predictions.

```sh
bash score/strata.sh "$grade" "$freeze" "$fit_schedule" \
    "$frozen_predictions" "$aligned_predictions" "$exchanged_predictions" > strata.json
bash score/strata-finite.sh "$fresh_output_dir"
```

The supplement rederives the greedy matching from the admitted pair list,
checks that the full TRAIN pair grade yields that exact same admitted list,
and binds each prediction to the ordinary prefix and the original candidate
at its one-based ordinal. The case split compares questions used by the
matching with other scoreable TRAIN questions. The pair summaries separately
count the exact matching, pairs with two, one or zero scheduled questions, and
same-first-ID pairs. The same-first-ID comparison counts strict both-own wins
where neither control gets both starts correct.

An unchanged original occurrence requires equality of role, turn, prefix
position, token ID and original byte interval across both questions. An
unchanged prefix position is also counted independently. The case summaries
show the most selected ordinal, the selected role and passage relationship,
and the selected position relative to the annotated interval. Gold is used
only after inference. Shared questions make paired rows dependent, and the
unscheduled subset belongs to the same exposed TRAIN partition.
