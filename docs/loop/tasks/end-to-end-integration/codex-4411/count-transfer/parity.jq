# $device is from stock replay. $ordinary is the count adapter's raw trace.
def demand($ok; $message): if $ok then . else error($message) end;
def number:
  if test("^(0|[1-9][0-9]*)$") then tonumber else error("noncanonical unsigned TSV field") end;
($device | split("\n")) as $lines
| demand(($lines|length)>=2 and $lines[-1]==""; "unterminated device TSV")
| ($lines[-2] | split("\t")) as $terminal
| demand(($terminal|length)==2 and $terminal[0]=="stop" and
    (["eos","cap","miss"]|index($terminal[1]))!=null; "invalid terminal")
| ($lines[:-2] | map(split("\t"))) as $body
| demand(($body|length)<=32 and all($body[];length==4); "invalid device trace shape")
| ($body | map(map(number))) as $rows
| demand(all(range(0;$rows|length);
    . as $i | $rows[$i] as $row |
    $row[0]==$i and ([0,1,2,4,8,16,24,32,64]|index($row[1]))!=null and
    $row[1]<=$prefix_len+$i and $row[2]>0 and $row[2]<4096 and
    $row[3]>0 and $row[3]<=231285680
  ); "invalid step, effective order, emitted ID or winning count")
| {emitted_ids:($rows|map(.[2])),effective_orders:($rows|map(.[1])),
   winner_counts:($rows|map(.[3])),stop:$terminal[1]} as $trace
| ($trace.emitted_ids|index(1)) as $eos
| demand((if $trace.stop=="eos" then $eos!=null and $eos+1==($rows|length)
        elif $trace.stop=="cap" then $eos==null and ($rows|length)==32
        else $eos==null and ($rows|length)<32 end); "inconsistent stop and emitted IDs")
| demand(($ordinary|length)==1 and $ordinary[0].prefix_sha256==$prefix and
    $ordinary[0].prefix_tokens==$prefix_len and
    ($ordinary[0]|{emitted_ids,effective_orders,winner_counts,stop})==$trace;
    "count client and stock CUDA disagree")
| true
