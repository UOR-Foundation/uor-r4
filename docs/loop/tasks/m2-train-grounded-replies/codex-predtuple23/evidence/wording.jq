($conditions[0]|INDEX(.id)) as $cases |
def condition_text($arm):
  $cases[$arm.id].clauses[]|select(.activity=="primary")|.spans.clause.text;
def quote_row:
  . as $arm|{id,clause:condition_text($arm),carrier,target,relation,requested,
     tuple:.native.tuple,prior:{read:.prior.read,wrong:.prior.wrong},
     native:{read:.native.read,wrong:.native.wrong},correct:{read:.correct.read,wrong:.correct.wrong}};
{separating:(.separating|map(quote_row)),missed:(.missed|map(quote_row)),
 gained:(.gained|if .==null then null else quote_row end),later:(.later|if .==null then null else quote_row end)}
