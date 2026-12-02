([.[0][]|select(.intent=="stop")]+[.[1][]|select(.intent=="continue")]) |
group_by(.ending) |
map({ending:.[0].ending,
  block_assistant_same_retained_stream:([.[]|select(.block[-1].reply==.assistant[-1].reply)]|length),
  native_assistant_same_retained_stream:([.[]|select(.native[-1].reply==.assistant[-1].reply)]|length),
  block_failed_raw:([.[]|.block[-1]|select(.exact|not)|.downstream.decision.step|
      [.form,.kind,.source,.lookup_cursor]]|group_by(.)|map([.[0],length]))})
