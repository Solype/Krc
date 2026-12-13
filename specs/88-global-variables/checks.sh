# #88: global variables. The programs of this folder and of errors/ are run as samples; here, where
# each value is stored and its symbol, as chosen in docs/LANGUAGE_DESIGN.md (Global variables).

section_has() { # section_has <file.kr> <section> <hex bytes>: these bytes are in that section of the object file
    compiled "$1" || return 1
    objdump -s -j "$2" "${1%.kr}.o" 2> /dev/null | sed -n 's/^ [0-9a-f]\+ \(.\{35\}\).*/\1/p' | tr -d ' \n' |
        grep -q "$3" || { echo "no $3 in $2"; return 1; }
}

no_global_data() { # no_global_data <file.kr>: every symbol it defines, except functions, is local
    local hit
    compiled "$1" || return 1
    hit="$(readelf -s -W "${1%.kr}.o" | awk '$5 == "GLOBAL" && $4 != "FUNC" && $7 != "UND"' | head -n 1)"
    [ -z "$hit" ] || { echo "a global symbol: $hit"; return 1; }
}

check "initialized_in_data" section_has cases/initialized_in_data.kr .data b1cb740000000000
check "fixed_in_rodata" section_has cases/fixed_in_rodata.kr .rodata 87d6120000000000
check "choices_in_language_design" source_has "[Gg]lobal" docs/LANGUAGE_DESIGN.md
check "local_to_its_file" no_global_data cases/initialized_in_data.kr
