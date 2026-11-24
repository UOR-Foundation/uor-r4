def require($ok; $why): if $ok then . else error($why) end;
def index_by_id($packet): $packet[0].rows | INDEX(.id);
def span($source): [$source.start,$source.period];
def addresses($source): [range($source.start;$source.period+1)];
def opener($role): if $role=="job" then [2997,1541,435] else [617,2097,315] end;
def verified_sentence($row):
    . as $unit
    | ($row.sources[["job","home","third"][.sentence-1]]) as $src
    | (.output[0]) as $begin
    | (.output[1]) as $end
    | .source==$src and .value==$src.value and .role==$src.role
      and .ids==(opener(.role)+$src.ids+[16,1])
      and $row.expected[$begin:$end]==.ids[:-1]
      and $row.copy[$begin:$end]==([null,null,null]+addresses($src))
      and $row.prompt[$src.start:($src.period+1)]==($src.ids+[16])
      and $src.start >= $row.user_ranges[1][0] and $src.period < $row.user_ranges[1][1]
      and $src.turn==2 and $src.punctuation=="." and $src.punctuation_token==16;
def pair_prefix:
    ([.prompt|to_entries[]|select(.value==2997)|.key][0]) as $decoy
    |
    {first_prompt,first_reply,first_stop,sources,context,question,common_instruction,
        source_tape:.prompt[:($decoy+2)], first_period,home_period,
        copy:.copy[:(.home_period+1)],expected:.expected[:(.home_period+1)]};

(index_by_id($b)) as $blind
| (index_by_id($s)) as $span
| (index_by_id($r)) as $roles
| (index_by_id($c)) as $copy
| (index_by_id($w)) as $wrong
| (index_by_id($e)) as $early
| (index_by_id($f)) as $first
| (index_by_id($p)) as $pending
| (index_by_id($x)) as $swapped
| (index_by_id($v)) as $rival
| (index_by_id($o)) as $opener_ref
| ($m[0] | INDEX(.id)) as $manifest
| .rows as $ref
| [$ref[]|select(.reached)|.id]|sort as $reached
| $ref
| require(length==64 and (map(.id)|unique|length)==64 and
    all([$blind,$span,$roles,$copy,$wrong,$first,$pending,$swapped,$rival,$opener_ref][]; keys==$reached) and
    ($manifest|keys)==($early|keys) and ($manifest|keys)==($ref|map(.id)|sort);
    "planned/reached packet IDs disagree")
| require(all(.[]; . as $row | $manifest[.id] as $plan | $early[.id] as $gold |
    .pending==$plan.pending and .pair==$plan.pair and .context==$plan.context and
    .question==$plan.question and .instruction==$plan.instruction and .decoy==$plan.decoy and
    $plan.turns==["Hello.",(.context+" "+.instruction+" "+.question)] and
    .expected==$gold.expected and .expected_text==$gold.expected_text and
    ([.first_period,.home_period,.third_period]|map(select(.!=null)))==$gold.periods);
    "planned canonical references differ")
| require(all(.[]; . as $row |
    if .reached then
        $rival[.id].decoy_opener_index as $d | $opener_ref[.id] as $location |
        .stock_exit==0 and .stock_stop!=null and .stock_reply!=null and
        .first_stop=="eos" and .first_reply[-1]==1 and
        .prompt[:((.first_prompt|length)+(.first_reply|length))]==(.first_prompt+.first_reply) and
        $blind[.id].prompt==.prompt and $roles[.id].role=="job" and $copy[.id].copy==.copy and
        $span[.id]=={id,job:span(.sources.job),home:span(.sources.home)} and
        $wrong[.id]=={id,job:span(.sources.home),home:span(.sources.job)} and
        .sources.third==.sources.job and .sources.job.period<.sources.home.start and
        $first[.id].pending=="home" and $pending[.id].pending==.pending and
        $swapped[.id].pending==(if .pending=="stop" then "job" else "stop" end) and
        $rival[.id]=={id,decoy_opener_index:$d} and
        $location=={id,decoy_opener_index:$d,decoy_successor_index:($d+1),
            decoy_successor_token_id:.prompt[$d+1],assistant_opener_index:(.prompt|length),
            assistant_successor_index:((.prompt|length)+1),assistant_successor_token_id:.expected[1]} and
        $d>.sources.home.period and $d>=.user_ranges[1][0] and $d+1<.user_ranges[1][1] and
        .prompt[$d:$d+2]==[2997,1589] and ([.prompt[]|select(.==2997)]|length)==1 and
        .expected[:2]==[2997,1541] and
        .expected[-1]==1 and ([.expected[]|select(.==1)]|length)==1 and
        .copy[-1]==null and (.copy|length)==(.expected|length) and
        all(.expected_units[]; verified_sentence($row)) and
        ([.expected_units[]|.output[1]-1]==([.first_period,.home_period,.third_period]|map(select(.!=null)))) and
        (if .pending=="stop" then
            .item_count==2 and .expected[.home_period+1:]==[1]
         else
            .item_count==3 and .expected[.home_period+1:.home_period+4]==opener("job") and
            .expected[.home_period+1:-1]==.expected[:.first_period+1]
         end)
    else $blind[.id]==null and .copy==null and .stock_reply==null and .stock_stop==null and
        .sources=={job:null,home:null,third:null} 
    end);
    "stock history, expected EOS, source address, or action sidecar mismatch")
| group_by(.pair)
| require(length==32 and all(.[]; length==2 and (map(.pending)|sort)==["job","stop"] and
     (map(.conditions.order)|unique)==[0] and
     (map({first_prompt,first_reply,first_stop,context,question,common_instruction})|unique|length)==1 and
     (if all(.[];.reached) then (map(pair_prefix)|unique|length)==1 else true end));
     "matched pair context or physical prefix differs")
| {pairs:length,attempts:(map(length)|add),reached:($reached|length),
   reached_pairs:([.[]|select(all(.[];.reached))]|length),
   distinct_job_home_pairs:([.[][]|.context]|unique|length),
   families:([.[][]|.conditions.family]|unique),
   distinct_mid_turn_user_openers:($rival|length),
   decoy_successor_ids:([$opener_ref[].decoy_successor_token_id]|unique)}
