#!/usr/bin/env bash
# Times 20 rule edits in real Windows Chrome, from WSL. Usage: ./run.sh <filler files> <port> <result.json>
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); root=$(cd "$here/../.." && pwd); files=$1; port=$2; result=$(realpath -m "$3")
work=$(mktemp -d "${TMPDIR:-/tmp}/rule-edits.XXXX"); name="das-rule-edits-$$"
ps=/mnt/c/Windows/System32/WindowsPowerShell/v1.0/powershell.exe
temp=$(cd /mnt/c && $ps -NoProfile -Command '[IO.Path]::GetTempPath()' | tr -d '\r')
cleanup() {
  # Only the browser started here: its profile name is unique.
  (cd /mnt/c && $ps -NoProfile -Command "Get-CimInstance Win32_Process -Filter \"Name='chrome.exe'\" | Where-Object { \$_.CommandLine -like '*$name*' } | ForEach-Object { Stop-Process -Id \$_.ProcessId -Force -ErrorAction SilentlyContinue }; Start-Sleep 1; Remove-Item -Recurse -Force -ErrorAction SilentlyContinue (Join-Path ([IO.Path]::GetTempPath()) '$name')" >/dev/null 2>&1) || true
  [ -n "${chrome:-}" ] && kill "$chrome" 2>/dev/null || true
  rm -rf "$work"
}
trap cleanup EXIT
cp -r "$here/rules" "$work/rules"; sed -i "s#DAS_MATH#$root/crates/math#" "$work/rules/Cargo.toml"
host="${HOST_BIN:?set HOST_BIN to the built rule_edit_host}"
"$host" "$work" "$files" "$port" "$here/page.html" "$result" & server=$!
until curl -s -o /dev/null --max-time 1 "http://localhost:$port/none"; do kill -0 $server || exit 1; sleep 0.3; done
(cd /mnt/c && exec "/mnt/c/Program Files/Google/Chrome/Application/chrome.exe" --headless=new --no-first-run --user-data-dir="$temp$name" "http://localhost:$port/" >/dev/null 2>&1) & chrome=$!
wait $server
