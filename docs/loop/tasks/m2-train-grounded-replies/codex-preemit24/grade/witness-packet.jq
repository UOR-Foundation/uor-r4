INDEX(.id) as $p|map(. as $w|$p[.counterpart] as $m|.+{mate_tape:($m|{id,terminal,prompt,current_user,terminal_clause})})
