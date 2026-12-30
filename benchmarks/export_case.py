"""Reproduce an all-files vs task-scoped Markdown export with a synthetic canary."""
import hashlib
from pathlib import Path
import subprocess
import sys
import tempfile

exe = Path(sys.argv[1]).resolve(strict=True)
print("CLI SHA256", hashlib.sha256(exe.read_bytes()).hexdigest())
canary = "sk-" + "DEMOONLY" * 4
with tempfile.TemporaryDirectory() as tmp:
    root = Path(tmp) / "parcel"
    root.mkdir()
    files = {
        "price.py": f'api_key = "{canary}"\n\ndef total(items):\n    return sum(items)\n',
        "test_price.py": "from price import total\nassert total([3, 5]) == 8\n",
        "inventory.csv": "id,stock\n" + "".join(f"part-{i:03},{i % 9}\n" for i in range(180)),
    }
    for name, data in files.items():
        (root / name).write_bytes(data.encode())
    for mode, args in [("all", []), ("focused", ["--include", "price.py", "--include", "test_price.py"])]:
        output = root.parent / (mode + ".md")
        proc = subprocess.run([exe, "export", root, "--tokenizer", "heuristic",
                               "--format", "markdown", "--output", output, *args],
                              check=True, capture_output=True)
        raw = output.read_bytes()
        text = raw.decode("utf8")
        assert canary not in text and "[REDACTED:API_KEY]" in text
        assert "return sum(items)" in text and "assert total" in text
        assert ("part-179" in text) == (mode == "all")
        estimate = (len(text) + 3) // 4
        assert f"~{estimate} est. tokens" in proc.stderr.decode("utf8")
        print(mode, len(raw), "bytes", estimate, "estimated tokens", hashlib.sha256(raw).hexdigest())
        expected = {
            "all": (2872, 711, "e07a62b692cf04da86fff96f923f3685b1434834648c06211844956e5d8d0edc"),
            "focused": (762, 186, "227ff1b993c9e5e62229792c54c435a1429fc1114dd228ce4d2086f3aef4e9aa"),
        }
        assert (len(raw), estimate, hashlib.sha256(raw).hexdigest()) == expected[mode]
