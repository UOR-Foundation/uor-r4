# The stock client calls its length cap max_tokens. The issued-grade rows keep that label.
. as $rows |
{issued:($rows|length),attempted:([$rows[]|select(.stock!=null)]|length),
 literal_exact:([$rows[]|select(.stock.literal_exact==true)]|length),
 capped:([$rows[]|select(.stock.terminal=="max_tokens" or .stock.terminal=="cap")]|length),
 terminals:([$rows[].stock.terminal | select(.!=null)] |
   group_by(.) | map({label:.[0],rows:length}))}
