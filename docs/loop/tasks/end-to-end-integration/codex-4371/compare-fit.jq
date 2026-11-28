# Slurp all zero step receipts then all paired step receipts, in any file order.
def require_that($condition; $message): if $condition then . else error($message) end;
def fingerprint: [.model_sha256, .adam_m_sha256, .adam_v_sha256];
def gaps: [.opening[] | .own_score_q15 - .partner_score_q15];
def paired_first: all(.opening[]; .target_id == .emitted_id);
def check_step($input; $i; $previous):
  . as $r |
  require_that(.protocol=="uor-matched-human-train-step/1" and .index==$i+1 and
    .step==3334+$i and .input_model_sha256==$previous and .model_bytes==30270020;
    "wrong step or parent hash") |
  require_that(.labels == .writer_checked_labels and .labels > 0 and .transitions==(.row_lengths|add)-2 and
    .row_lengths == [$input[].sequence_ids] and .labels==([$input[].target_ids_including_eos]|add) and
    .pair==$input[0].pair and .pair==$input[1].pair and .source_components==[$input[].component_sha256] and
    .family==$input[0].normalized_family_sha256 and .family==$input[1].normalized_family_sha256;
    "source identity or exposure mismatch") |
  require_that(.delta_q15==(gaps|add) and .pair_margin_q15==256 and
    .hinge_below_margin==(.delta_q15<256) and .paired_active==(.pair_gain_q15>0 and .delta_q15<256) and
    .pair_gain_q15==(if .arm=="zero" then 0 else 1048576 end); "derivative mismatch") |
  require_that((.opening|length)==2 and (.pair_trace|length)==2 and (.pair_rows|length)==2 and
    all(range(2); . as $s | $r.opening[$s] as $o |
        $o.row==$s and $o.label_index==$input[$s].opening_label_index and
        $o.target_id==$input[$s].first_content_id and $o.target_group==$input[$s].target_group and
        $o.partner_group==$input[1-$s].target_group and $o.emitted_id==$o.physical_writer_id and
        $r.pair_rows[$s]==[$s,$r.step,$o.label_index,$o.target_id,$o.target_group,$o.partner_group,$o.own_score_q15,$o.partner_score_q15] and
        $r.pair_trace[$s]==[1,1,$o.own_score_q15,$o.partner_score_q15,$r.delta_q15,
                             (if $r.paired_active then $r.pair_gain_q15 else 0 end),0,$o.label_index]);
    "opening witness differs");
def check_arm($roster):
  sort_by(.index) | . as $rows |
  require_that(length==89 and (map(.pair)|unique|length)==89; "wrong pair count") |
  reduce range(89) as $i ({previous:$parent,labels:0,transitions:0};
    . as $state |
    ($rows[$i] | check_step($roster[2*$i:2*$i+2]; $i; $state.previous)) as $r |
    {previous:$r.model_sha256, labels:(.labels+$r.labels),transitions:(.transitions+$r.transitions)} |
    require_that(.labels==$r.supervised_labels and .transitions==$r.causal_transitions; "cumulative exposure mismatch")) |
  require_that(.labels==5900 and .transitions==177717; "incomplete fit") | $rows;
def summary:
  {endpoint:.[-1].model_sha256,bytes:.[-1].model_bytes,updates:length,
   labels:.[-1].supervised_labels,transitions:.[-1].causal_transitions,
   eligible_pairs:map(select(.hinge_below_margin))|length,
   applied_pairs:map(select(.paired_active))|length,
   already_satisfied_both_first_wrong:map(select(.hinge_below_margin==false and all(.opening[]; .emitted_id!=.target_id)))|length,
   preupdate_both_first:map(select(paired_first))|length};
require_that(length==178 and all(.[]; .arm=="zero" or .arm=="paired"); "incomplete arms") |
(map(select(.arm=="zero"))|check_arm($roster)) as $z |
(map(select(.arm=="paired"))|check_arm($roster)) as $p |
([$p[]|select(.paired_active)|.index]|first) as $first_active |
require_that(all(range(($first_active//90)-1); . as $i |
   ($z[$i]|fingerprint)==($p[$i]|fingerprint) and $z[$i].gradient_i64le_sha256==$p[$i].gradient_i64le_sha256);
   "difference before first active derivative") |
{protocol:"uor-matched-human-fit-audit/1", zero:($z|summary),paired:($p|summary),
 first_active_update:$first_active,
 first_different_model_update:([range(89)|. as $i|select($p[$i].model_sha256!=$z[$i].model_sha256)|.+1]|first),
 first_different_optimizer_or_model_update:([range(89)|. as $i|select(($p[$i]|fingerprint)!=($z[$i]|fingerprint))|.+1]|first)}
