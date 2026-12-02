map({
    wording,
    stop:(.stop.token_ids | length),
    continue:(.continue.token_ids | length)
}) | . as $rows |
{
    pairs:length,
    shorter_continue:(map(select(.continue < .stop))|length),
    equal_length:(map(select(.continue == .stop))|length),
    longer_continue:(map(select(.continue > .stop))|length),
    by_wording:(group_by(.wording) | map({wording:.[0].wording,pairs:length,stop:(map(.stop)|unique),continue:(map(.continue)|unique)}))
} | select(.pairs==128 and .shorter_continue==64 and .longer_continue==64 and .equal_length==0)
