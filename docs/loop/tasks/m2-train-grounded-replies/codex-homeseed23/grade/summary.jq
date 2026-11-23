def n(f): map(select(f))|length;
def hist(f): group_by(f)|map({value:(.[0]|f),n:length});
def attempts:
  {count:length,emitted_eos:n(.emitted_eos),literal_exact:n(.literal_exact),physical_exact:n(.physical_exact),
   terminals:hist(.terminal),handoff:hist(.handoff.status),proposal:hist(.handoff.seed.status),
   first_bad_text:hist(.literal_first_wrong.index),first_bad_address:hist(.source_first_wrong.index),
   first_bad_text_or_address:hist(.physical_first_wrong.index)};
def totals:
  {rows:length,read_accepted:n(.locator.status=="accepted"),generated:n(.attempts!=[]),retries:n(.retry==true),
   first:(map(.attempts[0]|select(.!=null))|attempts),
   returned:(map(.attempts[-1]|select(.!=null))|attempts),
   all_attempts:([.[].attempts[]]|attempts)};
def group(f): group_by(f)|map({condition:(.[0]|f),counts:totals});
def paired:
  group_by(.pair)|{pairs:length,both_text_exact:n(all(.[];.attempts[-1].literal_exact==true)),
    both_source_exact:n(all(.[];.attempts[-1].physical_exact==true))};
def witness:
  {id,assertion,competitor,terminal,condition,home,foil,job,home_text,foil_text,expected_reply,locator:.locator.admitted_start,
   attempts:[.attempts[]|{terminal,decoded_reply,literal_exact,physical_exact,first_bad_text:.literal_first_wrong,
       first_bad_address:.source_first_wrong,first_bad_text_or_address:.physical_first_wrong,handoff}]};
{overall:totals,by_terminal:group(.terminal),by_foil:group(.competitor),by_terminal_and_foil:group([.terminal,.competitor]),
 by_assertion:group(.assertion),paired:paired,
 witnesses:(group_by([.competitor,.terminal,.attempts[-1].physical_exact])|map(.[0]|witness))}
