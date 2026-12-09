#!/bin/bash
# Checkpoints only; the parent runs this inside its disposable Fedora container.
set -euo pipefail
validator=${1:?validator path required}
old_receipt=${2:?old receipt required}
unsupported_schema=${3:-}
fresh_state=${4:?separate fresh state required}
fresh_receipt=${5:?fresh receipt required}
[[ -z "$unsupported_schema" || "$unsupported_schema" =~ ^[1-9][0-9]{0,3}$ ]]
if test -n "$unsupported_schema"; then
    /usr/sbin/runuser -u qa -- python3 "$validator" unsupported "$old_receipt" "$unsupported_schema"
    XDG_STATE_HOME="$fresh_state" /usr/sbin/runuser -u qa -- xvfb-run -a python3 "$validator" before "$fresh_receipt"
    XDG_STATE_HOME="$fresh_state" /usr/sbin/runuser -u qa -- xvfb-run -a python3 "$validator" after "$fresh_receipt"
else
    /usr/sbin/runuser -u qa -- xvfb-run -a python3 "$validator" after "$old_receipt"
fi
