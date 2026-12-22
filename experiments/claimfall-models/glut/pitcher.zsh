#!/bin/zsh
# Audit the new trial only. Run after import, before capturing any films.
set -eu
if [[ $(awk '/Cpus_allowed_list/ {print $2}' /proc/self/status) != 16-23 ]]; then
    exec taskset -c 16-23 zsh "$0" "$@"
fi
if (( $(ps -o ni= -p $$) < 10 )); then
    exec nice -n 10 zsh "$0" "$@"
fi
A=$0:h
dest=target/glut/needler-2
label=${1:-final}
report=$dest/$label.stretch
zsh $A/sides.zsh stretch needler-2 >$report && exit 0
# Only the coarse levels can be rebound. Leave unrelated failures visible.
levels=$(awk '/[1-9][0-9]* over$/ {print substr($2,2)}' $report | sort -nu | paste -sd, -)
if [[ -z $levels ]]; then
    tail -20 $report >&2
    exit 1
fi
mv $report $report.raw
zsh $A/sides.zsh distant needler-2:$levels
zsh $A/sides.zsh stretch needler-2 >$report
