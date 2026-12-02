# Aggregate grader repair

Physical scoring and the joined attempt grades completed on the sealed FIT. The aggregate program evaluated each counting predicate against its input array before iterating through cases. This raised `Cannot index array with string "ordinary_eos"`. The failed summary file and its sealed program are retained.

The repair passes the predicate as a jq filter and applies it to each case. Wick reconstructs the original joined grade from the scored arms, compares the bytes, reproduces the sealed error, and uses the repaired counter for the aggregate. The FIT, candidate, prompts, traces, per-attempt grader, joins, and coverage checks are verified against their pinned sources. Replay uses the same recovery entry point with a clean sibling output and starts from the signed raw streams.
