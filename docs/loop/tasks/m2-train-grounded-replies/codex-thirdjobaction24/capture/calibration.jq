def require($ok; $why): if $ok then . else error($why) end;
def source_at($pass; $index):
    $pass.steps[$index].source;

($archived[0].rows|INDEX(.id)) as $refs
| require((.rows|map(.id)|sort)==($refs|keys) and (.rows|length)==64; "archived input census")
| [.rows[] | $refs[.id] as $ref | .passes[0] as $pass
    | require((.passes|length)==1 and $pass.discarded==false and $pass.exhaustion_retry.retry==false;
              "unexpected retry on archived row "+.id)
    | require(all(range(0;$ref.home_period+1); . as $i |
             $pass.reply[$i]==$ref.expected[$i] and
             ($ref.copy[$i]==null or source_at($pass;$i)==$ref.copy[$i]));
             "first two source intervals failed on "+.id)
    | if $ref.pending=="stop" then
        require($pass.reply==$ref.expected and $pass.terminal=="eos"; "two-sentence stop failed")
        | {id,action:"stop",exact:true,terminal:$pass.terminal}
      else
        ($ref.home_period+4) as $start | $ref.third_period as $end
        | $pass.job_value_entry_receipt as $receipt
        | [ $receipt.lookups[] | select(.index==$end or .index==($end+1)) ] as $release
        | require($receipt.status=="selected" and $receipt.operator=="Entry::Next"
             and $receipt.index==$start and $receipt.connector_index==($start-1)
             and $receipt.source==$ref.sources.job.start
             and $receipt.selected_span==[$ref.sources.job.start,$ref.sources.job.period];
             "no verified physical entry on "+.id)
        | require($pass.reply[:($end+1)]==$ref.expected[:($end+1)]
             and all(range($start;$end+1); . as $i | source_at($pass;$i)==$ref.copy[$i]);
             "wrong value or period address on "+.id)
        | require(($release|length)==2 and $release[0].source==$ref.sources.job.period
             and $release[0].emitted==16 and $release[0].release_armed==true
             and $release[0].active_after==null and $release[1].active_before==null
             and $release[1].decision.release_pending==true
             and $release[1].decision.incoming_cursor==$ref.sources.job.period
             and $release[1].emitted==$pass.reply[$end+1];
             "verified post-period lookup missing on "+.id)
        | ($pass.reply==$ref.expected and $pass.terminal=="eos") as $exact
        | require(if $exact then $release[1].emitted==1
                  else (($pass.terminal=="cap" and ($pass.reply|length)==48 and $pass.reply[-1]!=1)
                      or ($pass.terminal=="eos" and $pass.reply[-1]==1 and ($pass.reply|length)>($ref.expected|length)))
                       and $release[1].emitted==617 and $release[1].source==null
                       and $release[1].ladder_winner.ladder_copy_source==(($ref.prompt|length)+$ref.first_period+1)
                  end; "archived release control failed on "+.id)
        | {id,action:"job",entry:$receipt.source,source_period:$release[0].source,
           reply_period:$end,post_lookup:$release[1].index,post_token:$release[1].emitted,
           ladder_copy_source:$release[1].ladder_winner.ladder_copy_source,exact:$exact,
           terminal:$pass.terminal}
      end
  ] as $rows
| require(([$rows[]|select(.action=="job")]|length)==32
       and ([$rows[]|select(.action=="job" and .exact)]|length)==4
       and ([$rows[]|select(.action=="stop" and .exact)]|length)==32; "archived calibration mismatch")
| {cases:($rows|length), repeated_job_traversals:32, post_period_lookups:32,
   repeated_job_exact:4,repeated_job_overflow:28,
   repeated_job_capped:([$rows[]|select(.action=="job" and .terminal=="cap")]|length),
   repeated_job_late_eos:([$rows[]|select(.action=="job" and .terminal=="eos" and (.exact|not))]|length),
   two_sentence_exact:32,rows:$rows}
