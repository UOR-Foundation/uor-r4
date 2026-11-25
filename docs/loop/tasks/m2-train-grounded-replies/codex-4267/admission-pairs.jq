# Both inputs are full same-ID comparisons to the identical signed parent.
def index_checked($items):
  INDEX($items[]; .id) as $index |
  if ($items|length)==($index|length) then $index else error("duplicate case ID") end;
def evaluated($row):
  {take:($row.expected_admission=="take" and $row.after.admission.took_over==true and
         $row.after.returned.exact_authenticated==true),
   defer:($row.expected_admission=="defer" and $row.after.reached==true and
         $row.after.admission.took_over!=true and $row.after.admission.grounded_tokens==0 and
         $row.same_anchor and $row.same_later),
   verified_defer:($row.after.admission.pre_output_deferral==true),
   strict_defer:($row.after.admission.explicit_zero_token_defer==true)};
index_checked($off[0]) as $a | index_checked($on[0]) as $b |
if ($a|keys)!=($b|keys) then error("different issued cohort") else . end |
[$a[] | select(.admission_pair!=null) | . as $x | $b[$x.id] as $y |
  if [$x.admission_pair,$x.expected_admission,$x.kind,$x.family]!=[$y.admission_pair,$y.expected_admission,$y.kind,$y.family]
    then error("admission pair differs across arms") else
    {pair:$x.admission_pair,id:$x.id,family:$x.family,want:$x.expected_admission,off:evaluated($x),on:evaluated($y)}
    end] | group_by(.pair) |
map(if length!=2 or (map(.want)|sort)!=["defer","take"] then error("incomplete admission pair") else
  (map(select(.want=="take"))[0]) as $positive | (map(select(.want=="defer"))[0]) as $negative |
  {pair:$positive.pair,positive:$positive.id,negative:$negative.id,family:$positive.family,
   off:($positive.off.take and $negative.off.defer),on:($positive.on.take and $negative.on.defer),
   learned_on:($positive.on.take and $negative.on.defer and $negative.on.verified_defer),
   strict_learned_on:($positive.on.take and $negative.on.defer and $negative.on.strict_defer)} end) as $pairs |
{issued:($pairs|length),off:([$pairs[]|select(.off)]|length),on:([$pairs[]|select(.on)]|length),
 gained:([$pairs[]|select(.on and (.off|not))]|length),lost:([$pairs[]|select(.off and (.on|not))]|length),
 learned_gained:([$pairs[]|select(.learned_on and (.off|not))]|length),
 learned_lost:([$pairs[]|select(.off and (.learned_on|not))]|length),
 learned_on:([$pairs[]|select(.learned_on)]|length),strict_learned_on:([$pairs[]|select(.strict_learned_on)]|length),
 pairs:$pairs}
