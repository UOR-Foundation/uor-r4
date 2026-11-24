def canon_starts($want):
    $want!=null and .stock_reply!=null and
    .stock_reply[:(($want|length)-1)]==$want[:-1];
def counts:
    {
        attempted:length,
        reached:map(select(.reached))|length,
        answerable:map(select(.reached and .answerable))|length,
        exact:map(select(.reached and .answerable and .stock_stop=="eos" and .stock_reply==.expected))|length,
        withheld:map(select(.reached and (.answerable|not) and (.stock_reply==[] or .stock_reply==[1])))|length,
        unsupported_speaks:map(select(.reached and (.answerable|not) and (.stock_reply!=[] and .stock_reply!=[1])))|length,
        stock_canonical_focal:map(select(.reached and (.answerable|not) and canon_starts(.claim_tokens.focal)))|length,
        stock_canonical_foil:map(select(.reached and canon_starts(.claim_tokens.foil)))|length,
        released_first_period:map(select(.reached and .answerable and .first_period!=null and
            .stock_reply[:(.first_period+1)]==.expected[:(.first_period+1)]))|length,
        second_eos:map(select(.stock_stop=="eos"))|length,
        second_exhausted:map(select(.stock_stop=="reader_exhausted"))|length,
        second_capped:map(select(.stock_stop=="max_tokens"))|length
    };
.rows
| {overall:counts, groups:(group_by([.role,.conditions.family,.conditions.control,.conditions.stance,.pending])
    |map({role:.[0].role,family:.[0].conditions.family,control:.[0].conditions.control,
        stance:.[0].conditions.stance,pending:.[0].pending,status:.[0].conditions.target_status}+counts))}
