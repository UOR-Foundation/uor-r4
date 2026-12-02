def require($okay; $error): if $okay then . else error($error) end;
def cleaned_advance:
  .job_advance.event |= if . == null then . else del(.next_lookup,.next_exhaustion) end;

$advance[0] as $a | $persistent[0] as $p |
require(($a | map(.id)) == ($p | map(.id)) and ($a | map(.id)) == ($packet[0].rows | map(.id)); "row identity") |
reduce range(0; $a|length) as $i (
  {job:0,present:0,now:0,armed:0,released:0,next_lookup:0,next_exhaustion:0};
  $a[$i] as $base | $p[$i] as $candidate |
  $base.id as $id | $ending[0][$id] as $label |
  $packet[0].rows[$i].prompt as $prompt |
  require([$label] | inside(["job","present","now"]); "missing ending on \($id)") |
  .[$label] += 1 |
  require(all($base.baseline.passes[]; .job_copy == null); "advance has copy on \($id)") |
  if $label != "job" then
    require($base == $candidate; "non-job drift on \($id)")
  else
    reduce range(0; $candidate.baseline.passes|length) as $j (.;
      $base.baseline.passes[$j] as $bp | $candidate.baseline.passes[$j] as $cp |
      $cp.job_copy as $copy |
      require(($copy != null) == ($cp.job_advance.event.status == "advanced"); "copy/guard parity on \($id), pass \($j)") |

      if $copy == null then .
      else
        $copy.arm_index as $arm |
        $copy.release.index as $release |
        require($arm == $cp.job_advance.event.index and $copy.first_source == 11 and
          $copy.period_source == $copy.release.source and $copy.release.token == 16 and
          $prompt[$copy.period_source] == 16 and
          ($prompt[$copy.first_source:$copy.period_source] | index(16)) == null and
          ($cp.steps[0:$arm+1] == $bp.steps[0:$arm+1]) and
          ($cp | cleaned_advance | .job_advance) == ($bp | cleaned_advance | .job_advance);
          "guard or release mismatch on \($id), pass \($j)") |
        require($release == $arm + $copy.period_source - $copy.first_source - 1 and
          ($copy.reads | length) == $release - $arm + 1 and
          all($copy.reads[]; . as $read |
            $cp.steps[$read.index] as $step |
            $read.source == $copy.first_source + ($read.index - $arm) + 1 and
            $read.token == $prompt[$read.source] and $read.token != 1 and
            $step.index == $read.index and $step.source == $read.source and
            $step.incoming_cursor == $read.source - 1 and $step.lookup_cursor == $read.source - 1 and
            $step.attempt_source == $read.source and $step.emitted == $read.token and
            $step.entry == $read.entry and
            (if $read.index == $arm then $step.kind == 7 and $step.action == "job_value_advance"
             else $step.kind == 8 and $step.action == "job_value_copy" end));
          "physical copy mismatch on \($id), pass \($j)") |
        require(($copy.next_lookup == $cp.steps[$release+1]) and
          (($copy.next_lookup // $copy.next_exhaustion).index == $release + 1) and
          (($copy.next_lookup // $copy.next_exhaustion).incoming_cursor == $copy.period_source) and
          ($copy.next_lookup == null or $copy.next_lookup.action != "job_value_copy") and
          all($cp.steps[$release+1:][]; .action != "job_value_copy");
          "post-release native lookup mismatch on \($id), pass \($j)") |
        .armed += 1 | .released += 1 |
        if $copy.next_lookup == null then .next_exhaustion += 1 else .next_lookup += 1 end
      end)
  end)
| require(.job > 0 and .present > 0 and .now > 0 and .armed > 0; "vacuous calibration")
