"""Use the hint study's x86-64 inspection with the release's older symbol names."""
from pathlib import Path
import re
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "hint"))
import entries
from entries import label


def storage_label(name):
    if "JNINative_storage" in name:
        suffix = name.split("JNINative_storage")[-1]
        return "jni." + re.sub(r"(?<!^)([A-Z])", r"_\1", suffix).lower()
    if name.startswith("perftest_flat::storage_"):
        return "rust." + name.removeprefix("perftest_flat::storage_")
    if name.startswith("storage_"):
        return "c." + name.removeprefix("storage_")
    return label(name)


def writers(code, side, api):
    for op in ("put_by_take", "put_by_read", "put_slice"):
        assert any(call.endswith(" -> rust." + op) for call in code[f"{api}.{op}"][2])
    assert code["rust.put_by_take"] == (273, "989b324f5c57", [])
    if side == "D":
        assert code["rust.put_by_read"] == (420, "75952424d07e", ["+69 -> String.clone"])
    else:
        assert code["rust.put_by_read"] == (452, "9f4537b2c07a", ["+85 -> String.clone"])
        assert code["rust.put_slice"] == (604, "cc74f4fc8604", ["+110 -> String.clone"])


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable assertions")
    for side in "ABD":
        # Modern libraries also contain an unrelated four-field storage API.
        entries.label = storage_label if side == "A" else label
        for api, lang in (("jni", "kotlin"), ("c", "c")):
            print(side, lang)
            code = entries.inspect(Path(sys.argv[1]) / side / f"target/release/libperftest_{lang}.so")
            writers(code, side, api)
            if side != "A":
                entries.check(code, side, api)
