# Grade source-start choices after inference. A known token ID cannot stand in
# for an original position; the eligible occurrence list comes from frozen input.
def check(condition; reason): if condition then . else error(reason) end;
def digest: type=="string" and test("^[0-9a-f]{64}$");
def distinct_keys(field): (map(field)|length)==(map(field)|unique|length);
def pairs_won: map(select(.correct==[true,true]))|length;
def wrong_assignment: map(select(.swapped==[true,true]))|length;

def validate_pick($input; $gold):
  . as $p
  | check(.case_id==$input.case_id and .case_id==$gold.case_id and
          .prefix_u16le_sha256==$gold.prefix_u16le_sha256 and .prefix_u16le_sha256==$input.prefix_u16le_sha256 and
          .query_prefix_index==(($input.prefix|length)-1) and
          .candidate_count==($input.candidates|length); "prompt or candidate list mismatch")
  | check((.model_sha256|digest) and (.read_sha256|digest); "invalid artifact identity")
  | check($gold.source.copy_tokens.start < $gold.source.copy_tokens.end and
          $input.prefix[$gold.source.copy_tokens.start]==$gold.source.first_id and
          any($input.candidates[]; .absolute==$gold.source.copy_tokens.start and .id==$gold.source.first_id);
          "graded source is outside original candidates")
  | if .selected.kind=="source" then
      .pick as $pick | check(($pick|type)=="number" and ($pick|floor)==$pick and
                            $pick>=1 and $pick<=($input.candidates|length); "invalid pick ordinal")
      | $input.candidates[$pick-1] as $site
      | check($site.absolute==.selected.prefix_index and $site.role==.selected.role and
              $site.id==.selected.token_id and $input.prefix[$site.absolute]==$site.id; "source identity mismatch")
    else
      check(.selected.kind=="no_candidate" and .pick==0 and .candidate_count==0;
            "unqualified abstention in positive-only read")
    end;

check(($pairs|length)>0 and ($pairs|distinct_keys(.pair_id)) and
      all($pairs[]; .accepted==true and (.case_ids|length)==2 and .case_ids[0]<.case_ids[1]);
      "missing or duplicate accepted positive pair")
| check(($inputs|distinct_keys(.case_id)) and ($truth|distinct_keys(.case_id)); "duplicate source row")
| ($inputs|INDEX(.case_id)) as $x | ($truth|INDEX(.case_id)) as $y
| ([$pairs[].case_ids[]]|unique) as $wanted
| check(([$pred[].arm]|unique)==["aligned","exchanged","frozen"] and
        ([$pred[].model_sha256]|unique|length)==1; "arm or frozen model mismatch")
| [($pred|group_by(.arm))[] as $arm
   | check(($arm|map(.case_id)|sort)==$wanted and ([$arm[].read_sha256]|unique|length)==1;
           "incomplete, duplicate, unexpected or mixed-head prediction")
   | [$arm[] | .case_id as $id | validate_pick($x[$id];$y[$id])] as $verified
   | ($verified|INDEX(.case_id)) as $z
   | [ $pairs[] | . as $p | .case_ids as [$a,$b]
       | check(.component==$x[$a].component and .component==$x[$b].component and
               .passage_sha256==$x[$a].passage_sha256 and .passage_sha256==$x[$b].passage_sha256 and
               $y[$a].source.copy_tokens.start!=$y[$b].source.copy_tokens.start;
               "pair is not a same-component, same-passage distinct-source intervention")
       | {pair_id,component,passage_sha256,
          same_opening_id:($y[$a].source.first_id==$y[$b].source.first_id),
          correct:[($z[$a].selected.prefix_index==$y[$a].source.copy_tokens.start),
                   ($z[$b].selected.prefix_index==$y[$b].source.copy_tokens.start)],
          swapped:[($z[$a].selected.prefix_index==$y[$b].source.copy_tokens.start),
                   ($z[$b].selected.prefix_index==$y[$a].source.copy_tokens.start)],
          different_addresses:($z[$a].selected.prefix_index!=$z[$b].selected.prefix_index)} ] as $r
   | {arm:$arm[0].arm,model_sha256:$arm[0].model_sha256,read_sha256:$arm[0].read_sha256,
      unique_questions:($verified|length),
      correct_original_start:([$verified[]|select(.selected.prefix_index==$y[.case_id].source.copy_tokens.start)]|length),
      right_id_wrong_address:([$verified[]|select(.selected.token_id==$y[.case_id].source.first_id and
                                                  .selected.prefix_index!=$y[.case_id].source.copy_tokens.start)]|length),
      pairs:($r|length),both_own:($r|pairs_won),both_partner:($r|wrong_assignment),
      pairs_changing_address:([$r[]|select(.different_addresses)]|length),
      same_first_id_pairs:([$r[]|select(.same_opening_id)]|length),
      both_own_same_first_id:([$r[]|select(.same_opening_id)]|pairs_won),
      components:($r|group_by(.component)|map({component:.[0].component,pairs:length,
                    passages:(map(.passage_sha256)|unique|length),both_own:pairs_won,both_partner:wrong_assignment}))}
  ]
