def pairs:
  group_by(.group.questions | map(.id) | sort)
  | map({item: .[0], directions: map(.group.edited_slot) | sort});
def qids: .item.group.questions | map(.id);
def norm: ascii_downcase | gsub("[^a-z0-9]+"; " ") | gsub("^ | $"; "");
def qtexts: .item.group.questions | map(.question | norm);
def overlap($a; $b): any($a[]; . as $x | $b | index($x));
def distance:
  .item.source_positions_in_original_prompt
  | .[1][0] - .[0][0];
pairs as $pairs
| [
    range(0; $pairs|length) as $i
    | range($i+1; $pairs|length) as $j
    | $pairs[$i] as $a | $pairs[$j] as $b
    | {article: ($a.item.group.article == $b.item.group.article),
       passage: ($a.item.group.passage == $b.item.group.passage),
       question_id: overlap(($a | qids); ($b | qids)),
       question_text_ascii_normalized: overlap(($a | qtexts); ($b | qtexts))}
  ] as $overlap
| {
    pairs_with_both_directions: ([$pairs[].directions | select(. == [0, 1])] | length),
    strict_pairs_by_article: ($pairs | group_by(.item.group.article) | map(length) | sort),
    source_start_gap_ids_by_pair: ([$pairs[] | distance] | sort),
    ordinary_prompt_ids_by_pair: ([$pairs[].item.original_ids_per_prompt] | sort),
    overlaps_among_unordered_pairs: {
      comparisons: ($overlap | length),
      shared_article: ([$overlap[] | select(.article)] | length),
      shared_exact_passage: ([$overlap[] | select(.passage)] | length),
      shared_question_id: ([$overlap[] | select(.question_id)] | length),
      shared_ascii_normalized_question: ([$overlap[] | select(.question_text_ascii_normalized)] | length)
    }
  }
