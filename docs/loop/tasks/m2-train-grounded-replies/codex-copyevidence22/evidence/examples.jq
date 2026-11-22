($manifest[0]|INDEX(.id)) as $rows|
($vocab[0].model.vocab|to_entries|INDEX(.value)) as $v|
def piece($id):if $id!=null then $v[($id|tostring)].key else null end;
def error_text:if .==null then null else .+{expected_piece:piece(.expected),actual_piece:piece(.actual)} end;
def witness: if .==null then null else {index,source,token,incoming_cursor,presented_source,presented_token,presented_cursor,outcome} end;
sort_by(.pair,.intent) | group_by([.ending,.intent,.arms.both.passes[0].exact,.arms.both.retry])|
map(first|. as $r|$rows[.id] as $m|
 {id,pair,intent,ending,job:$m.job_value,home:$m.home_value,first_wrong:(.arms.both.passes[0].error|error_text),
  baseline_returned:(.arms.baseline.passes[-1].error|error_text),
  both_returned:(.arms.both.passes[-1].error|error_text),received_is:.arms.both.passes[0].is_source,baseline_error_source:.arms.baseline.passes[-1].error_source,both_error_action:.arms.both.passes[-1].error_action,both_error_source:.arms.both.passes[-1].error_source,
  entry:(.arms.both.passes[0].copy_evidence.entry|witness),
  rival:(.arms.wrong.passes[0].copy_evidence.entry|witness),reads:.arms.both.passes[0].copy_steps,
  advances:[.arms.both.passes[0].copy_evidence.advance[]?|witness],
  stale:[.arms.stale.passes[0].copy_evidence.advance[]?|witness],
  period:.arms.both.passes[0].release,remaining:.arms.both.passes[0].first_unresolved})
