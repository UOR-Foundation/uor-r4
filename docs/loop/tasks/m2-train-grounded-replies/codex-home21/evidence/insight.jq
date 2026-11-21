def distrib(f): map(f)|group_by(.)|map({x:.[0],n:length});
def pieces: distrib({expected:.first_wrong.rebase.expected_piece,actual:.first_wrong.rebase.actual_piece});
{classes:(group_by([.intent,.wording])|map({intent:.[0].intent,wording:.[0].wording,n:length,
 eligible:map(select(.home_entry.rebased))|length,offsets_before:distrib(.first_wrong.inherited.first),offsets_after:distrib(.first_wrong.rebase.first),pieces:pieces})),
 active_after:(map(select(.home_entry.rebased and .intent=="continue"))|{n:length,move:distrib(.first_wrong.rebase.first-.first_wrong.inherited.first),prefix_address_lengths:distrib(.contiguous_value_tokens),
 next_kinds:distrib(.actual_trajectory[1].kind),terminal_sources:distrib(. as $r | .actual_trajectory[] | select(.index==$r.first_wrong.rebase.first)|{kind,source}),pieces:pieces}),
 example:([.[]|select(.intent=="continue" and .home_entry.rebased)][0]|{id,wording,job,home,home_entry,home_span,first_wrong,inherited_reply,rebase_reply,actual_trajectory:.actual_trajectory[:11]})}
