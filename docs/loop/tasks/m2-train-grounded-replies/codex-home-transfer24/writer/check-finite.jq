def indexed: INDEX(.rows[];.id);
def r: .passes[0].fourth_home_transfer_receipt;
def copy_steps($row; $entry; $span):
  $row.passes[0].steps[$entry:($entry + $span[1] - $span[0] + 1)];
def exact($reference): .reply == $reference.expected_full and .terminal == "eos";
($reference[0] | indexed) as $ref
| ($spans[0] | indexed) as $spans
| ($native[0] | indexed) as $native
| ($entry[0] | indexed) as $entry
| ($eos[0] | indexed) as $eos
| ($both[0] | indexed) as $both
| ($decoy[0] | indexed) as $decoy
| [$ref | keys[] as $id
  | $ref[$id] as $want
  | $native[$id] as $n | $entry[$id] as $c | $eos[$id] as $e
  | $both[$id] as $b | $decoy[$id] as $d
  | ($b|r) as $br
  | $br.entry_index as $at
  | $spans[$id].job as $job | $spans[$id].home as $home
  | ($home[1] - $home[0] + $at) as $period
  | ($want.expected_text | contains(" black fern dale.")) as $black
  | {
      id:$id, black:$black, fourth_entry:$at, fourth_period:$period, selected_job_period:($d|r|.selected_period_index),
      prior_steps_unchanged: all([$c,$e,$b,$d][]; .passes[0].steps[0:$at] == $n.passes[0].steps[0:$at]),
      native_black_partial: (if $black then ($n|r|.status) == "wrong_period" and
        ($n|r|.first_wrong_token) == ($at + 1) and ($n|r|.period_index) == ($at + 1)
        and ($n|r|.terminal_step.emitted_token) == 1 else ($n|r|.status) == "verified_period" and ($n|r|.terminal_step.emitted_token) == 2997 end),
      native_token_alignment: ($n|r|.token_aligned_through_period),
      native_physical: ($n|r|.physical_through_period),
      entry_token_alignment: ($c|r|.token_aligned_through_period),
      entry_physical: ($c|r|.physical_through_period),
      entry_no_controlled_eos: ($c|r|.terminal_step.entry) == null,
      eos_token_alignment: ($e|r|.token_aligned_through_period),
      eos_physical: ($e|r|.physical_through_period),
      eos_gate: (if $black then ($e|r|.terminal_step.entry) == null and $e.reply == $n.reply
        else ($e|r|.terminal_step.entry) == [1,0,0,0,1] and ($e|exact($want)) end),
      both_exact: ($b | exact($want)),
      both_physical: $br.physical_through_period,
      both_terminal_gate: ($br.terminal_step.entry == [1,0,0,0,1] and
        $br.terminal_step.decision.index == $period + 1 and $br.terminal_step.decision.release_pending
        and $br.terminal_step.emitted_token == 1 and $br.terminal_step.emitted_source == null),
      both_physical_addresses: ([ copy_steps($b; $at; $home)[].source ] == [range($home[0];$home[1]+1)] and
        ($b.passes[0].steps[$period] | .emitted == 16 and .release_armed)),
      decoy_starts_at_wrong_equal_color: (($d|r|.first_wrong_source) == $at and
        ($d|r|.span_steps[0] | .observed_token == .original_token and .observed_source != .original_source)),
      decoy_physical_addresses: ([copy_steps($d; $at; $job)[].source] == [range($job[0];$job[1]+1)] and
        ($d | r | .selected_period_index) == $at + $job[1] - $job[0]
        and ($d.passes[0].steps[$at + $job[1] - $job[0]] | .emitted == 16 and .release_armed)),
      decoy_no_eos_control: (all($d.passes[].steps[]; .action != "fourth_home_eos") and
        ($d|r|.terminal_step.entry) == null and ($d|exact($want)|not))
    }
]
