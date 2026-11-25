# Join the exact first native stop IDs to the same requests in every arm.
# A preserved stop must be exact on both of its own attempts and actually retry.
[.[]|select(.arm=="native" and .completion=="stop" and .retry and .first.exact)|.id] as $native_ids |
if ($native_ids|unique|length)!=($native_ids|length) then error("duplicate native id") else . end |
group_by(.arm) | map(. as $rows |
  (map(select(.id as $id|$native_ids|index($id)!=null))) as $same |
  if ($same|length)!=($native_ids|length) then error("missing matched native stop") else
    {arm:$rows[0].arm,eligible:($same|length),
     first_exact:([$same[]|select(.first.exact)]|length),
     returned_exact:([$same[]|select(.returned.exact)]|length),
     preserved_on_real_retry:([$same[]|select(.retry and .first.exact and .returned.exact)]|length),
     lost_on_real_retry:([$same[]|select(.retry and .first.exact and (.returned.exact|not))]|length),
     returned_exact_outside_set:([$rows[]|select(.completion=="stop" and .returned.exact)|
       select(.id as $id|$native_ids|index($id)==null)]|length),
     members:[$same[]|{id,pair,wording,first_exact:.first.exact,returned_exact:.returned.exact,retry}]}
  end)
