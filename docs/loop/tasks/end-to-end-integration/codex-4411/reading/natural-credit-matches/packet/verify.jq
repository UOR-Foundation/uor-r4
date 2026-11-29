def assert($ok; $message): if $ok then . else error($message) end;
def row:
  . as $r
  | ($r.prompt.prefix | length) as $p
  | ($r.input_ids | length) as $d
  | ($r.timing | .source_kv_t) as $sites
  | ([$receipt[0].pairs[] | select(.pair_id == $r.pair_id)] | .[0]) as $expected
  | assert($r.id == $r.prompt.id and $p == $expected.prompt_ids and $d == $p + 6
      and $r.input_ids[:$p] == $r.prompt.prefix and $r.input_ids[$p:] == $r.target_ids;
      "ordinary prefix or target identity differs")
  | assert([$r.input_ids[] | select(. == 1)] == [1] and $r.target_ids[-1] == 1
      and $r.response_mask == ([range(0; $p) | 0] + [range(0; 6) | 1])
      and $r.timing.eos_mask == ([range(0; $d-1) | 0] + [1]);
      "missing, repeated, or unsupervised EOS")
  | assert($sites == $expected.source_kv_t;
      "wrong source K/V positions")
  | assert($r.timing.target_token_t == [range($p; $d)]
      and $r.timing.next_id_input_t == [range($p-1; $d-1)]
      and $r.timing.eos_token_t == $d-1 and $r.timing.eos_input_t == $d-2;
      "wrong absolute target or EOS times");
def exposures($rows; $block; $role):
  [$block.lanes[] as $lane
   | $rows[$lane.row_id] as $r
   | $r.timing.source_kv_t[$lane[$role]][] as $site
   | $r.timing.next_id_input_t[] as $t
   | [$r.edition, $site, $t]] | sort;
assert(length == 12 and map(.id) == [range(0; 12)]
    and (map(.prefix_u16le_sha256) | unique | length) == 12;
    "wrong unique history roster")
| map(row) as $rows
| $treatment[0].blocks as $blocks
| assert(($blocks | length) == 4 and ([$blocks[].lanes[]] | length) == 16;
    "wrong treatment block or lane count")
| assert(all($rows[];
    . as $r
    | $rows[$r.question_swap_row_id] as $q
    | $q.pair_id == $r.pair_id and $q.edition == $r.edition and $q.question_slot == 1-$r.question_slot
      and $q.question_swap_row_id == $r.id
      and all(range(0; 3);
        . as $e
        | $rows[$r.same_question_edition_row_ids[$e]] as $alternate
        | $alternate.edition == $e and $alternate.pair_id == $r.pair_id
          and $alternate.question_slot == $r.question_slot
          and $alternate.prompt.prefix[-64:] == $r.prompt.prefix[-64:]));
    "edition, question, or last-64 identity differs")
| assert(all($blocks[];
    . as $b
    | ($b.lanes | length) == 4 and [$b.lanes[].asked_source_slot] == [0, 1, 0, 1]
      and all(range(0; 4);
        . as $i
        | $b.lanes[$i] as $lane
        | $rows[$lane.row_id] as $r
        | $r.pair_id == $b.pair_id and $r.question_slot == $i%2
          and $r.edition == (if $i < 2 then 0 else $b.edited_source_slot + 1 end)
          and $lane.rival_source_slot == 1-$lane.asked_source_slot)
      and exposures($rows; $b; "asked_source_slot") == exposures($rows; $b; "rival_source_slot"));
    "treatment row references or exact time exposure differ")
| assert(([$blocks[].lanes[].row_id] | group_by(.) | map(length) | sort)
    == [1,1,1,1,1,1,1,1,2,2,2,2];
    "original rows were not shared by reference")
| {unique_histories: 12, treatment_blocks: 4, treatment_lane_references: 16,
   independent_row_time_readback: "PASS"}
