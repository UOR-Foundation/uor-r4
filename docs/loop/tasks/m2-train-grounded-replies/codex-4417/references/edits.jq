def demand($ok;$msg): if $ok then . else error($msg) end;
def normalized: ascii_downcase|[scan("[a-z0-9]+")]|join(" ");
($spec|split("\n")|map(select(length>0)|split("\t")|demand(length==5;"invalid edit spec")|
 {key:.[0],value:{old:.[1],new:.[2],answer:.[3],qualified:.[4]}})|from_entries) as $edit
| $r[0] as $roster | ($roster|INDEX(.case_id)) as $raw
| [$rows[0][]|select(.split!="excluded")] as $admitted
| demand(($edit|keys|sort)==($admitted|map(.pair|tostring)|unique|sort);"edit set differs from admitted pairs")
| [$admitted[]|. as $original|$edit[.pair|tostring] as $e | $raw[.case_id].question as $q
   | .messages[0].content as $text | ($text|rtrimstr($q)) as $passage
   | demand(($text|endswith($q)) and ($passage|split($e.old)|length)==2 and ($passage|contains($e.new)|not);"nonunique passage replacement")
   | ($passage|split($e.old)|join($e.new)) as $new
   | .case_id as $id|{case_id:$id,variant:"constructed_edit",pair,split,supported,question:$q,
       messages:[{role:"user",content:($new+$q)}],reference:(if .supported then $e.answer else $e.qualified end)}
   | demand((.messages[0].content|endswith($q)) and ((.reference|length)>0)
       and (if .supported then (.reference|normalized)!=($original.reference|normalized) else true end);"invalid edited reference")]
