def pass:
  {
    armed:(.job_copy.mode == "direct"),
    entry:(first(.steps[] | select(.action == "job_value_user") | .index) // null),
    physical:{
      steps,
      exhaustion, opening_reads, job_copy, job_value, job_is, home_entry, home_gate, home_span,
      fourth_home, form_order, form_lookup, third_period, home_handoff, home_release_lookup,
      assistant_next, post_job, post_home_probe, job_carry, job_advance, release_pending_at_end,
      terminal, empty_read, retry_policy, reply, discarded, unresolved_missed, copy_evidence, is_witness,
      missed, miss_events
    }
  };

sort_by(.id)[] | {id,prompt,route:.baseline.form_route,passes:[.baseline.passes[] | pass]}
