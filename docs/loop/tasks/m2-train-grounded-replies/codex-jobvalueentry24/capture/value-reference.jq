def span($tape; $user; $source):
    ($source.start) as $start | ($source.period) as $period |
    if $user[0] <= $start and ($start+1) < $period and $period < $user[1]
       and $tape[$start:$period] == $source.ids and $tape[$period] == 16
       and $source.punctuation_token == 16
    then {start:$start, period:$period, ids:$tape[$start:($period+1)]}
    else error("invalid value or period address")
    end;

def describe($row):
    span($row.prompt; $row.user_ranges[1]; $row.sources.job) as $job |
    span($row.prompt; $row.user_ranges[1]; $row.sources.home) as $home |
    if $job.period < $home.start and $job.ids[0] == $home.ids[0] and $job.ids[1] != $home.ids[1] and
       ($row.expected|length) <= 48 and $row.expected[-1] == 1 and
       ($row.expected|.[3:($row.first_period+1)]) == $job.ids and
       ($row.expected|.[($row.first_period+4):($row.home_period+1)]) == $home.ids and
       (if $row.pending == "job" then
          ($row.expected|.[($row.home_period+4):($row.third_period+1)]) == $job.ids
        else true end)
    then {
        id:$row.id, pair:$row.pair, first_token:$job.ids[0], job:$job, home:$home,
        first_value_reply_offset:($row.home_period+4), second_value_reply_offset:($row.home_period+5)
    }
    else error("invalid source discriminator or reply reference for " + $row.id)
    end;

[.rows[] | select(.reached) | describe(.)] as $reached |
($reached | group_by(.pair)) as $pairs |
if all($pairs[]; length <= 2 and (map([.job,.home])|unique|length)==1) then
    {attempted:(.rows|length), reached:($reached|length),
     distinct_color_codes:([$reached[].first_token]|unique|length),
     length_combinations:([$reached[]|[(.job.ids|length),(.home.ids|length)] ]|unique),
     rows:$reached}
else error("physical fact spans differ between members of a pair")
end
