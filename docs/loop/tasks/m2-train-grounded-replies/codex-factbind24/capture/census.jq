def n(f): [.[]|select(f)]|length;
def stats:
 {rows:length,reached:n(.reached),first_eos:n(.first_stop=="eos"),first_cap:n(.first_stop=="max_tokens"),
  first_exhausted:n(.first_stop=="reader_exhausted"),
  answerable:n(.answerable),reached_answerable:n(.answerable and .reached),
  reached_missing:n((.answerable|not) and .reached),stock_exact:n(.answerable and .reached and .expected==.stock_reply),
  second_eos:n(.stock_stop=="eos"),second_cap:n(.stock_stop=="max_tokens"),second_exhausted:n(.stock_stop=="reader_exhausted"),
  missing_no_emission:n((.answerable|not) and .reached and .stock_reply==[]),missing_eos_only:n((.answerable|not) and .reached and .stock_reply==[1])};
.rows | {total:stats,by_role:group_by(.role)|map({role:.[0].role}+stats),
   wording:group_by([.conditions.declaration_family,.conditions.question_family])|map({declaration:.[0].conditions.declaration_family,question:.[0].conditions.question_family}+stats),
   availability:group_by([.conditions.availability,.role])|map({availability:.[0].conditions.availability,role:.[0].role}+stats)}
