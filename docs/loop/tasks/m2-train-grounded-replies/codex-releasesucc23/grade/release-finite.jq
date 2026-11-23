include "release";
map(. as $f | release_grade($f.row;$f.arm;$f.baseline;$f.current))
