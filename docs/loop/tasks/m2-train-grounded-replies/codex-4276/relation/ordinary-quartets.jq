def n($rows; f): [$rows[]|select(f)]|length;
def strict($arm): all(.members[]; if .expected=="take" then .observed[$arm].chose_take
    else .observed[$arm].explicit_stock_defer end);
def exact($arm): all(.members[]; if .expected=="take" then .observed[$arm].returned.original_source_exact_through_eos
    else (.observed[$arm].explicit_stock_defer and .observed[$arm].returned.exact_through_eos) end);
def found($groups):
    {groups:($groups|length),
     arms:(["matched","displaced","joint","signed"]|map(. as $arm | {key:$arm,
        value:{strict:n($groups;strict($arm)), exact:n($groups;exact($arm)),
            strict_gained:n($groups;strict($arm) and (strict("joint")|not)),
            strict_lost:n($groups;(strict($arm)|not) and strict("joint"))}})|from_entries)};
(INDEX(.rows[];.id)) as $observed |
[$reference[0][]| . as $row |
    {family,family_id,fact,order,wrapper,requested_role,requested_horizon,placement,expected:.admission,id,
     observed:$observed[$row.id].results}] |
group_by([.family_id,.fact,.order,.wrapper,.requested_role,.requested_horizon]) |
map(if length!=4 or (map([.placement,.expected])|unique|length)!=4 or any(.[];.observed==null)
    then error("incomplete ordinary relation quartet")
    else {family:.[0].family,wrapper:.[0].wrapper,members:.}
    end) |
if length!=128 then error("wrong ordinary relation quartet census") else . end |
. as $groups |
{total:found($groups),
 wrappers:($groups|group_by(.wrapper)|map({wrapper:.[0].wrapper}+found(.))),
 families:($groups|group_by([.family,.wrapper])|map({family:.[0].family,wrapper:.[0].wrapper}+found(.)))}
