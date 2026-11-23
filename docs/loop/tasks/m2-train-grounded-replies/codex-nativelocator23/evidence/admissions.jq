# Reconstruct all admitted target addresses independently from the two single-span controls.
def candidate($target): .admitted|map(select(.span==$target))|map(.bit);
. as [$content,$command,$other] | ($command|INDEX(.id)) as $p | ($other|INDEX(.id)) as $n |
[$content[]|. as $s|$p[.id] as $a|$n[.id] as $b|
  (if $a.read==null then [] else [$a.read] end) as $primary_bits |
  (if $b.read==null then [] else [$b.read] end) as $other_bits |
  {id,condition,location,
   admissions_match:((candidate($s.command))==$primary_bits and (candidate($s.other))==$other_bits),
   extraneous:([.admitted[]|select(.span!=$s.command and .span!=$s.other)]|length),
   full_conflict:(.condition=="conflict" and $a.read!=null and $b.read!=null and $a.read!=$b.read),
   detected:(.locator_status=="conflicting_actions"), consumed:.read,selected:.span,
   native_equals_command_tape:(.reply==$a.reply),
   candidate_count:.candidates,admitted:(.admitted|length)}]|
{rows:length,disagree:map(select((.admissions_match|not) or .extraneous!=0)),
 by_condition:(group_by(.condition)|map({condition:.[0].condition,
   counts:group_by([.candidate_count,.admitted])|map({candidates:.[0].candidate_count,admitted:.[0].admitted,n:length}),
   correctly_refused:map(select(.full_conflict and .detected and .consumed==null and .selected==null))|length,
   spurious_conflict:map(select(.detected and (.full_conflict|not)))|length}))}
