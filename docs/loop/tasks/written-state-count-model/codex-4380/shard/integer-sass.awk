# Check every decoded instruction, including any additional device functions.
# Unknown opcodes fail closed. Extend the list only after reviewing the opcode.
BEGIN {
    split("BAR BRA BREAK BSSY BSYNC CALL EXIT IADD3 IMAD IMNMX ISETP LDG LDL LDS LEA LOP3 MOV NOP PLOP3 PRMT S2R SEL SHF STG STL STS UIADD3 ULDC UMOV UPRMT USHF WARPSYNC", names)
    for (i in names) allowed[names[i]] = 1
    if (kind == "" || kind == "shard") expected = "measure_depth sort_tiles merge_runs count_runs"
    else if (kind == "merge") expected = "sum_counts elect"
    else if (kind == "emit") expected = "emit_events"
    else if (kind == "replay") expected = "6replayE"
    else reject("Unknown binary kind: " kind)
    split(expected, required)
}
function reject(reason) {
    print reason > "/dev/stderr"
    failed = 1
}
function finish_function() {
    if (symbol != "" && instructions == 0) reject("No instructions for " symbol)
}
$1 == "Function" && $2 == ":" {
    finish_function()
    symbol = $3
    if (symbol == "") reject("Missing function name: " $0)
    instructions = 0
    for (i in required)
        if (index(symbol, required[i])) found[required[i]] = 1
    next
}
$1 ~ /^\/\*[[:xdigit:]]+\*\/$/ {
    if (symbol == "") reject("Instruction outside function: " $0)
    column = $2 ~ /^@/ ? 3 : 2
    split($column, opcode, /[.;]/)
    integer_atomic = $column ~ /^ATOMG\.E\.(ADD|EXCH)\.STRONG\.GPU$/
    if (!(opcode[1] in allowed) && !integer_atomic)
        reject("Unaudited opcode in " symbol ": " $0)
    ++instructions
}
END {
    finish_function()
    for (i in required)
        if (!(required[i] in found)) reject("Missing kernel disassembly: " required[i])
    exit failed
}
