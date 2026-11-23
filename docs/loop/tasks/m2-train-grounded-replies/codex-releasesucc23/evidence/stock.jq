($ref[0]|INDEX(.id)) as $g | ($cond[0]|INDEX(.id)) as $c |
[.rows[]|. as $row|$g[.id] as $ref|
 {cohort:(if $c[.id].preserved_successor then "preserved_successor" else $c[.id].condition end),
  determinate:($ref.gold!=null),eos:(.ordinary_reply[-1]==1),exact:(.ordinary_reply==$ref.gold)}] |
def report:{rows:length,returned_eos:(map(select(.eos))|length),determinate:(map(select(.determinate))|length),exact:(map(select(.exact))|length)};
{all:report,bound:(map(select(.cohort=="bound"))|report),witness:(map(select(.cohort=="preserved_successor"))|report)}
