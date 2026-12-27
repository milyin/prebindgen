#!/usr/bin/env bash
# Sample on a different physical core. CPU 0 is CPU 4's sibling on this host.
set -euo pipefail
echo 'utc,load1,load5,load15,java,compilers,cpu4_idle,cpu4_total,cpu0_idle,cpu0_total'
while true; do
    read -r one five fifteen _ < /proc/loadavg
    counts=$(ps -e -o comm= | awk '
        /^java$/ {java++}
        /^(rustc|cargo|kotlinc|javac|cc1|clang|gcc|g\+\+|cc1plus|ld|rust-lld)$/ {build++}
        END {print java+0 "," build+0}')
    ticks=$(awk '/^cpu[04] / {
        total=0
        for (i=2; i<=9; i++) total+=$i
        cpu[$1]=$5 "," total
    } END {print cpu["cpu4"] "," cpu["cpu0"]}' /proc/stat)
    echo "$(date -u +%T),$one,$five,$fifteen,$counts,$ticks"
    sleep 2
done
