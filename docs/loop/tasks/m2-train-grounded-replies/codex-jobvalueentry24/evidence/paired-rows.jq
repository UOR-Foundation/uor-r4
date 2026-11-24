def outcome($p):
  {wrong:($p.wrong|if .==null then null else [.offset,.expected_text,.got_text] end),
   original_source_miss:($p.wrong_copy|if .==null then null else [.offset,.needed,.read] end),
   literal:$p.literal_exact,physical:$p.physical_exact,terminal:$p.terminal,
   observed_entry:[$p.entry.offset,$p.entry.word,$p.entry.source],
   observed_second:[$p.second.offset,$p.second.word,$p.second.source],
   job_period:($p.spans.job|if .==null then null else [.period.offset,.all_words,.all_reads,.after_period.word] end),
   home_period:($p.spans.home|if .==null then null else [.period.offset,.all_words,.all_reads,.after_period.word] end)};
def compare($p):{retries:$p.retries,first:outcome($p.first),returned:outcome($p.returned)};
($original[0]|INDEX(.id)) as $j | ($rival[0]|INDEX(.id)) as $h |
map(select(.action=="job")| . as $n |
  {id,pair,wording,job_text,home_text,original_job,original_home,expected_head,job_second,home_second,
   native:compare(.),job:compare($j[.id]),home:compare($h[.id])}) | sort_by(.id)
