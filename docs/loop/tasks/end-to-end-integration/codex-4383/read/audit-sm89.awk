# Input is the full cuobjdump --dump-sass output of native-vector.cubin.
# FLO finds a leading bit in an integer. All roots below are integer,
# memory, or control-flow instructions. An unknown root fails admission.
BEGIN {
    split("BRA BREAK BSSY BSYNC CALL CS2R EXIT FLO IADD3 IMAD IMNMX ISETP LDG LDL LEA LOP3 MOV NOP PLOP3 PRMT RET S2R SEL SHF STG STL UIADD3 UIMAD UISETP ULDC ULEA UMOV USEL USHF WARPSYNC", roots)
    for (i in roots) allowed[roots[i]] = 1
    split("native_q31_hamilton_rotate native_q31_hamilton_train_step native_q31_read_address native_q31_first_pick_read native_q31_read_pick_loss native_q31_read_gate_credit_partial native_q31_read_gate_apply", names)
    for (i in names) expected[names[i]] = 1
}
/^[[:space:]]*code for sm_89$/ { target++ }
/^[[:space:]]*Function : / {
    name = $3
    if (!(name in expected) || seen[name]++) {
        print "rejected function", name
        rejected++
    }
    functions++
}
/^[[:space:]]*\/\*[0-9A-Fa-f]+\*\// {
    field = 2
    if ($field ~ /^@/) field++
    mnemonic = $field
    sub(/[.;].*$/, "", mnemonic)
    instructions++
    if (!(mnemonic in allowed)) {
        print "rejected instruction", $field, "at", $1, "in", name
        rejected++
    }
}
END {
    print "sm89_headers", target+0, "functions", functions+0, "instructions", instructions+0, "rejected", rejected+0
    if (target != 1 || functions != 7 || !instructions || rejected) exit 1
}
