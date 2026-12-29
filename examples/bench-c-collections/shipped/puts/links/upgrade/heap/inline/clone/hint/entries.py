"""Check the linked x86-64 code before timing. Use the JNI hints study's normalization."""
from hashlib import sha256
from pathlib import Path
import re
import subprocess
import sys

CLONES = {
    "<perftest_flat::labelled_storage::LabelledPayload as core::clone::Clone>::clone": "row.clone",
    "<alloc::vec::Vec<T,A> as core::clone::Clone>::clone": "Vec.clone",
    "<alloc::string::String as core::clone::Clone>::clone": "String.clone",
}


def label(name):
    match = re.fullmatch(r".*JNINative_call_1labelled_1storage_1(.+)_1[0-9a-f]{16}", name)
    if match:
        return "jni." + match[1].replace("_1", "_")
    if name.startswith("perftest_flat::labelled_storage::labelled_storage_"):
        return "rust." + name.split("::")[-1].removeprefix("labelled_storage_")
    if name.startswith("labelled_storage_"):
        return "c." + name.removeprefix("labelled_storage_")
    return CLONES.get(name)


def output(*args):
    return subprocess.check_output(args, text=True).splitlines()


def inspect(lib):
    selected, slots = {}, {}
    for line in output("nm", "-SC", lib):
        fields = line.split(maxsplit=3)
        if len(fields) == 4 and fields[2] in ("t", "T") and (name := label(fields[3])):
            selected[int(fields[0], 16)] = (name, int(fields[1], 16))
    for line in output("readelf", "-rW", lib):
        fields = line.split()
        if len(fields) == 4 and fields[2] == "R_X86_64_RELATIVE":
            slots[int(fields[0], 16)] = int(fields[-1], 16)

    # Keep offsets and local branches. Ignore address displacements and
    # compare resolved direct and RIP-relative destinations separately.
    code = {}
    print("start   bytes  shape         symbol and selected calls (+hex offset)")
    for start, (name, size) in sorted(selected.items()):
        shape, calls = [], []
        for line in output("objdump", "-dC", "--no-show-raw-insn", f"--start-address={start}",
                           f"--stop-address={start+size}", lib):
            insn = re.match(r"^\s*([0-9a-f]+):\s+(.+)$", line)
            if not insn:
                continue
            offset = int(insn[1], 16) - start
            op = insn[2].strip()
            direct = re.match(r"(?:call|jmp)\s+([0-9a-f]+) <", op)
            slot = re.match(r"(?:call|jmp)\s+.*\(%rip\)\s+# ([0-9a-f]+)", op)
            target = None
            if direct:
                target = int(direct[1], 16)
            elif slot:
                target = slots.get(int(slot[1], 16))
            if target in selected and target != start:
                calls.append(f"+{offset:x} -> {selected[target][0]}")
            op = re.sub(r"-?0x[0-9a-f]+\(%rip\).*", "(%rip)", op)
            branch = re.search(r" ([0-9a-f]+) <.*>$", op)
            if branch:
                delta = int(branch[1], 16) - start
                op = op[:branch.start()] + (f" +{delta:x}" if 0 <= delta < size else " external")
            shape.append(f"{offset:x} {op}")
        assert shape and name not in code, name
        digest = sha256("\n".join(shape).encode()).hexdigest()[:12]
        print(f"{start:05x}   {size:5d}  {digest}  {name}", *calls)
        code[name] = size, digest, calls
    return code


def check(code, side, api):
    get = code[api + ".get"][2]
    assert any(c.endswith(" -> rust.put_slice") for c in code[api + ".put_slice"][2])
    if side == "A":
        assert code["row.clone"][0] == 187
        assert ("+4d" if api == "jni" else "+1c") + " -> row.clone" in get
    else:
        assert "row.clone" not in code
        assert any(c.endswith(" -> String.clone") for c in get)
    vec_call = "+4b" if api == "jni" else "+1b"
    assert vec_call + " -> Vec.clone" in code[api + ".get_vec"][2]
    size, _, calls = code["Vec.clone"]
    assert size == {"B": 499, "A": 279, "D": 440}[side]
    if side == "A":
        assert calls == ["+8e -> row.clone"]
    else:
        assert any(c.endswith(" -> String.clone") for c in calls)
    if side != "B":
        assert code["rust.put_slice"] == (556, "bebb93ecd767", ["+f1 -> String.clone"])


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable assertions")
    for side in "BAD":
        for api, lang in (("jni", "kotlin"), ("c", "c")):
            print(side, lang)
            linked = inspect(Path(sys.argv[1]) / side / f"target/release/libperftest_{lang}.so")
            check(linked, side, api)
