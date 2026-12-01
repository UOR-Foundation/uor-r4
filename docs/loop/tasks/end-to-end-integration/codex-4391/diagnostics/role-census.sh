#!/usr/bin/env bash
set -euo pipefail
run=/mnt/plexpool/uor-r4-corpus/runs/codex-4390-paired-rank.a00BWXhJ
cd "$run"
printf '%s  %s\n' \
  a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377 inputs/tokenizer.json \
  7d364328d18fe79adb4ca0644ad848116eb8156a0851d6818aa3899cf6ee8cb8 inputs/checkpoint.uorbfy04 \
  04bd9afa81b3add647bfcd7d3db38ddfea4c5f5b404f74dd31aa7a1e09158072 inputs/train.jsonl \
  23ee79414e0b8dca87cd3c81df8e71e2d5077973908f2ee77afac4b8cfffc92c inputs/role-and-source.jsonl \
  12cd1bef84af672078cd530caa5f18da96f44cd6ef5c775d78109a2e6a53b103 inputs/candidates.jsonl \
  d50520f49e41340a29f7ee726b2cb95f815f9f26bc2b2f60ff50868b3c65dec3 project/projection.json \
  | sha256sum --strict --status -c -
jq -neS --slurpfile roles inputs/role-and-source.jsonl --slurpfile tape inputs/train.jsonl \
  --slurpfile candidates inputs/candidates.jsonl --slurpfile projection project/projection.json '
def need($ok;$msg): if $ok then . else error($msg) end;
def hist: group_by(.) | map({key:(.[0]|tostring),value:length}) | from_entries;
def spread: {min:min,max:max};
def contains_at($ids;$ref;$range):
  any(range($range.start;$range.end-($ref|length)+1); . as $i | $ids[$i:$i+($ref|length)]==$ref);
($roles|INDEX(.id)) as $r
| ($tape|INDEX(.id)) as $t
| ($projection[0].rows|INDEX(.id)) as $p
| [$candidates[] as $c | $t[$c.id|tostring] as $ref | $r[$c.id|tostring] as $role
   | ($ref.expected[0:-1]) as $gold
   | need($ref.prefix==$p[$c.id|tostring].prefix and $c.prefix_ids==($ref.prefix|length)
       and $role.pair==$ref.pair and $role.side==$ref.side and $role.role_messages[0].role=="user"
       and $role.role_messages[-1].role=="user" and $c.turns[0].role=="passage_user"
       and all($c.turns[].occurrences[]; . as $o|$ref.prefix[$o.absolute]==$o.id);
       "release prefix, role, or original occurrence differs")
   | ($c.turns|map(select(.role=="earlier_assistant"))) as $assist
   | {pair:$ref.pair,side:$ref.side,first:$role.role_messages[0].content,
      final:$role.role_messages[-1].content,gold_opening:$gold[0],
      occurrence_count:([$c.turns[].occurrences[]]|length),
      assistant_turns:($assist|length),total:($ref.prefix|length),
      passage_turn_length:($c.turns[0].content_token_range|.end-.start),
      prior_assistant_total:([$assist[].content_token_range|.end-.start]|add),
      passage_end_delay:(($ref.prefix|length)-$c.turns[0].content_token_range.end),
      last_assistant_end_delay:(($ref.prefix|length)-([$assist[].content_token_range.end]|max)),
      first_id_in_prior_assistant:any($assist[].occurrences[];.id==$gold[0]),
      first_id_in_final_question:any($c.turns[]|select(.role=="final_question")|.occurrences[];.id==$gold[0]),
      whole_id_sequence_in_prior_assistant:any($assist[].content_token_range;contains_at($ref.prefix;$gold;.)),
      verbatim_assistant_turn:any($role.role_messages[];.role=="assistant" and .content==$role.original_target)}
  ] as $rows
| ($rows|group_by(.pair)|map(sort_by(.side))) as $pairs
| need(($rows|length)==178 and ($pairs|length)==89
    and all($pairs[];length==2 and map(.side)==["A","B"] and .[0].final==.[1].final
       and .[0].first!=.[1].first and .[0].gold_opening!=.[1].gold_opening
       and all(.[];.assistant_turns>0));"roster pairing differs")
| {rows:($rows|length),pairs:($pairs|length),original_occurrences:([$rows[].occurrence_count]|add),
   prefix_length:([$rows[].total]|spread),
   prior_assistant_turns:([$rows[].assistant_turns]|hist),
   first_user_content_ids:([$rows[].passage_turn_length]|spread),
   prior_assistant_content_ids:([$rows[].prior_assistant_total]|spread),
   passage_turn_content_end_to_opening:([$rows[].passage_end_delay]|spread),
   last_assistant_content_end_to_opening:([$rows[].last_assistant_end_delay]|spread),
   first_id_in_prior_assistant_sides:([$rows[]|select(.first_id_in_prior_assistant)]|length),
   first_id_in_prior_assistant_pairs:([$pairs[]|select(any(.[];.first_id_in_prior_assistant))]|length),
   first_id_in_final_question_sides:([$rows[]|select(.first_id_in_final_question)]|length),
   whole_id_sequence_in_prior_assistant_sides:([$rows[]|select(.whole_id_sequence_in_prior_assistant)]|length),
   whole_id_sequence_in_prior_assistant_pairs:([$pairs[]|select(any(.[];.whole_id_sequence_in_prior_assistant))]|length),
   verbatim_prior_assistant_sides:([$rows[]|select(.verbatim_assistant_turn)]|length),
   verbatim_prior_assistant_pairs:([$pairs[]|select(any(.[];.verbatim_assistant_turn))]|length)}
'
