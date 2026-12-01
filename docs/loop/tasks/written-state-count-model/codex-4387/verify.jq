# jq -en --slurpfile tape TAPE --slurpfile orig ORIGINAL --slurpfile shards COMPLETE -f verify.jq
def need($p;$message): if $p then . else error($message) end;
def four: [.prefix_tokens_sha256,.prefix_mask_sha256,.packed_window_tokens_sha256,.packed_window_mask_sha256];
$tape[0] as $t | $orig[0] as $o | $shards[0] as $s |
[0,1,2,4,8,16,24,32,64] as $orders |
need(($t.stages|length)==3 and ($o.stages|length)==3 and $s.orders==$orders;"stage or suffix order mismatch") |
[range(3) as $i | $t.stages[$i] as $a | $o.stages[$i] as $b |
  need([$a.stage,$a.steps,$a.planned_dialogues,$a.census.input_positions,$a.census.supervised_targets,$a.census.supervised_eos_targets,$a.census.weighted_target_units] ==
       [$b.stage,$b.steps_in_stage,$b.dialogues_in_stage,$b.tokens_seen,$b.supervised_targets,$b.eos_targets,$b.nominal_weighted_target_count];"original stage mismatch") |
  need(($a.lanes|length)==192 and ($b.lanes|length)==192;"missing lanes") |
  [range(192) as $l | $a.lanes[$l] as $x | $b.lanes[$l] as $y |
    need($x.lane==$l and $y.lane==$l and ($x|four)==($y|four) and ($x|four|all(.[];type=="string" and test("^[0-9a-f]{64}$")));"ordered IDs or mask mismatch") | 1] as $lanes |
  {stage:$a.stage,lanes:($lanes|add),dialogues:$a.planned_dialogues,steps:$a.steps,input_positions:$a.census.input_positions,targets:$a.census.supervised_targets,eos_targets:$a.census.supervised_eos_targets,weighted_target_units:$a.census.weighted_target_units,
   eligible:[$orders[] as $k|$a.census.eligible_by_context_len[$k|tostring]]}] as $stages |
[range(9) as $k | [$stages[]|.eligible[$k]]|add] as $mass |
need($mass==$s.eligible and $mass[0]==231237104 and $mass[1]==$mass[0];"exposure vs shard mass") |
[range(9) as $k|$mass[$k]*(11+2*$orders[$k])]|add as $bound |
{stages:$stages,orders:$orders,eligible:$mass,shards:$s.shards,actual_shard_bytes:($s.physical_rows_including_masked_prefixes*4),
 original_source_verified_lanes:576,ordered_token_and_mask_digest_comparisons:2304,intermediate_bound_per_level:$bound,three_simultaneous_levels_bound:(3*$bound),
 full_input_tape_sha256:$s.tape_sha256,inventory_sha256:$s.inventory_sha256}
