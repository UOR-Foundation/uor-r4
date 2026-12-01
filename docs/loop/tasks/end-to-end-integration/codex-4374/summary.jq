def count(f): map(select(f)) | length;
def pair_result:
  if length != 2 or (map(.condition) != ["stop","continue"]) then error("incomplete pair") else . end
  | .[0] as $stop | .[1] as $cont
  | {
      pair:$stop.pair, stop_id:$stop.native.release_id, continue_id:$cont.native.release_id,
      release_flip:($stop.native.release_id != $cont.native.release_id),
      before_state_words_differ:($stop.state_before_words_sha256 != $cont.state_before_words_sha256),
      after_state_words_differ:($stop.state_after_words_sha256 != $cont.state_after_words_sha256),
      before_token_count_differs:($stop.tokens_seen_before != $cont.tokens_seen_before),

      both_first_free_match:all(.[]; .native.first_free_match),
      both_exact_through_eos:all(.[]; .native.exact_through_eos)
    };
if length != 16 or map(.id) != [range(1;17)] or any(.[]; .release_parity != true)
then error("invalid capture roster") else . end
| (group_by(.pair) | map(pair_result)) as $pairs
| {
    endpoint:$endpoint, rows:length, native_release_parity:count(.release_parity),
    native_first_free_match:count(.native.first_free_match),
    native_exact_through_eos:count(.native.exact_through_eos),
    by_instruction:(group_by(.condition) | map({
      instruction:.[0].condition, rows:length, native_first_free_match:count(.native.first_free_match),
      native_exact_through_eos:count(.native.exact_through_eos)
    })),
    scripted_reference_correct_first_free:count(.scripted_reference.correct.first_free_match),
    scripted_reference_swapped_first_free:count(.scripted_reference.swapped.first_free_match),
    scripted_reference_correct_exact:count(.scripted_reference.correct.exact_with_eos_marker),
    scripted_reference_swapped_exact:count(.scripted_reference.swapped.exact_with_eos_marker),
    native_release_flips:($pairs | count(.release_flip)),
    pairs_with_distinct_state_words_before:($pairs | count(.before_state_words_differ)),
    pairs_with_distinct_state_words_after:($pairs | count(.after_state_words_differ)),
    pairs_with_distinct_token_counts:($pairs | count(.before_token_count_differs)),

    native_pairs_both_first_free_match:($pairs | count(.both_first_free_match)),
    native_pairs_both_exact_through_eos:($pairs | count(.both_exact_through_eos)),
    pairs:$pairs, per_row: .
  }
