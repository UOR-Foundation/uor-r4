# claude-465: classify every cut fact reply at its stop step by the advancing copy's cursor.
# Input: one gate0b-replay JSON (.conversations[]). Output: per-reply rows and per-kind counts.
# Pre-registered in SHEET.md before any stop-level cursor data was read.

def strip_end: sub("[.!?]+$"; "");
def kind($r; $e):
  if $r == $e then "exact"
  elif ($r | startswith($e)) then "run_on"
  else ($r | strip_end) as $p
    | if ($p | length) > 0 and ($p | length) < ($e | length) and ($e | startswith($p))
      then (if ($e[($p | length):($p | length) + 1]) == " " then "cut_at_word_boundary" else "cut_mid_word" end)
      else "other" end
  end;

# Stop step: the first read row whose accumulated choice (leading space dropped) stops being a
# prefix of the expected sentence, or that chose an empty string.
def stop_row($e):
  . as $rows
  | reduce range(0; $rows | length) as $j ({acc: "", hit: null};
      if .hit != null then .
      else (.acc + $rows[$j].chose) as $a
        | ($a | sub("^ "; "")) as $s
        | if ($rows[$j].chose == "") or (($e | startswith($s)) | not)
          then .hit = {j: $j, done: (.acc | sub("^ "; ""))}
          else .acc = $a end
      end)
  | .hit;

def median: sort | if length == 0 then null else .[(length / 2 | floor)] end;

[ .conversations[]
  | . as $c
  | kind($c.fact_reply; $c.fact_expected) as $k
  | select($k == "cut_at_word_boundary" or $k == "cut_mid_word")
  | ($c.fact_reads | stop_row($c.fact_expected)) as $h
  | (if $h == null then null else $c.fact_expected[($h.done | length):] end) as $rest
  # The stop step must sit where the reply itself ends: the text emitted before it equals the
  # reply without its end punctuation, and a word-boundary stop's expected rest starts at the space.
  | if $h == null or $h.done != ($c.fact_reply | strip_end)
       or ($k == "cut_at_word_boundary" and (($rest | startswith(" ")) | not))
    then {id: $c.id, kind: $k, class: "unlocated"}
    else $c.fact_reads[$h.j] as $row
      | (if ($row.cursor | length) == 0 then null else ($row.cursor | max_by(.[2])) end) as $top
      | ([$c.fact_reads[0:$h.j][] | .gate] | median) as $gmed
      | {
          id: $c.id, kind: $k, reply: $c.fact_reply, expected: $c.fact_expected,
          stop_step: $h.j, chose: $row.chose, expected_rest: $rest,
          gate: $row.gate, copied_gate_median: $gmed,
          cursor_len: ($row.cursor | length), cursor_top: $top,
          cursor_weight: ([$row.cursor[] | .[2]] | add // 0),
          class: (if $top == null then "A_empty"
                  elif ($top[1] | length) > 0 and ($rest | startswith($top[1]))
                  then "B_on_next" else "A_off" end),
          gate_open: (if $gmed == null or $gmed == 0 then null else ($row.gate * 2 >= $gmed) end)
        }
    end ]
| {rows: ., counts: (group_by(.kind) | map({kind: .[0].kind, n: length,
     classes: (group_by(.class) | map({key: .[0].class, value: length}) | from_entries),
     b_gate_open: ([.[] | select(.class == "B_on_next" and .gate_open == true)] | length)}))}
