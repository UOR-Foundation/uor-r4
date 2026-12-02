# Apply to one complete prediction at a time. Keep each distinct native step once.
def arms: ["baseline", "nothing", "home"];
def pack:
  . as $p |
  [arms[] as $a | $p[$a].passes[].steps[]] | unique as $steps |
  ($steps | to_entries | map({key:(.value|tojson),value:.key}) | from_entries) as $index |
  reduce arms[] as $a ($p;
    .[$a] |= (del(.steps,.reply) | .passes |= map(.steps |= map($index[tojson])))) |
  .step_columns = ([$steps[] | keys_unsorted[]] | unique) |
  .step_columns as $cols |
  .step_table = [$steps[] as $s |
    if ($s|keys) != $cols then error("heterogeneous native steps")
    else [$cols[] as $k | $s[$k]] end];
def unpack:
  .step_columns as $cols |
  [.step_table[] as $s | reduce range($cols|length) as $i ({}; .[$cols[$i]]=$s[$i])] as $steps |
  del(.step_columns,.step_table) |
  reduce arms[] as $a (.;
    .[$a] |= (.passes |= map(.steps |= map($steps[.])) |
      . + {reply:.passes[-1].reply,steps:.passes[-1].steps}));
if $mode=="pack" then pack elif $mode=="unpack" then unpack
else error("expected pack or unpack") end
