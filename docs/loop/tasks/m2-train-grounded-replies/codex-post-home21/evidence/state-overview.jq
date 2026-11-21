def freq(f):map(f)|group_by(.)|map({value:.[0],n:length});
{submitted:length,raw_form_comparison:(freq([.wording,(.raw_forms[0]==.raw_forms[1]),(.promoted_forms[0]==.promoted_forms[1])])),
 reach:freq([.wording,.entered]),
 reached:(map(select(.paired_release!=null))|group_by(.wording)|map({
 wording:.[0].wording,n:length,forms:freq(.paired_release.forms_equal),history:freq(.paired_release.history_equal),
 histories_on_the_way:freq(.paired_release.reply_histories_equal),prefix:freq(.paired_release.emitted_prefix_equal),
 ahead:freq(.paired_release.ahead),ahead_in_changed_part:freq(.paired_release.ahead_inside_changed_span),
 emitted_from_extra_clause:freq(.paired_release.third_edit_source_reads|length),mask:freq(.paired_release.mask_equal),
 retry_flags_equal:freq(.paired_release.retry_and_miss_flags_equal),without_tail:freq(.paired_release.keys_equal_without_tail),query_keys:freq(.paired_release.keys_equal),keys_differ_at:freq(.paired_release.key_positions_different),
 actions:freq([.paired_release.stop_action,.paired_release.third_action])}))}
