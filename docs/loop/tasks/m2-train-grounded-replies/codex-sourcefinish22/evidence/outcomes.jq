def arms:"baseline","source","defer","both","wrong","early";
def n(f):map(select(f))|length;
def hist:group_by(.)|map({value:.[0],n:length});
def stats($a):
 {arm:$a,n:length,exact:n(.arms[$a][-1].exact),first_exact:n(.arms[$a][0].exact),
  retries:n((.arms[$a]|length)>1),reached:n(.arms[$a][-1].at!=null),correct_prefix:n(.arms[$a][-1].prefix_exact),
  suffix_exact:n(.arms[$a][-1].suffix_exact),wrong_prefix_right_suffix:n((.arms[$a][-1].prefix_exact|not) and .arms[$a][-1].suffix_exact),
  eos:n(.arms[$a][-1].terminal=="eos"),source_to_eos:n(. as $r|.arms[$a][-1].released_copy|index($r.fourth)!=null),
  generated_order:(map(.arms[$a][-1].actual_order)|hist),
  first_wrong:(map(.arms[$a][0].wrong)|map(select(.!=null))|hist),
  wrong:(map(.arms[$a][-1].wrong)|map(select(.!=null))|hist),
  wrong_after_period:(map(.arms[$a][-1].suffix_wrong)|map(select(.!=null))|hist)};
def move($a;$b):
 map(.arms[$a][-1] as $x|.arms[$b][-1] as $y|
 if $x.exact and $y.exact then "both exact" elif $x.exact then "regressed" elif $y.exact then "recovered"
 elif $x.wrong==$y.wrong then "same" elif $x.wrong[0]<$y.wrong[0] then "later"
 elif $x.wrong[0]>$y.wrong[0] then "earlier" else "same offset, different token" end)|hist;
def pairs($a):
 [group_by(.order_pair)[]|sort_by(.order)|if length!=2 or ([.[].order]|unique|length)!=2 then error("invalid order pair") else . end|
 {both:all(.[];.arms[$a][-1].exact),one:(map(select(.arms[$a][-1].exact))|length),
  both_suffix:all(.[];.arms[$a][-1].suffix_exact),different_reference:(.[0].fourth!=.[1].fourth),
  row_flip:(.[0].arms[$a][-1].winner!=.[1].arms[$a][-1].winner)}]|
 {arm:$a,n:length,both:n(.both),one:n(.one==1),both_suffix:n(.both_suffix),different_reference:n(.different_reference),physical_row_flips:n(.row_flip)};
def report:{arms:[arms as $a|stats($a)],movement:[("baseline","source","defer") as $a|{from:$a,to:"both",counts:move($a;"both")}]};
{overall:report,strata:(group_by(.stratum)|map({stratum:first.stratum,pairs:[arms as $a|pairs($a)]}+report)),pairs:[arms as $a|pairs($a)],
 order:(group_by(.order)|map({order:first.order}+report)),ending:(group_by(.ending)|map({ending:first.ending}+report)),
 targets:(group_by([.order,.fourth])|map({order:first.order,fourth:first.fourth}+report)),
 wordings:(group_by([.wording,.order])|map({wording:first.wording,order:first.order}+report))}
