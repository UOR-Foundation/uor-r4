def different($a;$b):
  [$a|keys[]|select($a[.]!=$b[.])]|length;
def flattened: flatten;
def l1($a;$b):
  [$a|keys[]|($a[.]-$b[.])|if .<0 then -. else . end]|add;
if ($device|length)!=16 or ($features[0]|length)!=32 or ($grades[0]|length)!=96
then error("contrast cardinality mismatch") else
[ $device[] | . as $pair
  | ($features[0][]|select(.pair==$pair.pair_id and .condition=="stop")|.carry) as $stop_feature
  | ($features[0][]|select(.pair==$pair.pair_id and .condition=="continue")|.carry) as $continue_feature
  | {
    pair:$pair.pair_id,
    state_word_differences: (
      [ "before","after" ] | map(. as $phase |
        {key:$phase,value:{
          carry:different(($pair.a.native[$phase].carry|flattened);($pair.b.native[$phase].carry|flattened)),
          shift_hist:different(($pair.a.native[$phase].shift_hist|flattened);($pair.b.native[$phase].shift_hist|flattened)),
          tokens_seen_differ:($pair.a.native[$phase].tokens_seen!=$pair.b.native[$phase].tokens_seen)
        }}) | from_entries
    ),
    feature_word_differences:different($stop_feature;$continue_feature),
    feature_l1:l1($stop_feature;$continue_feature),
    arms:[
      ["native","aligned","exchanged"][] as $arm
      | [$grades[0][]|select(.pair==$pair.pair_id and .arm==$arm)] as $g
      | if ($g|length)!=2 or $g[0].condition!="stop" or $g[1].condition!="continue"
        then error("contrast pair/arm mismatch") else
        {
          arm:$arm,
          stop:$g[0],
          continue:$g[1],
          both_first_correct:($g[0].first_correct and $g[1].first_correct),
          both_exact:($g[0].exact and $g[1].exact),
          continue_minus_stop_advance_margin:(
            if $arm=="native" then null else $g[1].distances.advance_margin-$g[0].distances.advance_margin end
          )
        } end
    ]
  }
] end
