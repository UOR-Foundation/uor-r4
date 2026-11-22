def arm:
  map({pass,discarded,terminal,exact,boundary,next,first_wrong,first_wrong_after_target});
([.[0][] | select(.intent=="stop")]+[.[1][] | select(.intent=="continue")]) |
group_by([.intent,.ending,.native[-1].exact,.successor[-1].exact,.literal[-1].exact,
     .native[-1].next.emitted_source.role,.successor[-1].next.emitted_source.role,.literal[-1].next.emitted_source.role]) |
map({n:length,example:(sort_by(.id)|first|
  {id,intent,ending,pair,native:(.native|arm),successor:(.successor|arm),literal:(.literal|arm)})})
