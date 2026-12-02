include "references";
index_references as $checked |
{rows:($checked|length),reached:([$checked[].reference|select(.reached)]|length),
 pairs:([$checked[].reference.pair]|unique|length),
 facts:([$checked[].reference.conditions.fact]|unique|length),
 families:([$checked[].reference.conditions.family]|unique|length),
 rival_following:([$checked[].successor.rival_after_token|select(.!=null)]|unique)}
