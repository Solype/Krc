# #26: .bss reserves space without bytes in the file. Its program needs the global variables of #88.

in_bss() { # in_bss <file.kr> <bytes>: .bss is NOBITS and reserves at least these bytes
    local line size
    compiled "$1" || return 1
    line="$(readelf -S -W "${1%.kr}.o" | grep -E '\.bss\s')"
    [ -n "$line" ] || { echo "no .bss section"; return 1; }
    grep -q NOBITS <<< "$line" || { echo ".bss is not NOBITS: $line"; return 1; }
    # columns after the type: address, offset, size
    size=$((16#$(awk '{ for (i = 1; i <= NF; i++) if ($i == "NOBITS") { print $(i + 3); exit } }' <<< "$line")))
    [ "$size" -ge "$2" ] || { echo ".bss holds $size bytes, expected at least $2"; return 1; }
}

check "reserve_without_bytes" source_has 'ShType::NoBits|SectionName::Bss' src/elf/file src/codegen
check "global_array_in_bss" in_bss cases/global_array_without_value.kr 8000
