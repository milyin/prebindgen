#!/usr/bin/env bash
# Compile a separate copy of the public caller. Never use these jars for timing.
set -euo pipefail
out=$(realpath "$1")
for side in A B D; do
    (
        cd "$out/$side"
        sed 's/val start = System.nanoTime()/val pages = faults(); val start = allocated()/
             s/val elapsed = System.nanoTime() - start/val bytes = allocated() - start; val minor = faults() - pages/
             s/println("$name,$calls,$elapsed")/println("$name,$calls,$bytes,$minor")/' Bench.kt > Allocation.kt
        cat >> Allocation.kt <<'KT'

private val bean = java.lang.management.ManagementFactory.getThreadMXBean() as com.sun.management.ThreadMXBean
private fun allocated() = bean.currentThreadAllocatedBytes
// Linux /proc/self/stat field 10. The parenthesized process name may contain spaces.
private fun faults() = java.io.File("/proc/self/stat").readText().substringAfterLast(") ").split(" ")[7].toLong()
KT
        kotlinc -cp bench.jar Allocation.kt -d allocation.jar
    )
done
echo 'build,mode,pretouch,case,calls,allocated_bytes,minor_faults'
for side in A B D; do
    for mode in slice time; do
        for pre in 0 1; do
            flags=()
            if [[ $pre == 1 ]]; then flags=(-XX:+AlwaysPreTouch); fi
            (
                cd "$out/$side"
                taskset -c 4 java -Xms256m -Xmx256m -XX:+UseG1GC -XX:ActiveProcessorCount=2 \
                    -Xbatch "${flags[@]}" -Djava.library.path=target/release \
                    -cp allocation.jar:bench.jar AllocationKt "$mode" |
                    sed -n "s/^slice-/$side,$mode,$pre,slice-/p"
            )
        done
    done
done
