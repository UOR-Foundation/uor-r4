def valid($s;$ids):
 ($s|keys)==["rows"] and ($s.rows|map(.id)|sort)==$ids and all($s.rows[];keys==["id","prompt"]);
(map(.id)|sort) as $ids|INDEX(.id) as $rows|($live[0].rows|INDEX(.id)) as $l|($opposite[0].rows|INDEX(.id)) as $o|
valid($live[0];$ids) and valid($opposite[0];$ids) and
all(.[];. as $p|$l[.id].prompt==.prompt and $o[.id].prompt==$rows[.counterpart].prompt and $o[.id].prompt!=.prompt)
