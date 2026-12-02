def need($ok; $message): if $ok then . else error($message) end;

map(
  .id as $id
  | .job[3:-1] as $job
  | .home[3:-1] as $home
  | $job[0] as $token
  | ($pieces[0][$token]|implode) as $piece
  | need(.job[:3] == [2997,1541,435] and .home[:3] == [617,2097,315] and
         .job[-1] == 16 and .home[-1] == 16 and
         ($job|length) >= 2 and ($home|length) >= 2 and
         $token == $home[0] and ($piece|test("^ [a-z]+$")) and
         $job != $home; "missing blind lexical same-token foil for "+$id)
  | [range(1; ([($job|length),($home|length)]|min)) as $i |
      select($job[$i] != $home[$i]) | $i][0] as $offset
  | need($offset != null; "values diverge only after a period for "+$id)
  | {id:$id,token:$token,piece:$piece,first_differing_offset:$offset,job_ids:$job,home_ids:$home}
)
