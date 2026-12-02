# Choose two paired witnesses after scoring. Use the first sorted ID in each
# class with a positive authenticated under padded legacy when available.
def index: INDEX(.[]; .id);
def words($steps):
  [$steps | to_entries[] |
    select(.value.words[0]==2 or (.value.words[0]==4 and .value.words[9]==4294967295)) |
    {offset:.key, kind:.value.words[0], token:.value.words[3], source:.value.words[4],
     period:.value.words[5], cursor:.value.words[9]}];
def view($id; $reference; $off; $on; $stock; $off_trace; $on_trace):
  $reference[$id] as $ref |
  {id:$id,qualifier:$ref.qualifier,command:$ref.command,label:$ref.admission,
   expected_ids:$ref.expected,
   stock:$stock[$id].later,
   legacy:($off[$id] | {later,take,returned:.returned|{error,exact,auth},steps:words($off_trace[$id].record.turns[1].role_action_trace.steps // [])}),
   admitted:($on[$id] | {later,take,selected,explicit,no_match,returned:.returned|{error,exact,auth},
     steps:words($on_trace[$id].record.turns[1].role_action_trace.steps // [])})};
($ref[0]|index) as $reference |
($legacy[0]|index) as $off | ($admit[0]|index) as $on |
($stock[0]|index) as $stock |
($legacy_trace|index) as $off_trace | ($admit_trace|index) as $on_trace |
[$geometry[0].pairs | sort_by(.pair) | .[] |
 {pair:., priority:(if $off[.positive].returned.auth then 0 else 1 end)}] |
group_by(.pair.targets) |
map(sort_by([.priority,.pair.pair]) | .[0].pair) |
map(. as $pair |
 {geometry:$pair, positive:view($pair.positive;$reference;$off;$on;$stock;$off_trace;$on_trace),
   negative:view($pair.negative;$reference;$off;$on;$stock;$off_trace;$on_trace)})
