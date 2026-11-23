def need($ok; $message): if $ok then . else error($message) end;
def receipt: .role_handoff.pending_action.release_successor;
def variants($arms): [$arms[] | .baseline.passes[-1] | receipt];
def raw_read($raw):
  if $raw == null or $raw[22] == 4294967295 then null else {
    form:(if $raw[2] == 4294967295 then null else $raw[2] end),
    entry:$raw[16:21], token:$raw[22],
    source:(if $raw[21] == 4294967295 then null else $raw[21] end)
  } end;
def trajectory: .baseline | {reply,steps,empty_read_retry};
def case($rows; $prefix):
  first($rows[] | select(.[0].id|startswith($prefix))) // error("unavailable witness " + $prefix);
transpose as $cases |
need(($cases|length)==14;"finite witness count changed") |
need(all($cases[]; map(.id)|unique|length==1);"arm identity changed") |
need(all($cases[]; .[0].id as $id | . as $arms |
  all(range(1;6); . as $arm |
    all($arms[$arm].baseline.passes[]; . as $pass | ($pass|receipt) as $gate |
      if $gate == null then true else
        (first($arms[0].baseline.passes[]|select(.empty_read==$pass.empty_read))) as $stock |
        $gate.index as $at |
        $pass.steps[:$at] == $stock.steps[:$at]
        and $gate.stock == raw_read($stock.steps[$at].proposal_raw)
        and $gate.final == raw_read($pass.steps[$at].raw)
      end)));
  "stock proposal, actual read, or words before the release changed") |

case($cases;"1257d6f1b910") as $repeat |
variants($repeat[1:]) as $r |
need($r[0].decision=="repeat" and $r[0].stock_crossing and $r[0].block_applied
   and $r[0].stock.entry==[3,0,0,0,0] and $r[0].after_block.entry==[4,0,0,0,0]
   and [$r[0].stock.source,$r[0].stock.token]==[$r[0].after_block.source,$r[0].after_block.token]
   and $r[0].final==$r[0].after_block; "the typed Next veto did not expose the alternative Copy") |
need($r[1].mode=="address" and $r[1].block_applied and ($r[1].destination_requested|not)
   and $r[1].final==$r[1].after_block
   and ($r[1].after_block.form!=123 or $r[1].after_block.source!=$r[1].stock.source);
   "the scoped address veto retained the forbidden form/address") |
need(($r[2].block_applied|not) and $r[2].destination_applied and $r[3].block_applied
   and $r[3].destination_applied and $r[2].final==$r[3].final
   and $r[3].final.form==1223 and $r[3].final.token==2997 and $r[3].final.source==null
   and $repeat[3].baseline.passes[-1].terminal=="eos" and $repeat[4].baseline.passes[-1].terminal=="eos";
   "the independently authorized job destination was unexercised") |
need($r[4].destination.status=="wrong_address" and $r[4].destination.same_token
   and ($r[4].destination_applied|not) and $r[4].final==$r[0].after_block
   and $r[4].destination.expected_source!=$r[4].destination.proposed_source
   and $r[4].destination.expected_token==$r[4].destination.proposed_token;
   "the alternate equal-token original value was not refused") |

case($cases;"2ca574461de6") as $stop |
case($cases;"3a22254359fe") as $home |
case($cases;"6e008f37a947") as $omit |
(variants($stop[1:])) as $s |
(variants($home[1:])) as $h |
(variants($omit[1:])) as $o |
need($s[3].decision=="verified_false" and $s[3].destination_applied
    and [$s[3].final.form,$s[3].final.token,$s[3].final.source]==[9,1,null]
    and $stop[4].baseline.reply[-1]==1; "the verified-false stop did not select EOS") |
need($h[3].decision=="verified_false" and ($h[3].stock_crossing|not)
    and $h[3].destination_applied and [$h[3].final.form,$h[3].final.token,$h[3].final.source]==[1553,617,null];
    "the independently applicable noncrossing home handoff was unexercised") |
need($o[3].decision=="signed_omit" and $o[3].destination.status=="stock_kept"
    and ([$omit[]|trajectory]|unique|length)==1; "signed omit changed an already valid EOS") |

case($cases;"bound-held-false") as $held |
($held[4].baseline.passes[-1].role_handoff.pending_action.reader_inference.locator) as $locator |
(first($locator.candidates[] | select(.span==$locator.selected_span)) | .scope_gate.opening_tuple)
  as $tuple |
need($tuple.native_result==null and $tuple.applied_result==false
    and ($held[4].baseline.passes[-1]|receipt|.decision)=="verified_false";
    "held qualifier false was confused with unresolved") |

case($cases;"finite-protected-job") as $protected |
(variants($protected[1:])) as $p |
need($p[3].first_period.source==18 and $p[3].second_period.source==79
    and $p[3].stock=={form:1223,entry:[1,0,0,0,2997],source:null,token:2997}
    and $p[3].destination.status=="stock_kept"
    and ([$protected[]|trajectory]|unique|length)==1;
    "historical protected-fact tape did not preserve the actual stock literal") |
{
  historical_cases:($cases|length),
  next_only:{stock:$r[0].stock,after:$r[0].after_block},
  address_only:{stock:$r[1].stock,after:$r[1].after_block},
  job:{accepted:$r[3].destination,refused:$r[4].destination,final:$r[3].final},
  terminal:{verified_false_stop:$s[3].final,verified_false_home:$h[3].final,signed_omit:$o[3].final},
  false_held:($tuple|{native_result,applied_result}),
  protected:$p[3]
}
