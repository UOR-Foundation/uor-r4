include "metrics";

def first_difference($a; $b):
  [range([($a|length),($b|length)]|min) | select($a[.] != $b[.])][0];
def cell($id): $perm[0].vocab_perm[$id] / 64 | floor;
def swapped($a;$b):
  sub("\\b"+$a+"\\b";"<4408_VALUE>") |
  sub("\\b"+$b+"\\b";$a) | sub("<4408_VALUE>";$b);
def feature_words:
  type=="array" and length==1024
  and all(.[]; type=="number" and floor==. and .>=-2147483648 and .<=2147483647);
def coordinate($rows; $slot; $facts):
  [$rows[]|select(.slot==$slot and .facts==$facts)] |
  check(length==1;"missing or duplicate slot/fact cell") | .[0];

$truth[0] as $t | $projection[0] as $p |
check($t.schema=="uor-r4.4408-crossed-facts-truth/1" and
      $t.projection_sha256==$projection_digest and
      ($t.rows|map(.id))==[range(88)] and ($p.rows|map(.id))==[range(88)] and
      ($features|map(.id))==[range(252)] and ($requests|map(.id))==[range(252)] and
      ($joins|map(.request))==[range(252)] and ($labels|map(.id))==[range(252)] and
      (($perm[0].vocab_perm|sort)==[range(4096)]);
      "invalid panel, features, joins, or permutation census") |
($t.rows|map(select(.cohort!="guard"))|group_by(.cohort,.passage,.family)) as $groups |
check(($groups|length)==14 and ([$groups[]|length]|unique)==[4] and
      ($groups|map(.[0].cohort)|group_by(.)|map({(.[0]):length})|add)
        =={train_wording:6,held_known:4,held_fresh:4};
      "expected 14 complete 2×2 groups with the pinned cohorts") |
[
  $groups[] as $g |
  ($g[0].passage|endswith("rank")) as $rank |
  (if $rank then [1180,1] else [223,19,26,27,19,1] end) as $a |
  (if $rank then [459,1257,264,1] else [223,19,26,25,21,1] end) as $b |
  (first_difference($a;$b)) as $d |
  check($d==(if $rank then 0 else 3 end) and
        [cell($a[$d]),cell($b[$d])]==(if $rank then [9,4] else [2,2] end);
        "unexpected discriminating IDs or coarse cells") |
  ([$g[]|select(.facts=="original" and .target==$a)|.slot]) as $sa |
  ([$g[]|select(.facts=="original" and .target==$b)|.slot]) as $sb |
  check(($sa|length)==1 and ($sb|length)==1 and $sa!=$sb; "answer orientation ambiguous") |
  [
    coordinate($g;$sa[0];"original"), coordinate($g;$sa[0];"swapped"),
    coordinate($g;$sb[0];"original"), coordinate($g;$sb[0];"swapped")
  ] as $rows |
  check(($rows|map(.target))==[$a,$b,$b,$a] and
        ($rows|map(.opposite_target))==[$b,$a,$a,$b] and
        ($rows|map(.target[:$d])|unique)==[$a[:$d]];
        "targets do not implement a crossed assignment with a common prefix") |
  ($rows|map(.id)) as $ids |
  ([$ids[]|$p.rows[.].messages]) as $messages |
  check(all($messages[]; length==1 and .[0].role=="user" and (.[0].content|type)=="string");
        "unexpected ordinary message layout") |
  ([$messages[][0].content]) as $text |
  (if $rank then ["first","second"] else ["1891","1873"] end) as $v |
  check(($text[0]|swapped($v[0];$v[1]))==$text[1] and
        ($text[2]|swapped($v[0];$v[1]))==$text[3];
        "fact exchange changed text beyond the two values") |
  ([
    $rows[] as $row |
    ([$joins[]|select(.id==$row.id and .offset==$d)]) as $hits |
    check(($hits|length)==1; "missing or duplicate discriminator join") |
    $hits[0] as $j |
    check($j.target==$row.target[$d] and $labels[$j.request].target==$j.target and
          $requests[$j.request].prefix==($p.rows[$row.id].prefix+$row.target[:$d]);
          "label/request differs from the ordinary prefix plus common target IDs") |
    $features[$j.request] |
    check((.h_coarse|feature_words) and (.h_fine|feature_words); "invalid Q15 feature words")
  ]) as $h |
  {
    cohort:$g[0].cohort, passage:$g[0].passage, family:$g[0].family,
    discriminator_offset:$d, ids_a_b:[$a[$d],$b[$d]], cells_a_b:[cell($a[$d]),cell($b[$d])],
    coarse:interaction($h[0].h_coarse;$h[1].h_coarse;$h[2].h_coarse;$h[3].h_coarse),
    fine:interaction($h[0].h_fine;$h[1].h_fine;$h[2].h_fine;$h[3].h_fine)
  }
] as $rows |
{schema:"uor-r4.4408-feature-interaction/1", checkpoint_sha256:$checkpoint_digest,
 feature_tape_sha256:$feature_digest, projection_sha256:$projection_digest, rows:$rows}
