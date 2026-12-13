# #88: global variables. The programs of this folder and of errors/ are run as samples; here, where
# each value is stored and the choices the issue leaves open.

section_has() { # section_has <file.kr> <section> <hex bytes>: these bytes are in that section of the object file
    compiled "$1" || return 1
    objdump -s -j "$2" "${1%.kr}.o" 2> /dev/null | sed -n 's/^ [0-9a-f]\+ \(.\{35\}\).*/\1/p' | tr -d ' \n' |
        grep -q "$3" || { echo "no $3 in $2"; return 1; }
}

check "initialized_in_data" section_has cases/initialized_in_data.kr .data b1cb740000000000
check "fixed_in_rodata" section_has cases/fixed_in_rodata.kr .rodata 87d6120000000000
check "choices_in_language_design" source_has "[Gg]lobal" docs/LANGUAGE_DESIGN.md
manual "Decide the initial value of a global: a constant only (C), or any expression run before main; then add the accepted form as a spec"
manual "Decide the visibility to the other files (global symbol, or local unless asked) and how another file declares a global; then add a two-file spec as in specs/44-header-declaration"
manual "Decide whether a local name may hide a global one (the blocks have no shadowing); then add the accepted or refused form as a spec"
manual "Decide whether a function written above the declaration of a global may use it (C: no)"
