def tape($prompt; $steps; $address):
    if $address < ($prompt | length) then $prompt[$address]
    else $steps[$address - ($prompt | length)].emitted end;

def check_selected($pass; $i; $cursor; $provenance; $prompt; $ceiling):
    $pass.job_successor_receipt as $receipt |
    $pass.steps[$i] as $step |
    $receipt.connector_lookup as $connector |
    $pass.steps[$i+1] as $next |
    ($cursor + 1) as $source |
    ($source + 1) as $ahead |
    tape($prompt; $pass.steps; $ahead) as $physical |
    $receipt.status == "selected"
    and $receipt.index == $i and $receipt.form == 1223
    and $receipt.source == $source and $receipt.lookup_cursor == $cursor
    and $receipt.incoming_cursor == ($prompt | length)
    and $receipt.token == 1541 and $receipt.operator == "Entry::Next"
    and $receipt.entry == [3,0,0,0,0] and $receipt.address_provenance == $provenance
    and $receipt.read_ceiling == $ceiling
    and $receipt.source_successor_index == $ahead and $receipt.source_successor_token == $physical
    and $step.action == "job_successor_next" and $step.raw[0] == 12 and $step.raw[2] == 1223
    and $step.raw[14] == ($prompt | length)
    and $step.source == $source and $step.emitted == 1541
    and $step.raw[16:21] == $receipt.entry and $step.raw[21:23] == [$source,1541]
    and tape($prompt; $pass.steps; $source) == 1541
    and $connector.index == $i + 1
    and $connector.incoming_cursor == $source and $connector.lookup_cursor == $source
    and $connector.native_ceiling == ($prompt | length)
    and $connector.candidate_address == $ahead and $connector.candidate_token == $physical
    and (if $ahead < $connector.native_ceiling
         then $connector.native_next.source == $ahead and $connector.native_next.token == $physical
         else $connector.native_next == null end)
    and (if $next == null then
          $connector.raw == null and $connector.proposal_raw == null and $connector.emitted == null
          and $connector.source == null and $connector.outgoing_cursor == null
          and $connector.terminal == "exhausted" and $pass.terminal == "exhausted"
          and $pass.exhaustion.index == $connector.index
          and $pass.exhaustion.incoming_cursor == $source and $pass.exhaustion.lookup_cursor == $source
         else
          $connector.raw == $next.raw and $connector.proposal_raw == $next.proposal_raw
          and $connector.emitted == $next.emitted and $connector.source == $next.source
          and $connector.outgoing_cursor == $next.source
         end)
    and ([$pass.steps[] | select(.action == "job_successor_next")] | length) == 1;

($blind[0].rows | INDEX(.id)) as $prompts |
($spans[0].rows | INDEX(.id)) as $intervals |
($rival[0].rows | INDEX(.id)) as $rivals |
($baseline[0].rows | INDEX(.id)) as $previous |
($wrong[0].rows | INDEX(.id)) as $controls |
[$authenticated[0].rows[] |
    . as $a | $previous[.id].passes[0] as $p | $controls[.id].passes[0] as $w |
    $a.passes[0] as $s |
    select($p.job_opener_receipt.status == "selected") |
    $prompts[.id].prompt as $prompt |
    $intervals[.id] as $span |
    $rivals[.id].rival_your_index as $r |
    ($prompt | length) as $assistant |
    ($p.job_opener_receipt.index + 1) as $i |
    $p.job_opener_receipt.read_ceiling as $ceiling |
    {
        id: .id,
        index: $i,
        authentic: ($s.job_successor_receipt.connector_lookup | {candidate_token,emitted,source,terminal}),
        wrong: ($w.job_successor_receipt.connector_lookup | {candidate_token,emitted,source,terminal}),
        good: (
            $prompt[$r:$r+2] == [2997,1541] and $prompt[$r+2] != 435
            and $s.steps[:$i] == $p.steps[:$i] and $w.steps[:$i] == $p.steps[:$i]
            and $s.steps[$i-2].source == $span.home[1] and $s.steps[$i-2].emitted == 16
            and $s.steps[$i-1].action == "job_opener_next" and $s.steps[$i-1].source == $assistant
            and $s.job_opener_receipt == $p.job_opener_receipt and $w.job_opener_receipt == $p.job_opener_receipt
            and $s.steps[$i].proposal_raw == $w.steps[$i].proposal_raw
            and $s.steps[$i].proposal_raw == [range(23) | 4294967295]
            and $s.job_successor_receipt.source_successor_token == 435
            and $w.job_successor_receipt.source_successor_token == $prompt[$r+2]
            and check_selected($s; $i; $assistant; "verified_current_assistant_cursor"; $prompt; $ceiling)
            and check_selected($w; $i; $r; "supplied_current_user_cursor"; $prompt; $ceiling)
        )
    }] as $cases |
if ($cases | length) == 32 and all($cases[]; .good)
then {
    boundaries: ($cases | length),
    authenticated_connectors: ($cases | group_by(.authentic) | map({observation: .[0].authentic, count: length})),
    wrong_address_connectors: ($cases | group_by(.wrong) | map({observation: .[0].wrong, count: length})),
    cases: $cases
}
else error("finite successor source, prefix or connector check failed: " + ([$cases[] | select(.good|not)|.id] | join(", ")))
end
