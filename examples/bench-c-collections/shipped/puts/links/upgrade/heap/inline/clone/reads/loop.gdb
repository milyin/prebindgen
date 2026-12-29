# One warmup iteration of the actual timing executable, from get to the next get.
set pagination off
set confirm off
set disable-randomization off
set debuginfod enabled off
start
python
import os

def base(name):
    with open(f"/proc/{gdb.selected_inferior().pid}/maps") as f:
        return next(int(line.split("-")[0], 16) for line in f if line.rstrip().endswith("/" + name))

client = base("time")
lib = base("libperftest_c.so")
first = client + int(os.environ["GET_SITE"], 16)
helper = lib + int(os.environ["INNER_SITE"], 16)
bp = gdb.Breakpoint(f"*{first}", temporary=True)
gdb.execute("continue")
arch = gdb.selected_frame().architecture()
for _ in range(250):
    pc = gdb.selected_frame().pc()
    if pc == first and _:
        break
    is_client = 0 <= pc - client < 0x10000
    address = pc - (client if is_client else lib)
    insn = arch.disassemble(pc, count=1)[0]
    raw = bytes(gdb.selected_inferior().read_memory(pc, insn["length"]))
    print("visit", "c" if is_client else "l", f"{address:x}", raw.hex())
    if raw[:2] == b"\xff\x25":
        # The final release tail-jumps to dealloc. Stop back in C.
        ret = int(gdb.parse_and_eval("*(unsigned long*)$rsp"))
        gdb.Breakpoint(f"*{ret}", temporary=True)
        gdb.execute("continue", to_string=True)
    elif raw[:2] == b"\xff\x15" and not is_client and pc != helper:
        gdb.execute("nexti", to_string=True)
    else:
        gdb.execute("stepi", to_string=True)
else:
    raise RuntimeError("did not return to getter call")
end
