def n(f):map(select(f))|length;
def freq(f):map(f)|group_by(.)|map({value:.[0],n:length})|sort_by(-.n,.value);
def tok($v;$id):if $id==null then null else $v[($id|tostring)] end;
def phase($g;$w):
 $g.ret.wrong.i as $i|if $g.ret.exact then "exact" elif $i==null then "physical only"
 elif $i<3 then "first opening" elif $i<=$w.first_period then "first copy"
 elif $i==$w.first_period+1 then "first release" elif $i<$w.first_period+4 then "second opening"
 elif $i<($w.expected|length)-1 then "second copy" else "final EOS" end;
($v[0].model.vocab|to_entries|map({key:(.value|tostring),value:.key})|from_entries) as $voc|
($raw[0].rows|INDEX(.id)) as $r|($refs[0].rows|INDEX(.id)) as $w|($comp[0]|INDEX(.id)) as $c|
($base[0].rows|INDEX(.id)) as $base|($mate_raw[0].rows|INDEX(.id)) as $mate|
[$grade[0][]|select(.reached)|. as $g|$w[.id] as $ref|$r[.id] as $t|
 ($t.passes[-1].release_receipts//[]) as $rr|$g.ret.wrong as $bad|
 ([$w[]|select(.pair==$g.pair and .id!=$g.id)]|first) as $opp|
 {id,pair,pending:.pending,conditions,exact:.ret.exact,
 opposite_exact:($g.ret.eos and $t.reply==$opp.expected and all($opp.copy|to_entries[]|select(.value!=null);. as $p|$t.passes[-1].steps[$p.key].source==$p.value)),
 span:.selected,first_clause:(.ret.boundary.opening and .ret.boundary.copied),release_ok:(.ret.boundary.opening and .ret.boundary.copied and .ret.boundary.next==.ret.boundary.expected),
 attempts:(.attempts|length),retries,steps,terminal:.ret.terminal,phase:phase($g;$ref),wrong:$bad,wrong_address:.ret.physical,
 want:tok($voc;$bad.want),got:tok($voc;$bad.got),first_period:$ref.first_period,source_period:$ref.sources.job.period,
 first_after:tok($voc;.ret.boundary.next),release_source:$t.passes[-1].steps[$ref.first_period+1].source,
 receipt:($rr|first),received:($rr|length),orig_next:tok($voc;$base[$g.id].passes[-1].reply[$ref.first_period+1]),
 fully_unchanged:($t.reply==$base[.id].reply),different_between_actions:($t.reply!=$mate[.id].reply),
 home_span:(if $ref.sources.home then [$ref.sources.home.start,$ref.sources.home.period] else null end)}] as $x|
def totals:{n:length,exact:n(.exact),opposite_exact:n(.opposite_exact),first_clause:n(.first_clause),release_ok:n(.release_ok),
  unchanged_reply:n(.fully_unchanged),diff_swap:n(.different_between_actions),observed_receipt:n(.received>0),
  phases:freq(.phase),sites:freq({status:.receipt.status,lookup:.receipt.lookup,at:.receipt.index}),terminal:freq(.terminal),
  first:freq({i:.wrong.i,want,got}),retries:(map(.retries)|add//0),steps:(map(.steps)|add//0)};
{overall:($x|totals),by_action:($x|group_by(.pending)|map({pending:.[0].pending,counts:totals})),
 both:($x|group_by(.pair)|{pairs:length,full:n(all(.[];.exact)),first_clause:n(all(.[];.first_clause)),first_release:n(all(.[];.release_ok)),crossed:n(all(.[];.opposite_exact))}),
 examples:($x|group_by([.pending,.phase,.receipt.status,.want,.got])|map(.[0]))}
