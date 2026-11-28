# Static upper bounds for any deterministic function of the last k input IDs.
group_by(.pair) as $pairs |
if length != 178 or ($pairs|length)!=89 or
   any($pairs[]; length!=2 or (map(.side)|sort)!=["A","B"] or .[0].expected[0]==.[1].expected[0])
then error("wrong roster or common answer identity") else . end |
. as $rows |
[1,2,4,8,12,16,24,32,64,128,256,512,1024] | map(. as $k |
    ([$pairs[] | select(.[0].prefix[-$k:] == .[1].prefix[-$k:])] | length) as $ties |
    {suffix_ids:$k, identical_pair_inputs:$ties,
     max_both_correct_pairs:(89-$ties),
     max_correct_sides:($rows|group_by(.prefix[-$k:])|map(group_by(.expected[0])|map(length)|max)|add)})
