def count(condition): map(select(condition)) | length;
def token($decoder):
  . as $id
  | if $id == null then {id:null, meaning:"no token"}
    elif $id == $decoder.eos_id then {id:$id, meaning:"true EOS"}
    elif $id == 0 then {id:$id, meaning:"invalid BOS"}
    else {id:$id, piece:$decoder.pieces[$id], bytes:$decoder.piece_bytes[$id]}
      + (if ($decoder.eos_text_alias_ids | index($id)) != null then {meaning:"literal EOS text"} else {} end)
    end;
def examples($decoder):
  map(select(.measure.first_wrong != null))
  | group_by(.measure.first_wrong.index)
  | map(.[0] | .measure.first_wrong as $err
      | {id, slot, facts, stop, offset:$err.index,
         expected:($err.expected|token($decoder)), observed:($err.observed|token($decoder))});
def cohort($decoder):
  {rows:length, exact_through_eos:count(.exact), natural_eos:count(.stop=="eos"),
   cap:count(.stop=="cap"), invalid_bos:count(.stop=="invalid_bos"),
   eos_as_first_error:count(.measure.first_wrong.observed==1),
   expected_eos_as_first_error:count(.measure.first_wrong.expected==1),
   follows_opposite_exactly:count(.follows_opposite_exactly),
   first_wrong_offsets:(map(select(.measure.first_wrong != null))
     | group_by(.measure.first_wrong.index)
     | map({key:(.[0].measure.first_wrong.index|tostring), value:length})|from_entries),
   first_wrong_movement:(group_by(.measure.first_wrong_movement)
     | map({key:.[0].measure.first_wrong_movement,value:length})|from_entries),
   first_wrong_examples:examples($decoder)};
def groups:
  map(select(.cohort!="guard"))
  | group_by(.cohort,.passage,.family)
  | map(if length!=4 or (map([.slot,.facts])|unique|length)!=4 then error("incomplete four-reply group") else
      {cohort:.[0].cohort, passage:.[0].passage, family:.[0].family,
       each_correct_at_distinguishing_offset:all(.[];.distinguishing.correct_through_index),
       exact_through_eos:all(.[];.exact)}
    end);
def idset: map(.id);
def compare($left; $right):
  ($left.rows | groups) as $before_groups | ($right.rows | groups) as $after_groups
  | ([range($left.rows|length) | . as $i | {before:$left.rows[$i], after:$right.rows[$i]}]) as $pairs
  | (([$before_groups,$after_groups]|transpose)
    | map(.[0] as $before | .[1] as $after
        | select($before.exact_through_eos!=$after.exact_through_eos or
           $before.each_correct_at_distinguishing_offset!=$after.each_correct_at_distinguishing_offset)
        | {cohort:$before.cohort, passage:$before.passage, family:$before.family,
           exact_before:$before.exact_through_eos, exact_after:$after.exact_through_eos,
           distinguishing_before:$before.each_correct_at_distinguishing_offset,
           distinguishing_after:$after.each_correct_at_distinguishing_offset})) as $flips
  | ($pairs | map(select(.before.cohort=="guard"))) as $guard
  | {from:$left.arm, to:$right.arm, four_reply_group_flips:$flips,
     factual_row_changes:($pairs|map(select(.before.cohort!="guard"))
       | group_by(.before.cohort)
       | map({key:.[0].before.cohort, value:{
           changed_emission:count(.before.emitted!=.after.emitted),
           repaired_to_exact_ids:(map(select(.before.exact|not)|select(.after.exact)|.after)|idset),
           regressed_from_exact_ids:(map(select(.before.exact)|select(.after.exact|not)|.after)|idset)}})|from_entries),
     guard:{rows:($guard|length), changed_emission:($guard|count(.before.emitted!=.after.emitted)),
       changed_stop:($guard|count(.before.stop!=.after.stop)),
       exact_gained_ids:($guard|map(select(.before.exact|not)|select(.after.exact)|.after)|idset),
       exact_lost_ids:($guard|map(select(.before.exact)|select(.after.exact|not)|.after)|idset)}};

($tokens[0]) as $decoder
| if .schema!="uor-r4.4409-matched-native-grade/1" or [.arms[].arm]!=["frozen","head","pkm"]
     or ([.arms[].rows|length] != [88,88,88]) then error("wrong run grade contract") else . end
| .arms as $arms
| {schema:"uor-r4.4409-ordinary-outcome/1", cap, projection_sha256, truth_sha256,
   tokenizer_sha256:$decoder.tokenizer_sha256, eos_id:$decoder.eos_id, eos_text_alias_ids:$decoder.eos_text_alias_ids,
   examples_spec:"One deterministic row per observed first-error offset and factual cohort. Offsets are zero-based original-ID positions. Individual pieces can contain partial UTF-8; bytes are authoritative.",
   arms:[$arms[] | . as $arm
     | {arm, receipt,
        cohorts:(.rows | group_by(.cohort) | map({key:.[0].cohort,
          value:(if .[0].cohort=="guard" then {rows:length, exact_through_eos:count(.exact),
             natural_eos:count(.stop=="eos"), cap:count(.stop=="cap"), invalid_bos:count(.stop=="invalid_bos")}
            else cohort($decoder) end)}) | from_entries),
        fact_pairs:(.fact_pairs | map(.+{cohort:$arm.rows[.ids[0]].cohort}) | group_by(.cohort)
          | map({key:.[0].cohort,value:{pairs:length, exact_through_eos:count(.both_exact_through_eos),
             each_correct_at_distinguishing_offset:count(.both_discriminating_prefixes),
             original_exact:count(.original_exact), swapped_exact:count(.swapped_exact),
             changed_emission:count(.changed_emission)}})|from_entries),
        four_reply_groups:(.rows|groups|group_by(.cohort)
          |map({key:.[0].cohort,value:{groups:length,exact_through_eos:count(.exact_through_eos),
             each_correct_at_distinguishing_offset:count(.each_correct_at_distinguishing_offset)}})|from_entries)}],
   comparisons:[compare($arms[0];$arms[1]), compare($arms[0];$arms[2]), compare($arms[1];$arms[2])]}
