# Compare the separately labeled addresses to the roles and text independently re-tokenized/decoded from stock transcripts.
($labels[0]|INDEX(.id)) as $l |
(map(.id)|sort)==($labels[0]|map(.id)|sort) and all(.[];
 . as $w | $l[.id] as $a |
 [$a.job_at,$a.job_token,$a.is_at,$a.is_token,$a.value_at,$a.value_token,$a.neutral_is_at,$a.neutral_is_token,$a.current_user,$a.neutral_bounds]==
 [$w.opener.job_at,1541,$w.opener.is_at,435,$w.job[0],$w.prompt[$w.job[0]],$w.opener.neutral_is_at,435,$w.current_user,[$w.opener.neutral_bounds[0],($w.opener.neutral_bounds[1]+1)]])
