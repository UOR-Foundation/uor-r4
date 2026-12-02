# Match the physically checked exporter selections to the sealed ordinary linkage.
def require($condition; $message): if $condition then . else error($message) end;
($export | map(select(.arm == "scope"))) as $rank |
$linked[0] as $ordinary |
require(($rank | map(.id)) == ($ordinary | map(.id)); "scope receipt and ordinary ID order disagree") |
[range(0; $rank | length) as $i |
  $rank[$i] as $r |
  $ordinary[$i] as $o |
  require($r.fold == $o.fold and $r.native.selections == $o.selections
      and $r.scope_match == $o.learned_scope_exact
      and ($r.scope_take == true) == ($o.carrier_status == "take");
    "scope receipt and linked ordinary action disagree for " + $r.id) |
  ($r | select(.scope_take == true and (.scope_match != true or .gold_take != true)))
] | {
  checked_rows: ($rank | length),
  baseline_take: ($ordinary | map(select(.carrier_status == "take")) | length),
  take_instead_of_defer: (map(select(.gold_take == false)) | length),
  take_with_wrong_ordered_address: (map(select(.gold_take == true)) | length)
}
