# Full cuobjdump --dump-sass for the rank cubin.
BEGIN {
    split("BRA BREAK BSSY BSYNC CALL CS2R EXIT FLO IADD3 IMAD IMNMX ISETP LDG LDL LEA LOP3 MOV NOP PLOP3 PRMT RET S2R SEL SHF STG STL UIADD3 UIMAD UISETP ULDC ULEA UMOV USEL USHF WARPSYNC", roots)
    for (i in roots) allowed[roots[i]] = 1
}
/^[[:space:]]*code for sm_89$/ { target++ }
/^[[:space:]]*Function : / {
    if ($3 != "source_rank_l1") rejected++
    functions++
}
/^[[:space:]]*\/\*[0-9A-Fa-f]+\*\// {
    field = 2
    if ($field ~ /^@/) field++
    mnemonic = $field
    sub(/[.;].*$/, "", mnemonic)
    instructions++
    if (!(mnemonic in allowed)) {
        print "rejected instruction", $field, "at", $1
        rejected++
    }
}
END {
    print "sm89_headers", target+0, "functions", functions+0, "instructions", instructions+0, "rejected", rejected+0
    if (target != 1 || functions != 1 || !instructions || rejected) exit 1
}
