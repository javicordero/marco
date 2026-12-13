"""Compare navigating two different 4K PNGs under scripts/virtual.sh."""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import time


def sample(binary, root, sequence):
    env = dict(os.environ, RUNE_CPU_FIRST="off", MARCO_TRACE="1",
               WAYLAND_DEBUG="client", MARCO_LANG="es", MARCO_THEME="dark")
    keys = ["wtype", "-s", "450"] + [arg for key in sequence for arg in ("-k", key, "-s", "250")]
    with subprocess.Popen(keys) as keyboard, subprocess.Popen(
            [binary, root/"1.png"], env=env, text=True, stderr=subprocess.PIPE) as proc:
        try:
            step = 0
            start = None
            for line in proc.stderr:
                if "wl_keyboard#" in line and ".key(" in line and line.endswith(", 1)\n"):
                    if start is None:
                        start = time.monotonic_ns()
                if line.startswith("error="):
                    raise RuntimeError(line)
                if line.startswith("image_us=") and start is not None:
                    elapsed = (time.monotonic_ns() - start) / 1e6
                    status = Path(f"/proc/{proc.pid}/status").read_text().splitlines()
                    mem = {line.split(":")[0]: int(line.split()[1])/1024 for line in status
                           if line.startswith(("VmRSS:", "VmHWM:"))}
                    print(json.dumps(dict(binary=binary, step=step, ms=elapsed, **mem)), flush=True)
                    start = None
                    step += 1
                    if step == len(sequence):
                        break
            assert step == len(sequence)
        finally:
            proc.terminate()
        assert keyboard.wait() == 0


parser = argparse.ArgumentParser()
parser.add_argument("--large", action="store_true", help="navigate forward through 20,000 names")
parser.add_argument("binaries", nargs="+")
args = parser.parse_args()
with tempfile.TemporaryDirectory(dir="target") as work:
    folder = Path(work)
    for i, source in enumerate(["rgb", "fixtures"], 1):
        shutil.copyfile(f"target/{source}/3840x2160.png", folder/f"{i}.png")
    sequence = ["Right", "Left"] * 4
    if args.large:
        sequence = ["Right"] * 8
        for i in range(3, 10):
            shutil.copyfile(folder/"1.png", folder/f"{i}.png")
        for i in range(10, 20001):
            (folder/f"{i}.png").touch()
    for run in range(6):
        for exe in args.binaries[::1 if run % 2 == 0 else -1]:
            sample(exe, folder, sequence)
