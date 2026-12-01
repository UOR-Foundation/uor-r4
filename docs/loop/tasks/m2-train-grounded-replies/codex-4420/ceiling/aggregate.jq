def count_by(f): map(select(f)) | length;
def prefix_counts:
    {prefixes: length,
     canonical_reachable: count_by(.canonical_reachable),
     alternate_reachable: count_by(.alternate_reachable),
     any_compatible_reachable: count_by(.reachable_id_witnesses | length > 0),
     alternate_rescues_canonical: count_by(.alternate_reachable and (.canonical_reachable | not)),
     any_compatible_original_ids: (map(.compatible_ids | length) | add),
     any_reachable_original_ids: (map(.reachable_id_witnesses | length) | add)};
def turn_counts:
    {turns: length,
     exact_tape_relaxed_feasible: count_by(.exact_tape_relaxed_feasible),
     exact_text_relaxed_upper: count_by(.exact_text_relaxed_upper)};
group_by(.arm) | map(
  .[0].arm as $arm | (map(select(.kind == "prefix"))) as $prefixes |
  (map(select(.kind == "turn"))) as $turns |
  {arm: $arm,
   prefixes: ($prefixes | prefix_counts),
   opening: ($prefixes | map(select(.offset == 0)) | prefix_counts),
   eos: ($prefixes | map(select(.canonical_terminal)) | prefix_counts),
   turns: ($turns | turn_counts),
   paired_articles: ($turns | group_by(.article) | map({article: .[0].article,
                       exact_tape_relaxed_feasible: all(.exact_tape_relaxed_feasible),
                       exact_text_relaxed_upper: all(.exact_text_relaxed_upper)})),
   article_2_edited_b: ($prefixes | map(select(.article == 2 and .supported and .variant == "constructed_edit" and .offset == 9))
     | map({compatible_ids, reachable_id_witnesses, archived_winner})),
   turns_detail: ($turns | map(del(.kind, .arm, .id)))
  }
)
