def middle: sort | if length%2==1 then .[length/2|floor] else (.[length/2-1]+.[length/2])/2 end;
def counts: {
  sides:length, exact:map(select(.gap>0))|length,
  tied_for_first:map(select(.gap==0))|length, strictly_lost:map(select(.gap<0))|length,
  unsaturated:map(select(.gap<64))|length,
  median_rank:map(.rank)|middle, median_gap:map(.gap)|middle
};
def obj: {
  both_strict:group_by(.pair)|map(select(length==2 and all(.[];.gap>0)))|length,
  strict_sides:map(select(.gap>0))|length, tied_sides:map(select(.gap==0))|length,
  clipped_margin:map([64,([-64,.gap]|max)]|min)|add
};
if length==0 or (length%2)!=0 or (map(.unique_paired_geometries)|unique|length)!=1
   or any(group_by(.pair)[];map(.side)!=[0,1] or (map(.family)|unique|length)!=1)
then error("incomplete or incomparable physical cases") else
  {pairs:length/2,unique_paired_geometries:.[0].unique_paired_geometries,all:counts,objective:obj,
   per_side:group_by(.side)|map({side:.[0].side}+counts),
   families:group_by(.family)|map({family:.[0].family,objective:obj,
     per_side:group_by(.side)|map({side:.[0].side}+counts)})}
end
