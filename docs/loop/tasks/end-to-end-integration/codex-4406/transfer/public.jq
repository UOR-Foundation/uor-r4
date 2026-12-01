{schema,status,primary_seal_sha256,held_seal_sha256,panel_seal_sha256,
 permutation_sha256:(.permutation_source_sha256 |
   if type == "string" and test("^[0-9a-f]{64}$") then . else error("missing or invalid permutation source SHA-256") end),
 arms: [.arms[]|{arm,checkpoint_sha256,assignments:(.rows|group_by(.assignment)|map({assignment:.[0].assignment,
  teacher_sites:([.[].boundaries[]]|length),
  fit_elections:([.[].boundaries[]|select(.fit.rank==1)]|length),
  wording_elections:([.[].boundaries[]|select(.held.rank==1)]|length),
  first_errors:[.[]|{source_id,offset:.first_held_error.offset,rank:.first_held_error.held.rank,
  training_wording_rank:.first_held_error.fit.rank,winner:.first_held_error.held.winner,target:.first_held_error.target,
  first_failed_election:.first_held_error.held_failure_stage,
  fit_coarse_gap:.first_held_error.fit.coarse_gap,wording_coarse_gap:.first_held_error.held.coarse_gap,
  wording_fine_gap:.first_held_error.held.fine_gap,wording_rank_shift_from_frozen:.first_held_error.held_acquired_vs_frozen.rank}]}))}]}
