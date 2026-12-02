($labels[0]|INDEX(.id)) as $l |
all(.[]; . as $w | $l[.id] as $a |
 $w.home.value_start as $value |
 $a.assistant_bounds==[$w.assistant[0],($w.assistant[1]+1)] and
 [$a.assistant_you_at,$a.assistant_live_at,$a.assistant_in_at]==[($w.assistant_live-1),$w.assistant_live,($w.assistant_live+1)] and
 $a.assistant_you_at>=$w.assistant[0] and $a.assistant_in_at<$w.assistant[1] and
 $w.prompt[$a.assistant_you_at:$a.assistant_in_at+1]==[617,2097,315] and
 [$a.user_live_at,$a.user_in_at]==[($value-2),($value-1)] and
 $a.user_assertion_bounds==[$w.home.declaration_start,($w.home.value_end+1)] and
 $a.user_live_at>=$w.current_user[0] and $a.user_in_at<$w.current_user[1] and
 $w.prompt[$a.user_live_at:$value]==[2097,315])
