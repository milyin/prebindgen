# Follow a warm replacement, from its C export to the next call.
set pagination off
set confirm off
set disable-randomization off
set debuginfod enabled off
start
python
import os

with open(f"/proc/{gdb.selected_inferior().pid}/maps") as f:
    base = next(int(line.split("-")[0], 16) for line in f
                if line.rstrip().endswith("/libperftest_c.so"))
def resume():
    gdb.execute("continue", to_string=True)
    return gdb.selected_frame().pc() - base

entry = int(os.environ["ENTRY"], 16)
gdb.Breakpoint(f"*{base + entry}")
# put_by_read also seeds storage once before the warmup loop.
for _ in range(int(os.environ["SKIP"]) + 1):
    assert resume() == entry
for addr in os.environ["WATCH"].split():
    gdb.Breakpoint(f"*{base + int(addr, 16)}")
pc = entry
for _ in range(64):
    print("hit", format(pc, "x"))
    pc = resume()
    if pc == entry:
        break
else:
    raise RuntimeError("no second call")
end
