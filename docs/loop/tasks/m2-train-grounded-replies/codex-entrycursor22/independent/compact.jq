def arm:
  {rows,retries,first_exact,retained_exact,first_entry,first_direct,first_direct_released,
   retained_direct,retained_direct_released,first_terminals,retained_terminals,
   first_errors:(.first_errors|group_by([.value.index,.value.action])|
     map({index:.[0].value.index,action:.[0].value.action,rows:(map(.rows)|add)})),
   retained_errors:(.retained_errors|group_by([.value.index,.value.action])|
     map({index:.[0].value.index,action:.[0].value.action,rows:(map(.rows)|add)}))};
def view:
  {baseline:(.baseline|arm),direct:(.direct|arm),paired};
{matched:{overall:(.matched.overall|view),pairs:.matched.pairs,
  endings:[.matched.endings[]|{ending,pairs} + view]},
 crossed:{overall:(.crossed.overall|view),pairs:.crossed.pairs},
 fixed:[.fixed[]|{state} + view]}
