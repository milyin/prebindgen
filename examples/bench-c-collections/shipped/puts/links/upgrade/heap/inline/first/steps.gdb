# Trace the second heap write, when all 16 previous owners are live.
set pagination off
set confirm off
set disable-randomization off
set debuginfod enabled off
start
python
symbols = gdb.execute("info functions labelled_storage_put_slice", to_string=True)
address, = [int(line.split()[0], 16) for line in symbols.splitlines() if "perftest_flat::" in line]
bp = gdb.Breakpoint(f"*{address}")
bp.ignore_count = 1
gdb.execute("continue")
bp.delete()
arch = gdb.selected_frame().architecture()
# Enter the two direct calls to from_iter and fold. Step over the
# allocator, string clone and deallocator calls common to both builds.
frames = [address]
segments = [[]]
for _ in range(1500):
    pc = gdb.selected_frame().pc()
    segments[-1].append(pc - frames[-1])
    insn = arch.disassemble(pc, count=1)[0]["asm"]
    if insn.startswith("ret"):
        frames.pop()
        if not frames:
            break
        segments.append([])
    if bytes(gdb.selected_inferior().read_memory(pc, 1)) == b"\xe8":
        gdb.execute("stepi", to_string=True)
        frames.append(gdb.selected_frame().pc())
        segments.append([])
    else:
        gdb.execute("nexti", to_string=True)
else:
    raise RuntimeError("no return from writer")
for segment in segments:
    print("offsets", *(f"{offset:x}" for offset in segment))
end
