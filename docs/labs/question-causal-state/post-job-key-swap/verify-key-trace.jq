def first_key: [0,0,1432216,339111936,0,0,0,1];
def second_key: [0,0,1432256,33558528,0,0,0,1];
def reciprocal:
  if . == first_key then second_key
  elif . == second_key then first_key
  else null
  end;
def lookup_ok($mode):
  . as $observation
  | .key_swap as $key
  | ($key.native_key | reciprocal) as $other
  | ($key.mode == $mode)
  and ($key.native_key | length == 8)
  and ($key.effective_key | length == 8)
  and ($observation.selector.history == $key.effective_key)
  and ($observation.inventory.history == $key.effective_key)
  and ($key.applied == ($key.effective_key != $key.native_key))
  and (
    if $key.status == "known" then
      ($other != null)
      and ($key.effective_key ==
        (if $mode == "swap" then $other else $key.native_key end))
    elif $key.status == "unknown" then
      ($other == null) and ($key.effective_key == $key.native_key)
    elif $key.status == "uncopied" then
      ($key.effective_key == $key.native_key)
    else false
    end
  );

([.[].baseline.passes[]] | length > 0)
and all(.[].baseline.passes[].post_job // empty; lookup_ok($mode))
