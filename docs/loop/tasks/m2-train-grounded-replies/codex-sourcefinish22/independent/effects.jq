def n(filter): map(select(filter))|length;
def paired_counts:
  {rows:length,
   repaired:n(.current.exact and (.frozen.exact|not)),
   regressed:n(.frozen.exact and (.current.exact|not)),
   both_exact:n(.frozen.exact and .current.exact),
   unchanged_first_error:n(.frozen.wrong!=null and .current.wrong==.frozen.wrong),
   moved_later:n(.frozen.wrong!=null and .current.wrong!=null and .current.wrong.offset>.frozen.wrong.offset),
   moved_earlier:n(.frozen.wrong!=null and .current.wrong!=null and .current.wrong.offset<.frozen.wrong.offset),
   different_id_at_same_error:n(.frozen.wrong!=null and .current.wrong!=null and
     .current.wrong.offset==.frozen.wrong.offset and .current.wrong.actual!=.frozen.wrong.actual),
   repair_locations:([.[]|select(.current.exact and (.frozen.exact|not))|.frozen.wrong]|
     group_by([.offset,.expected,.actual])|map(.[0]+{rows:length})),
   conditional_suffix_rows:n(.current.actual_target!=null),
   conditional_suffix_exact:n(.current.actual_target!=null and .current.terminal=="eos" and
     .current.reply[.current.actual_target:]==.reference_suffix),
   conditional_suffix_exact_with_wrong_prefix:n(.current.actual_target!=null and
     (.current.prefix_exact|not) and .current.terminal=="eos" and
     .current.reply[.current.actual_target:]==.reference_suffix),
   parsed_true_copy_binding:n(.binding_expected and .current.experiment.plan.copy.negated==true),
   selected_true_binding_stop:n(.binding_expected and .current.experiment.status=="bound_copy_negator_stop" and
     .current.winner.token==1),
   resolved_requested:n(.fourth_role!=null and .current.experiment.selected.role==.fourth_role),
   handoff_requested:n(.fourth_role!=null and .current.experiment.effective.role==.fourth_role and
     .current.experiment.entry_handoff!=null and
     .current.experiment.entry_handoff==.current.experiment.effective.first_source),
   requested_opener_mismatch:n(.fourth_role!=null and .current.experiment.effective.role==.fourth_role and
     .current.experiment.status=="opener_mismatch"),
   deferred_on_requested_source:n(.fourth_role!=null and .current.deferred_eos and .current.actual_role==.fourth_role),
   default_on_requested_source:n(.fourth_role!=null and .current.copy_eos and .current.actual_role==.fourth_role and
     (.current.deferred_eos|not)),
   deferred_where_frozen_already_had_same_reply:n(.current.deferred_eos and .current.reply==.frozen.reply)};

def experiment($arm): .[$arm].passes[-1].experiment;
def pass($arm): .[$arm].passes[-1];
def controls:
  {rows:length,
   eligible:n((experiment("source-finish").plan.order)=="copy_then_finish"),
   matched_plan:n((experiment("source-finish").plan)==(experiment("wrong-address").plan) and
                  (experiment("source-finish").plan)==(experiment("early-finish").plan)),
   wrong_address_inverted:n((experiment("source-finish").selected)!=null and
     (experiment("wrong-address").effective)!=null and
     (experiment("wrong-address").selected)==(experiment("source-finish").selected) and
     (experiment("wrong-address").effective)!=(experiment("source-finish").selected)),
   wrongly_swapped_opener_mismatch:n((experiment("source-finish").plan.order)=="copy_then_finish" and
     (experiment("wrong-address").status)=="opener_mismatch"),
   wrongly_swapped_physically_released:n((experiment("source-finish").plan.order)=="copy_then_finish" and
     (experiment("wrong-address").release)!=null),
   early_uses_stop_row:n((experiment("source-finish").plan.order)=="copy_then_finish" and
     (experiment("early-finish").status)=="finish_at_restore" and
     (pass("early-finish").winner|[.form,.token])==[1223,1] and
     (experiment("early-finish").finish_queued_at)==null),
   early_preserves_selected_source:n((experiment("source-finish").plan.order)=="copy_then_finish" and
     (experiment("early-finish").selected)==(experiment("source-finish").selected)),
   early_defeats_earned_eos:n(pass("source-finish").deferred_eos and (pass("early-finish").winner.token)==1 and
     (pass("early-finish").reply)!=(pass("source-finish").reply))};

($refs[0]|INDEX(.id)) as $gold |
($annotations[0]|INDEX(.id)) as $ann |
([.[]|select(.arm=="bound-negator")]|INDEX(.id)) as $baseline |
(map(. as $r | $gold[$r.id] as $g |
  {arm,stratum,order,wording,ending,id,fourth_role,current:.passes[-1],frozen:$baseline[$r.id].passes[-1],
   binding_expected:$ann[$r.id].negator_governs_copy,
   reference_suffix:$g.gold[($g.prefix|length):]}) |
 group_by([.arm,.stratum]) | map(. as $rows | {arm:.[0].arm,stratum:.[0].stratum}+paired_counts+
   {orders:($rows|group_by(.order)|map({order:.[0].order}+paired_counts)),
    cells:($rows|group_by([.order,.wording])|map((.[0]|{order,wording})+paired_counts))})) as $paired |
{comparisons:$paired,
 controls:(group_by(.id)|map(INDEX(.arm))|group_by(.["source-finish"].stratum)|
   map(. as $rows | {stratum:.[0]["source-finish"].stratum}+controls+
     {by_order:($rows|group_by(.["source-finish"].order)|map({order:.[0]["source-finish"].order}+controls)),
      cells:($rows|group_by([.["source-finish"].order,.["source-finish"].wording])|
        map((.[0]["source-finish"]|{order,wording})+controls))}))}
