def n(f): map(select(f))|length;
def hist: group_by(.)|map({value:.[0],rows:length});
def summarize($arm;$pass):
 {arm:$arm,pass:$pass,rows:length,retry:n(.[$arm].retry),released:n(.[$arm][$pass].release_verified),
  pointer:n(.[$arm][$pass].scope.read.entry==[2,7,0,0,0]),literal:n(.[$arm][$pass].scope.read.entry==[1,0,0,0,1541]),
  winners:([.[]|.[$arm][$pass].scope|if .==null then null else {entry:.read.entry,emitted:.read.emitted} end]|hist),
  terminal:([.[]|.[$arm][$pass].terminal]|hist),
  errors:([.[]|.[$arm][$pass].first_wrong |select(.!=null)|{index,gold,emitted}]|hist),
  exact:n(.[$arm][$pass].exact),exact_stops:n(.intent=="stop" and .[$arm][$pass].exact),
  exact_continues:n(.intent=="continue" and .[$arm][$pass].exact),
  exact_pairs:(group_by(.pair)|n(length==2 and all(.[];.[$arm][$pass].exact)))};
def panels: [("native","reversed") as $a | ("first","returned") as $p | summarize($a;$p)];
{all:panels,by_ending:(group_by(.ending)|map({ending:.[0].ending,panels:panels})),
 by_frame_ending:(group_by([.wording,.ending])|map({wording:.[0].wording,ending:.[0].ending,panels:panels})),
 reply_changes:n(.native.returned.reply!=.reversed.returned.reply),wrong_changes:n(.native.returned.first_wrong.index!=.reversed.returned.first_wrong.index)}
