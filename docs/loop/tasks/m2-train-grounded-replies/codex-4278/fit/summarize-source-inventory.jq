def counts(get):
  group_by(get) | map({key: (.[0] | get | tostring), value: length}) | from_entries;
def scope_group:
  {
    enrolled: length,
    available: (map(select(.diagnostic.source_candidates > 0)) | length),
    rank: counts(.diagnostic.source_rank),
    gold_defer: (map(select(.gold_take == false)) | length),
    false_take: (map(select(.diagnostic.false_take)) | length),
    false_take_with_gold_available: (map(select(.diagnostic.false_take and .diagnostic.source_candidates > 0)) | length)
  };
def action_group:
  {
    enrolled: length,
    available: (map(select(.diagnostic.source_candidates > 0)) | length),
    source_rank: counts(.diagnostic.source_rank),
    source_and_gold_class_rank: counts(.diagnostic.source_and_gold_class_rank),
    class_correct: (map(select(.diagnostic.class_correct)) | length)
  };
def per_case(get; summarize):
  group_by(get) | map({key: (.[0] | get | tostring), value: summarize}) | from_entries;
{
  scope: (
    map(select(.field == "scope"))
    | scope_group + {
      by_scope_mention_order: per_case(.scope_mention_order; scope_group),
      by_fold: per_case(.fold; scope_group)
    }
  ),
  first_role: (
    map(select(.field == "first_role"))
    | action_group + {
      by_scope_mention_order: per_case(.scope_mention_order; action_group),
      by_role_mention_order: per_case(.diagnostic.role_mentions_desired_first; action_group)
    }
  ),
  pending: (
    map(select(.field == "pending"))
    | action_group + {by_scope_mention_order: per_case(.scope_mention_order; action_group)}
  )
}
