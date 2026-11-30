def counts($key):
    [range(0;5) as $k | map(select(.[$key] == $k)) | length]
    + [map(select(.[$key] == null)) | length];
def first($key):
    map(select(.[$key] == null)) | first | if . then {offset, target} else null end;
def early($key):
    map(select(.offset < 2) | .[$key]);
def row_summary: {
    canonical_min_edits: counts("canonical_min_edits"),
    compatible_min_edits: counts("compatible_min_edits")
};
group_by(.arm) | map({
    arm: .[0].arm,
    prefixes: row_summary,
    articles: (group_by(.article) | map({
        article: .[0].article,
        prefixes: row_summary,
        turns: (group_by([.supported, .variant]) | map(sort_by(.offset) | {
            supported: .[0].supported,
            variant: .[0].variant,
            target_ids_including_eos: length,
            first_two_target_ids: map(select(.offset < 2) | .target),
            first_two_canonical_min_edits: early("canonical_min_edits"),
            first_two_compatible_min_edits: early("compatible_min_edits"),
            first_canonical_barrier: first("canonical_min_edits"),
            first_canonical_prefix_without_compatible_winner: first("compatible_min_edits")
        }))
    }))
}) | {minimum_bins: [0,1,2,3,4,"unreachable"], arms: .}
