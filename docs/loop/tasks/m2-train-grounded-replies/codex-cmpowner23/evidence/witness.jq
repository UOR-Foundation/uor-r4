($c[0]|INDEX(.id)) as $cases|($gold|INDEX(.id)) as $right|($foil|INDEX(.id)) as $wrong|
def brief:{gate:.gate_offset,command:.signed_binding,owned:.intended_owned,source:.field_source,applied:.tuple.applied_result,
  consumed,after:.first_after_gate,first_wrong:.wrong,exact:.exact_physical};
def example:
  .id as $id|{id,clause:($cases[$id].clauses[]|select(.activity=="primary")|.spans.clause.text),right:$right[$id],foil:$wrong[$id],
  arms:(.arms|map_values(last|brief))};
{omit_to_eos:first(.[]|select(.condition=="bound" and .carrier=="held_a" and .expected_tuple.relation=="at_least"
   and .expected_tuple.target==1 and .arms.baseline[-1].wrong[1]==1 and .arms.both[-1].exact_physical)|example),
 later:first(.[]|select(.condition=="bound" and .carrier=="held_b" and .expected_tuple.relation=="at_least"
   and .arms.baseline[-1].wrong!=null and .arms.both[-1].wrong!=null and
     .arms.both[-1].wrong[0]>.arms.baseline[-1].wrong[0])|example)}
