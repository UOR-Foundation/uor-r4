# Run in private custody with --slurpfile source SQUAD_TRAIN,
# --slurpfile train TRAIN, --slurpfile transfer TRANSFER, and
# --slurpfile decisions EDITORIAL_DECISIONS. Prints aggregates only.
def demand(test; message): if test then . else error(message) end;
def chars: explode | map([.] | implode);
def byte_cut($n):
    . as $text | $text | chars
    | [0, (foreach .[] as $c (0; . + ($c | utf8bytelength); .))]
    | index($n);
def bytespan($start; $end):
    . as $text | (byte_cut($start)) as $left | (byte_cut($end)) as $right
    | if $left == null or $right == null then null else $text[$left:$right] end;
def at_position($groups; $n): ($groups | map(select(.edited_slot==$n)) | length);
def identity: ascii_downcase | gsub("[^a-z0-9]+"; " ");
($source[0].data | INDEX(.title)) as $official
| ($train+$transfer) as $both
| null
| demand(($train|length)==24 and ($transfer|length)==50
    and at_position($train;0)==12 and at_position($train;1)==12
    and at_position($transfer;0)==25 and at_position($transfer;1)==25;
    "article or position census mismatch")
| demand(($both|map(.article|identity)|unique|length)==74
    and ($both|map(.id)|unique|length)==74
    and ($both|map(.questions[].id)|unique|length)==148; "duplicate identity")
| demand(($train|map(.id)|sort)==($decisions[0].train_confirmed|sort)
    and ($transfer|map(.id)|sort)==($decisions[0].transfer_confirmed|sort);
    "incomplete concordant editorial review")
| demand(all($both[]; . as $row
    | $official[.article].paragraphs[.paragraph_index] as $raw
    | .passage==$raw.context and .questions[0].end<=.questions[1].start
      and (.passage|utf8bytelength)==(.edited_passage|utf8bytelength)
      and (.passage|length)==(.edited_passage|length)
      and ([range(0; .passage|length) as $i | select($row.passage[$i:$i+1]!=$row.edited_passage[$i:$i+1])]|length)==1
      and all(.questions|to_entries[]; .key as $slot | .value as $q
        | ($raw.qas|INDEX(.id))[$q.id] as $qa
        | $q.question==$qa.question and $qa.is_impossible==false
          and ($qa.answers|length)>0
          and all($qa.answers[]; .text==$q.answer
            and ($row.passage[:.answer_start]|utf8bytelength)==$q.start)
          and ($row.passage|bytespan($q.start;$q.end))==$q.answer
          and ($row.edited_passage|bytespan($q.edited_start;$q.edited_end))==$q.edited_answer
          and $q.start==$q.edited_start and $q.end==$q.edited_end
          and (($q.answer!=$q.edited_answer)==($slot==$row.edited_slot))));
    "failed original question/span or single localized edit")
| {verified_articles:74, verified_human_questions:148, verified_fact_edits:74,
   train_groups:24, transfer_groups:50, train_replies:96, transfer_replies:200,
   early_late_train:[12,12],early_late_transfer:[25,25]}
