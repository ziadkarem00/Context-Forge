"""Measure a released CLI without compiling the workspace."""
import hashlib
import json
import platform
import statistics
import subprocess
import sys
import tempfile
import time
from pathlib import Path

exe = Path(sys.argv[1]).resolve(strict=True)
print(platform.platform(), platform.processor(), sys.version.split()[0])
print("SHA256", hashlib.sha256(exe.read_bytes()).hexdigest())
with tempfile.TemporaryDirectory() as tmp:
    root = Path(tmp)
    total = 0
    for i in range(100):
        data = f"pub fn value_{i}() -> u32 {{ {i} }}\n".encode()
        total += (root / f"mod_{i}.rs").write_bytes(data)
    samples = []
    for i in range(12):
        start = time.perf_counter_ns()
        result = subprocess.check_output([exe, "scan", root])
        elapsed = (time.perf_counter_ns() - start) / 1e6
        stats = json.loads(result)["stats"]
        if (stats["eligibleFileCount"], stats["eligibleTotalBytes"]) != (100, total):
            raise ValueError("scan count or byte total mismatch")
        if i:
            samples.append(elapsed)
    print(total, "bytes", samples)
    print(f"median {statistics.median(samples):.2f} ms, sample variance {statistics.variance(samples):.2f} ms^2")
