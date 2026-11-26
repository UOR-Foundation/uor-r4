group_by(.field)
| map({
    key: .[0].field,
    value: {
      enrolled: length,
      offered_gold: (map(select(.diagnostic.wrong_feature_aliases != null)) | length),
      prompts_with_aliases: (map(select(.diagnostic.wrong_feature_aliases > 0)) | length),
      alternatives_or_pairs: (map(.diagnostic.wrong_feature_aliases // 0) | add),
      prompts_gold_tied_at_best: (map(select(.diagnostic.source_rank == "tied_at_best")) | length),
      prompts_gold_equal_distance_source_lost: (map(select(.diagnostic.source_rank == "equal_distance_source_lost")) | length)
    }
  })
| from_entries
