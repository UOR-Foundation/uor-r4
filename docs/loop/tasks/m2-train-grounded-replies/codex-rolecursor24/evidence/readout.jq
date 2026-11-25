def short:
  {wrong:.first_wrong, steps, exact, stop,
   first_source:(.units[0] |
     if . == null then null else
       {expected:.expected_addresses,observed:[.reads[].address],entry,through_period,opener_correct,
        equal_id_wrong_address,false_transfer} end)};
def arm_readout:
  {retry,first:(.first|short),returned:(.returned|short),
   first_id:.reply[0],form:.role_acquisition.acquired_form};
.[]|{id,pair,style,role,wording,fact,order,swap,expected_text,
     baseline:(.baseline|arm_readout),role:(.role_only|arm_readout),
     cursor:(.cursor_only|arm_readout),combined:(.combined|arm_readout)}
