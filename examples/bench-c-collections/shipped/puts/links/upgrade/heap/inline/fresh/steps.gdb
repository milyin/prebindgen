# Count the Rust writer's second replacement on the heap counter client.
set pagination off
set confirm off
set disable-randomization off
set debuginfod enabled off
start
python
symbols = gdb.execute("info functions labelled_storage_put_slice", to_string=True)
address, = [line.split()[0] for line in symbols.splitlines() if "perftest_flat::" in line]
bp = gdb.Breakpoint("*" + address)
bp.ignore_count = 1
gdb.execute("continue")
bp.delete()
arch = gdb.selected_frame().architecture()
offsets = []
for _ in range(1500):
    pc = int(gdb.parse_and_eval("$pc"))
    offsets.append(pc - int(address, 16))
    if arch.disassemble(pc, count=1)[0]["asm"].startswith("ret"):
        break
    gdb.execute("nexti")
else:
    raise RuntimeError("no return from writer")
assert offsets[0] == 0
print("Writer instructions including ret:", len(offsets))
for offset in (0xa6, 0xaf, 0xad, 0x122, 0x132, 0x142):
    print(f"+{offset:#x} visits: {offsets.count(offset)}")
end
