# Inputs are one exact blind round, the two independently sealed readings,
# the authenticated source gold, and explicit semantic span adjudications.
def insist(test; message): if test then . else error(message) end;
def norm: ascii_downcase | gsub("^[[:space:]]+|[[:space:]]+$"; "")
  | sub("^(the|a|an) "; "") | gsub("[[:space:]]+"; " ");
def voice($x): $x.status == "accept" and ($x.answers | length) == 2
  and all($x.answers[]; length == 2 and all(.[]; type == "string" and length > 0));
def normalized: map(map(norm));
null
| insist(($a | length) == ($blind | length) and ($b | length) == ($blind | length); "incomplete reader coverage")
| insist(($a|map(.id)|sort)==($blind|map(.id)|sort)
      and ($b|map(.id)|sort)==($blind|map(.id)|sort)
      and ($blind|length)==($blind|map(.id)|unique|length); "reviewer identities differ")
| ($a|INDEX(.id)) as $a
| ($b|INDEX(.id)) as $b
| ($g|INDEX(.id)) as $g
| [$blind | to_entries[] | .key as $i | .value.id as $id
  | $g[$id] as $row
  | insist($row != null; "missing mechanical row")
  | insist(.value.texts == [$row.passage,$row.edited_passage]
      and .value.questions==[$row.questions[].question]; "blind messages changed")
  | [($row.questions|map(.answer)),($row.questions|map(.edited_answer))] as $gold
  | (voice($a[$id]) and voice($b[$id])) as $readers
  | ($readers and ($a[$id].answers|normalized)==($gold|normalized)
      and ($b[$id].answers|normalized)==($gold|normalized)) as $exact
  | ($equivalences[$i|tostring] // null) as $adjudication
  | insist($adjudication==null or ($readers and ($adjudication|type)=="string"); "invalid adjudication")
  | {id:$id, accept:($exact or ($readers and $adjudication!=null)),
     adjudication:$adjudication, readers:[$a[$id].status,$b[$id].status]}]
