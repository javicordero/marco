#!/usr/bin/env python3
"""Measure a fresh Wayland process per sample. Run after scripts/fixtures.sh."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import tempfile
import time

def sample(binary, picture, seconds):
    with tempfile.TemporaryDirectory() as work:
        unit = f"marco-bench-{os.getpid()}-{time.monotonic_ns()}"
        env = dict(os.environ, RUNE_CPU_FIRST="off", MARCO_TRACE="1", MARCO_THEME="dark",
                   MARCO_LANG="es", XDG_CONFIG_HOME=work, XDG_DATA_HOME=work)
        env.pop("DISPLAY", None)
        with tempfile.TemporaryFile() as log:
            proc = subprocess.Popen(["systemd-run", "--user", "--scope", "--quiet",
                                     "--unit="+unit, "-p", "MemoryAccounting=yes",
                                     "--", binary, picture], env=env, stderr=log)
            try:
                proc.wait(timeout=seconds)
                log.seek(0)
                raise RuntimeError(log.read().decode())
            except subprocess.TimeoutExpired:
                pass
            try:
                group = subprocess.check_output(["systemctl", "--user", "show",
                    "--value", "-p", "ControlGroup", unit+".scope"], text=True).strip()
                assert group.endswith(unit+".scope")
                root = Path("/sys/fs/cgroup"+group)
                pid, = (root/"cgroup.procs").read_text().split()
                cpu = dict(line.split() for line in (root/"cpu.stat").read_text().splitlines())
                stats = dict(line.split(":",1) for line in Path(f"/proc/{pid}/status").read_text().splitlines())
                record = {"binary":binary, "file":picture, "s":seconds,
                    "cpu_ms":int(cpu["usage_usec"])/1000,
                    "peak_mib":int((root/"memory.peak").read_text())/2**20,
                    "rss_mib":int(stats["VmRSS"].split()[0])/1024,
                    "hwm_mib":int(stats["VmHWM"].split()[0])/1024}
            finally:
                subprocess.run(["systemctl","--user","stop",unit+".scope"],check=True)
                proc.wait(timeout=5)
            log.seek(0)
            output=log.read().decode()
            for line in output.splitlines():
                key,_,value=line.partition("=")
                if key in ("first_us","ready_us","image_us"):
                    record[key]=int(value)
            if "image_us" not in record or "first_us" not in record:
                raise RuntimeError(output)
            print(json.dumps(record),flush=True)

if __name__=="__main__":
    parser=argparse.ArgumentParser()
    parser.add_argument("--seconds",type=float,default=90)
    parser.add_argument("--runs",type=int,default=6)
    parser.add_argument("--baseline")
    parser.add_argument("pictures",nargs="+")
    args=parser.parse_args()
    binaries=["target/release/marco"]
    if args.baseline:
        binaries.insert(0,args.baseline)
    for i in range(args.runs):
        for path in args.pictures:
            for binary in binaries[::1 if i%2==0 else -1]:
                sample(binary,path,args.seconds)
