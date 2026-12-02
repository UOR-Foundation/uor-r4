def require($test; $msg): if $test then . else error($msg) end;
def candidate_fields: del(.rank, .slot, .original_slot);
def lookup_fields: del(.rank, .original_slot) + {status:
  (if .right < 2 then "below_threshold" elif .token == null then "unreadable" else "qualified" end)};
def normalized:
  map(.baseline.passes[] |= (
    .form_order.event as $e
    | if $e.touched then
        ($e.rows | map(select(.swapped)) | .[0]) as $s
        | .job_carry.decisions[0].lookup.rows[] |= (
            if .stage == "answer" and .form == 1223 and
               [.tier, .history, .tail, .empty] == [$s.tier, $s.history, $s.tail, $s.empty]
            then .entries = ($s.prior | map(lookup_fields))
            else . end)
      else . end
    | del(.form_order)));

($native[0]) as $n
| ($reversed[0]) as $r
| require(($n | length) == ($r | length); "row count drift")
| require(($n|normalized) == ($r|normalized); "mutation outside the actually swapped answer entries")
| [
  range($n|length) as $i
  | require($n[$i].id == $r[$i].id; "row identity drift")
  | range($n[$i].baseline.passes|length) as $p
  | $n[$i].baseline.passes[$p] as $np
  | $r[$i].baseline.passes[$p] as $rp
  | $np.form_order.event as $a
  | $rp.form_order.event as $b
  | require($np.form_order.mode == "native" and $rp.form_order.mode == "reversed"; "mode drift")
  | require(($a == null) == ($b == null); "target boundary drift")
  | if $b == null then {target:false, swapped:false, retry:$rp.empty_read}
    else
      require($a.decision == $b.decision and $a.touched == false; "native target drift")
      | require($b.decision.index == ($rp.job_carry.anchor_index+1)
                and $rp.job_carry.anchor_index == $rp.home_span.release_index
                and $rp.steps[$rp.job_carry.anchor_index].emitted == 2997
                and $rp.steps[$rp.home_span.period_index].emitted == 16; "invalid carry boundary")
      | require($b.emitted_token == $rp.steps[$b.decision.index].emitted
                and $b.emitted_source == $rp.steps[$b.decision.index].source; "emission mismatch")
      | require(($a.rows | length) == ($b.rows | length); "attempt count drift")
      | require(($b.rows | map(select(.swapped)) | length) == (if $b.touched then 1 else 0 end);
                "multiple swaps or invalid touched flag")
      | reduce range($b.rows|length) as $row (.;
          $a.rows[$row] as $ar | $b.rows[$row] as $br
          | require(($ar|del(.effective,.swapped)) == ($br|del(.effective,.swapped)); "original candidate drift")
          | require($ar.prior == $ar.effective; "native row drift")
          | if $br.swapped then
              $br.pair as [$pointer, $literal]
              | require($pointer != null and $literal != null and $pointer != $literal; "bad pair")
              | require(($br.prior | map(select(.slot==$pointer))[0].entry) == [2,7,0,0,0]
                        and ($br.prior | map(select(.slot==$literal))[0].entry) == [1,0,0,0,1541];
                        "wrong entries swapped")
              | require(($br.effective|length) == ($br.prior|length); "entry count drift")
              | reduce $br.effective[] as $slot (.;
                  (if $slot.slot == $pointer then $literal elif $slot.slot == $literal then $pointer else $slot.slot end) as $expected
                  | require($slot.original_slot == $expected and
                            ($slot|candidate_fields) == ($br.prior|map(select(.slot == $expected))[0]|candidate_fields);
                            "entry evidence failed to travel with slot")
                  | require(($slot.slot == $pointer or $slot.slot == $literal) or
                            $slot == ($br.prior|map(select(.slot == $expected))[0]); "bystander changed"))
              | require(any($rp.job_carry.decisions[0].lookup.rows[];
                            .stage == "answer" and .form == 1223 and
                            [.tier,.history,.tail,.empty] == [$br.tier,$br.history,$br.tail,$br.empty] and
                            .entries == ($br.effective|map(lookup_fields))); "physical substitution missed real selector")
            else
              require($br.prior == $br.effective; "nonintervened row drift")
            end)
      | require($a.outcome == $b.outcome and ($a.winner|del(.slot)) == ($b.winner|del(.slot)); "historical ranker changed its natural winner")
      | require($b.winner == null or (
                  $b.winner as $w
                  | $b.rows[$w.row].effective | any(.slot == $w.slot and .original_slot == $w.original_slot and .entry == $w.entry));
                "winner lacks effective candidate")
      | {target:true, swapped:$b.touched, retry:$rp.empty_read,
         different_candidate_ids:(any($b.rows[] | select(.swapped);
            . as $s | [.prior[] | select(.slot == $s.pair[0] or .slot == $s.pair[1]) | .token] | unique | length == 2))}
    end
] as $passes
| require(any($passes[]; .swapped and .retry) and any($passes[]; .swapped and (.retry|not)); "historical controls lack swaps in one pass family")
| {rows:($n|length), passes:($passes|length),
   targeted:([$passes[]|select(.target)]|length),
   swapped:([$passes[]|select(.swapped)]|length),
   retry_swaps:([$passes[]|select(.retry and .swapped)]|length),
   different_id_swaps:([$passes[]|select(.swapped and .different_candidate_ids)]|length)}
