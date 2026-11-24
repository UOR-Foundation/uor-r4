def groups(key):
  group_by(key)|map({key:(.[0]|key),rows:length});
{cap:21,rows:length,
 finish_before_cap:([.[]|select(.gold_length<21)]|length),
 finish_at_cap:([.[]|select(.gold_length==21)]|length),
 longer_than_cap:([.[]|select(.gold_length>21)]|length),
 length_distribution:groups(.gold_length),
 first_missing_after_exact_prefix:groups(.first_missing_token_if_exact_capped),
 by_instruction:group_by([.owed,.terminal_action])|map({
   owed:.[0].owed,terminal_action:.[0].terminal_action,
   fits:([.[]|select(.gold_fits_cap)]|length),longer:([.[]|select(.gold_fits_cap|not)]|length),
   lengths:(map(.gold_length)|unique)})}
