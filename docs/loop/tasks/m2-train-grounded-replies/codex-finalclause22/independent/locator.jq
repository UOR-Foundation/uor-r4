# A range is half-open and byte-based. Whitespace is the ASCII Rust byte predicate.
def ws: .==32 or .==9 or .==10 or .==12 or .==13;
def trimmed($bytes;$lo;$hi):
  [$lo+first(range(0;$hi-$lo)|select($bytes[$lo+.]|ws|not)),
   ($hi-first(range(0;$hi-$lo)|select($bytes[$hi-1-.]|ws|not)))];
def boundary($bytes;$a;$b;$ends):
  [$a,$b] as [$lo,$hi] |
  [range($lo;$hi) as $i|select($ends|index($bytes[$i]))|$i]|last;
def locate($pieces;$start;$end):
  if any($pieces[];.==null or length==0) then {status:"unknown_token_piece",token_offsets:[]}
  else
    ($pieces|add) as $bytes |
    trimmed($bytes;0;($bytes|length)) as $full |
    ($full[-1]-1) as $last |
    if ($full|length)!=2 or $bytes[$last]!=63 then
      {status:"terminal_question_absent", token_offsets:[]}
    else
      boundary($bytes;0;$last;[46,33,63]) as $sentence |
      if $sentence==null then {status:"sentence_separator_absent",token_offsets:[]}
      elif (trimmed($bytes;$sentence+1;$last)|length)!=2 then {status:"empty_question",token_offsets:[]}
      else
        ((boundary($bytes;0;$sentence;[46,33,63])//-1)+1) as $prior |
        ((boundary($bytes;$prior;$sentence;[44,59,58])//($prior-1))+1) as $lo |
        trimmed($bytes;$lo;$sentence) as $span |
        if ($span|length)!=2 then {status:"empty_clause",token_offsets:[]}
        else
          ([foreach range(0;($pieces|length)) as $index (
            {next:0};
            .next as $base | {base:$base,next:($base+($pieces[$index]|length))};
            trimmed($pieces[$index];0;($pieces[$index]|length)) as $visible |
            select(($visible|length)==2 and .base+$visible[0]>=$span[0] and .base+$visible[1]<=$span[1]) |
            $start+$index
          )]) as $offsets |
          {byte_start:$span[0],byte_end:$span[1],token_offsets:$offsets,
           status:(if ($offsets|length)==0 then "no_eligible_tokens" else "selected" end)}
        end
      end
    end
  end | {current_user_start:$start,current_user_end:$end,byte_start:null,byte_end:null} + .;
