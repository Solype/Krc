# #60: the choice of the issue, written in the language design: refuse @ on a 고정된 variable, or
# give its address a type of its own.

check "choice_in_language_design" source_has '고정된.*(@|주소)|(@|주소).*고정된' docs/LANGUAGE_DESIGN.md
