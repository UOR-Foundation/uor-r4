($layout[0].rows|INDEX(.id)) as $old |
map({arm:.[0].arm,cohorts:(map(. + {class:$old[.id].predecessor_class}) | group_by(.class) |
 map({predecessor:.[0].class,n:length,exact_initial:map(select(.passes[0].physical))|length,
 exact_returned:map(select(.passes[-1].physical))|length,entered:map(select(.passes[-1].entered))|length}))})
