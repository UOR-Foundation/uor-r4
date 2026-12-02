.rows | {reached:([.[]|select(.reached)]|length),
 empty_strata:(group_by([.role,.conditions.availability])|map(select(all(.[];.reached|not))|[.[0].role,.[0].conditions.availability]))}
| .+{activate:(.reached<96 or (.empty_strata|length)>0)}
