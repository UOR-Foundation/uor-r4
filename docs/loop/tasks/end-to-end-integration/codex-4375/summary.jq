def tally(f): map(select(f))|length;
def group_score: {
    rows:length, stops_exact:tally(.condition=="stop" and .exact),
    continues_exact:tally(.condition=="continue" and .exact),
    continue_emitted_content:tally(.condition=="continue" and .continued),
    continue_first_id:tally(.condition=="continue" and .release_correct),
    stop_first_id:tally(.condition=="stop" and .release_correct),
    pairs: (group_by(.pair) | map(
        if length!=2 or map(.condition)!=["stop","continue"] then error("incomplete pair") else
        {pair:.[0].pair,strict:all(.[];.release_correct),exact:all(.[];.exact),flip:(.[0].actual!=.[1].actual)} end)),
    exact:tally(.exact)
};
if any(.[]; (.verified!= (.rows|length))) then error("capture incomplete") else
    map(.rows[]) | group_by(.split) | map({key:.[0].split,value:group_score})|from_entries end
