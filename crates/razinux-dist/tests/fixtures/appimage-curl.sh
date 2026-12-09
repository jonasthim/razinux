#!/bin/sh
set -eu
output=
while [ "$#" -gt 0 ]; do
 case "$1" in --output) output=$2; shift 2;; *) shift;; esac
done
[ -n "$output" ] || exit 91
here=$(CDPATH= cd -- "$(dirname -- "$(dirname -- "$output")")" && pwd)
count=0
if [ -f "$here/count" ]; then IFS= read -r count < "$here/count"; fi
count=$((count+1)); printf '%s\n' "$count" > "$here/count"
printf '%s\n' "$output" >> "$here/outputs"
IFS= read -r mode < "$here/mode" || :
case "$mode:$count" in
 first-bad:1|always-bad:*) cp "$here/bad" "$output";;
 short-first:1) cp "$here/short" "$output";;
 transfer-first:1) cp "$here/short" "$output"; exit 22;;
 *) cp "$here/good" "$output";;
esac
