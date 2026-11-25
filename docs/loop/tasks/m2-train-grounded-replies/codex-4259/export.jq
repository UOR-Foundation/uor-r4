def cell: if .==null then "none" elif type=="array" then map(tostring)|join(",") else . end;
def emit: map(cell)|@tsv;
. as $row|["first","returned"][] as $phase|.[$phase] as $g|
(if $kind=="errors" then
  [$arm,.id,.pair,.order,.completion,.wording,.fact,$phase,.retry,$g.steps,$g.stop,$g.exact,
   $g.wrong.offset,$g.wrong.expected,$g.wrong.actual,$g.wrong.expected_piece,$g.wrong.actual_piece,
   $g.wrong.reason,$g.wrong.effective,$g.wrong.source,$g.wrong.copy.source,$g.wrong.copy.token]
 else
  [$arm,.id,.pair,.order,.completion,$phase,$g.third.entry,$g.third.expected_addresses,$g.third.rival_address,
   $g.entry.output,$g.entry.decision,$g.entry.reason,$g.entry.candidate.source,$g.entry.native.source,
   $g.entry.proposed.source,$g.entry.selected.source,$g.third.first.address,$g.third.first.ladder_selected_address,
   $g.third.addresses,$g.third.physical,$g.third.through_period,$g.third.physical_through_period,
   $g.release.output,$g.release.policy,$g.release.decision,$g.release.reason,$g.release.release.generated_period,
   $g.release.native.token,$g.release.native.source,$g.release.selected.token,$g.release.selected.source,
   $g.decision.actual,$g.decision.read.address,$g.decision.read.physical_address,
   $g.fourth.entry,$g.fourth.addresses,$g.fourth.through_period]
 end)|emit
