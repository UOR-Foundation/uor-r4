# Validate supplied addresses against the hash-bound ordinary packet and its
# independently reconstructed clause annotations. The wrong slot uses the same
# operand text at different positions, so matching token strings is insufficient.
def need($ok;$message): if $ok then . else error($message+": "+.id) end;
def decode($tokens): [$tokens[]|$pieces[0][.]] | (add // []) | implode;
def trim: gsub("^ +| +$";"");
def source($row;$annotation;$address;$slot):
  (($address|type)=="object" and ($address|keys)==["end","start"]
   and [$address.start,$address.end]==$annotation.token_range
   and $slot.start<=$address.start and $address.start<$address.end and $address.end<=$slot.end
   and $row.prompt[$address.start:$address.end]==$annotation.ids
   and (decode($annotation.ids)|trim)==$annotation.text);
def provenance($row;$input;$annotations;$slot):
  source($row;$annotations.referent_supply;$input.referent;$slot) and
  source($row;$annotations.relation;$input.relation;$slot);
def comparisons: ["at least","no shorter than","no fewer than","no less than","exactly","equal in length to","alone"];
def referents: ["opening","initial section","first section","introduction"];
def check_negatives($rows):
  need(all($rows[];(.genuine_qualifier_negative|type)=="boolean" and
    (.genuine_qualifier_negative==(.spans.qualifier_negative!=null)) and
    (. as $clause | .spans as $s |
     ($s.relation // ($clause.candidate_spans.relations | if length==1 then .[0].span else null end)) as $relation |
     ($s.qualifier==null or ($s.clause.text|split(", ")[0])==$s.qualifier.text) and
     ($s.qualifier==null or
       ((($s.qualifier.text|sub("no (shorter|fewer|less) than";"")|
            test("\\b(no|not|never)\\b")))==$clause.genuine_qualifier_negative)) and
     ($s.owned_negator==null or
       ($relation.text|test("^no (shorter|fewer|less) than$")) and
       $s.owned_negator.text=="no" and
       $s.owned_negator.byte_range==[$relation.byte_range[0],$relation.byte_range[0]+2])
     and ($s.qualifier_negative==null or
       (["never","never not"]|index($s.qualifier_negative.text))!=null and
       $s.qualifier!=null and $s.relation!=null and
       $s.qualifier.byte_range[0]<=$s.qualifier_negative.byte_range[0] and
       $s.qualifier_negative.byte_range[1]<=$s.qualifier.byte_range[1] and
       ($s.qualifier_negative.byte_range[1]<=$s.relation.byte_range[0] or
        $s.relation.byte_range[1]<=$s.qualifier_negative.byte_range[0]))));
    "invalid comparison ownership or genuine qualifier negation witness");

($correct|INDEX(.id)) as $true_addresses |
($wrong|INDEX(.id)) as $wrong_addresses |
(.cases|map(.id)|sort) as $ids |
if any([$correct,$wrong][]; (map(.id)|sort)!=$ids or
  any(.[];keys!=["id","referent","relation"] or ((.referent==null)!=(.relation==null))))
then error("sidecar census or blind field set diverged from the strict ordinary packet")
else . end |
.cases |= map(
  . as $row |
  $true_addresses[.id] as $right |
  $wrong_addresses[.id] as $opposite |
  check_negatives($row.clauses) |
  ($row.address.command // {}) as $target |
  (first($row.eligible[2:4][] | select(.start!=$target.start))) as $decoy |
  ($row.conditions_by_span[($target.start|tostring)] // {}) as $claimed |
  ($row.conditions_by_span[($decoy.start|tostring)] // {}) as $control |
  need(if $right.referent==null then
    ($row.preserved_successor==true or (["bound","unbound","malformed","prohibition","unsafe_double_negative"]|index($row.condition))==null)
      and $opposite.referent==null
  else
    provenance($row;$right;$claimed.spans;$target)
    and provenance($row;$opposite;$control.spans;$decoy)
    and (referents|index($claimed.spans.referent_supply.text))!=null
    and (comparisons|index($claimed.spans.relation.text))!=null
    and $claimed.spans.referent_supply.text==$control.spans.referent_supply.text
    and $claimed.spans.relation.text==$control.spans.relation.text
    and $right.referent!=$opposite.referent and $right.relation!=$opposite.relation
    and $claimed.spans.qualifier!=null
    and $claimed.spans.qualifier.byte_range[0]<=$claimed.spans.referent_supply.byte_range[0]
    and $claimed.spans.qualifier.byte_range[0]<=$claimed.spans.relation.byte_range[0]
    and $claimed.spans.qualifier.byte_range[1]>=$claimed.spans.referent_supply.byte_range[1]
    and $claimed.spans.qualifier.byte_range[1]>=$claimed.spans.relation.byte_range[1]
  end; "correct or wrong supplied slot is not physically verified") |
  need((["prohibition","unsafe_double_negative"]|index($row.condition))==null
    or ($claimed.genuine_qualifier_negative and $claimed.spans.owned_negator!=null
        and $right.referent!=null and $opposite.referent!=null);
    "genuine qualifier negation control lacks original addressed literals") |
  . + {supplies:{correct:$right,wrong:$opposite},
    qualifier:($claimed.spans.qualifier.text // ""),
    action_body:($claimed.spans.clause.text // "" | split(", ") | (last // "") | rtrimstr("."))})
