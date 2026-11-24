($blind[0].rows|INDEX(.id)) as $b |
($rival[0].rows|INDEX(.id)) as $d |
(.rows[0].pair) as $pair |
.rows |= map(select(.pair==$pair) |
  ($b[.id].prompt) as $tape |
  ($d[.id].decoy_opener_index) as $decoy |
  .prompt=$tape |
  .opener={id,decoy_opener_index:$decoy,decoy_successor_index:($decoy+1),
    decoy_successor_token_id:$tape[$decoy+1],assistant_opener_index:($tape|length),
    assistant_successor_index:(($tape|length)+1),assistant_successor_token_id:.expected[1]})
