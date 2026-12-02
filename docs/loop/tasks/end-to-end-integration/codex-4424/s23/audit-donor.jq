# From the unit directory:
# jq -es --slurpfile ncq evidence/baseline/ncq.jsonl --slurpfile wick evidence/baseline/wick.jsonl -f s23/audit-donor.jq evidence/probe/wick.jsonl
def check(ok; why): if ok then . else error(why) end;
def n(f): map(select(f))|length;
# Margins are relative to the recipient's requested side; use shared physical entry indices.
def preferred($r;$obs): $obs.read.margin as $m |
  if $m==0 then null elif $m>0 then $r.value_entries[$r.side] else $r.value_entries[1-$r.side] end;
def transfers:
  check(length==192 and (map(.id)|unique|length)==192; "incomplete probe")
  | INDEX(.id) as $ids
  | map(select(.task=="slot"))
  | group_by([.article,.load,.form,.reversed,.swapped])
  | map(sort_by(.side) | . as $p
    | check(map(.side)==[0,1] and .[0].value_entries==.[1].value_entries and .[0].target_steps==.[1].target_steps;
            "opposite questions require identical source addresses")
    | [ $p[] as $r | $p[1-$r.side] as $donor | $ids[$r.unrelated_donor] as $other
        | check($other.article!=$r.article and $other.cue_step==$r.cue_step and $other.actor_steps==$r.actor_steps
                and $other.target_steps==$r.target_steps; "wrong unrelated donor or landmark")
        | preferred($r;$r.baseline) as $old | preferred($donor;$donor.baseline) as $goal
        | {read_distinct:($old!=null and $goal!=null and $old!=$goal),
           id_distinct:($r.baseline.first_id!=$donor.baseline.first_id),
           suffix_steps:($r.answer_step-$r.suffix_step),
           alternate_suffix_at_different_absolute_step:($r.suffix_step!=$donor.suffix_step),
           native:([$r.native_interventions|to_entries[]|select(.key=="question_suffix_both" or
                    .key=="question_cue_both" or .key=="unrelated_cue_both")
                  | {key:.key,value:{read:(preferred($r;.value)==$goal),first_id:(.value.first_id==$donor.baseline.first_id)}}]
                  | from_entries)} ])
  | add | check(length==96;"expected 96 directed slot questions") | . as $rows
  | map(select(.read_distinct)) as $read | map(select(.id_distinct)) as $id
  | {directed_slot_questions:length,
     comparator:"Compare the patched recipient with its opposite-question donor on the same passage; unrelated patches are graded against this same opposite-question donor.",
     read_denominator_distinct_strict_physical_preferences:($read|length),
     first_id_denominator_distinct_unpatched_proposals:($id|length),
     recipient_suffix_replay_steps:($rows|group_by(.suffix_steps)|map({steps:.[0].suffix_steps,questions:length})),
     alternate_suffix_at_different_absolute_step_among_read_distinct:($read|n(.alternate_suffix_at_different_absolute_step)),
     donor_matches:(["question_suffix_both","question_cue_both","unrelated_cue_both"] | map(. as $k | {key:$k,value:{
          preferred_source:($read|n(.native[$k].read)), first_id:($id|n(.native[$k].first_id))}})|from_entries)};
def scored:
  . as $r | .steps[0].values as $v
  | check(($v|map(.[0]))==$r.value_steps and ($r.side==0 or $r.side==1); "candidate positions or side mismatch")
  | ($r.stop=="eos" and ($r.expected|index($r.text))!=null) as $exact
  | check($r.exact==$exact;"generated completion grade mismatch")
  | {read:($v[$r.side][2]>$v[1-$r.side][2]), complete:$exact};
def assignments($hash):
  check(.[0].checkpoint_sha==$hash and .[-1].event=="complete" and .[-1].active==192;"invalid frozen inference")
  | map(select(.event=="row"))
  | group_by(.task) | map(.[0].task as $task
    | group_by([.article,.load,.form,.reversed,.side])
    | map(sort_by(.swapped) | . as $p
      | check(map(.swapped)==[false,true] and .[0].values[0]==.[1].values[1] and .[0].values[1]==.[1].values[0]
         and .[0].value_steps==.[1].value_steps and .[0].control_ref==.[1].control_ref; "source change must preserve question, order and source addresses")
      | map(scored) | {read:all(.read),complete:all(.complete)})
    | check(length==48;"incorrect number of assignment pairs")
    | {key:$task,value:{pairs:length,both_assigned_sources_preferred:n(.read),both_replies_complete:n(.complete)}})
  | from_entries;
"2770e0d00d5ed5dc7b1f1d1e42e667069941ca4a463abc7025e076b7ffb4b66d" as $w
| check(all(.model_sha==$w);"wrong probe model")
| {wick_slot_question_exchange:(map(.measurement)|transfers),
   question_fixed_values_exchanged:{
     comparator:"Keep article, load, wording, physical order and queried side fixed. Exchange the two stated values and require success on both assignments.",
     ncq:($ncq|assignments("672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e")),wick:($wick|assignments($w))}}
