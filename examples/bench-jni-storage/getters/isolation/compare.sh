# Run one complete comparison in a prepared pair directory.
compare() (
    cd "$1"
    local mode=$2 flags=()
    test ! -e "$mode-load.csv"
    if [[ $mode != mixed ]]; then flags=("--$mode-only"); fi
    echo "$1 $mode"
    taskset -c 2 bash "$bench/layout/isolation/load.sh" > "$mode-load.csv" &
    monitor=$!
    trap 'kill "$monitor"' EXIT
    python3 -B "$bench/measure.py" "${flags[@]}" .
)
