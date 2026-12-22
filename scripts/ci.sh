#!/bin/sh
# Run one command of a GitHub workflow. When it fails, show the end of its
# output at the top of the run too, where nobody has to open the log.
#
#     sh scripts/ci.sh cargo test --locked
log=$(mktemp)
status=$(mktemp)
{ "$@" 2>&1; echo $? > "$status"; } | tee "$log"
code=$(cat "$status")
if [ "$code" != 0 ]; then
    # The first errors of a compiler or a test say more than its last lines.
    { echo "$*"; grep -nE '^error|warning as error|error [A-Z]+[0-9]+|panicked|FAILED|Error:' "$log" | head -n 25; echo ...; tail -n 30 "$log"; } \
        | cut -c 1-300 | sed 's/%/%25/g' | awk '{ printf "%s%%0A", $0 }' | sed 's/^/::error::/'
    echo
fi
rm -f "$log" "$status"
exit "$code"
