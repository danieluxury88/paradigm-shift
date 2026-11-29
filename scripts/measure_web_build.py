#!/usr/bin/env python3
"""Record a comparable, resource-aware measurement of `make web`."""

from __future__ import annotations

import argparse
import datetime as dt
import json
import os
import platform
import re
import shutil
import subprocess
import sys
import time
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
METRICS_FILE = ROOT / "docs" / "build-metrics.jsonl"


def command_output(command: list[str]) -> str | None:
    try:
        result = subprocess.run(
            command,
            cwd=ROOT,
            check=True,
            capture_output=True,
            text=True,
            timeout=10,
        )
    except (OSError, subprocess.SubprocessError):
        return None
    output = (result.stdout or result.stderr).strip()
    return output or None


def tool_version(command: list[str]) -> str | None:
    output = command_output(command)
    return output.splitlines()[0] if output else None


def wasm_opt_version() -> str | None:
    executable = shutil.which("wasm-opt")
    if executable is None:
        trunk_cache = Path.home() / ".cache" / "trunk"
        candidates = list(trunk_cache.glob("wasm-opt-version_*/bin/wasm-opt"))
        if candidates:
            def version_number(path: Path) -> int:
                match = re.search(r"version_(\d+)", str(path))
                return int(match.group(1)) if match else -1

            executable = str(max(candidates, key=version_number))
    return tool_version([executable, "--version"]) if executable else None


def linux_memory() -> dict[str, int | None]:
    values: dict[str, int] = {}
    for line in Path("/proc/meminfo").read_text().splitlines():
        key, _, rest = line.partition(":")
        if key in {"MemTotal", "MemAvailable", "SwapTotal", "SwapFree"}:
            values[key] = int(rest.strip().split()[0]) * 1024
    swap_used = max(0, values.get("SwapTotal", 0) - values.get("SwapFree", 0))
    return {
        "memory_total_bytes": values.get("MemTotal"),
        "memory_available_bytes": values.get("MemAvailable"),
        "swap_total_bytes": values.get("SwapTotal"),
        "swap_used_bytes": swap_used,
    }


def mac_memory() -> dict[str, int | None]:
    result: dict[str, int | None] = {
        "memory_total_bytes": None,
        "memory_available_bytes": None,
        "swap_total_bytes": None,
        "swap_used_bytes": None,
    }
    total = command_output(["sysctl", "-n", "hw.memsize"])
    if total and total.isdigit():
        result["memory_total_bytes"] = int(total)

    vm_stat = command_output(["vm_stat"])
    if vm_stat:
        page_size_match = re.search(r"page size of (\d+) bytes", vm_stat)
        if page_size_match:
            page_size = int(page_size_match.group(1))
            available_pages = 0
            available_names = {
                "Pages free",
                "Pages inactive",
                "Pages speculative",
                "Pages purgeable",
            }
            for line in vm_stat.splitlines():
                name, _, count = line.partition(":")
                if name in available_names:
                    number = re.match(r"\s*([\d,]+)", count)
                    if number:
                        available_pages += int(number.group(1).replace(",", ""))
            result["memory_available_bytes"] = available_pages * page_size

    swap = command_output(["sysctl", "-n", "vm.swapusage"])
    if swap:
        for name, key in (("total", "swap_total_bytes"), ("used", "swap_used_bytes")):
            match = re.search(rf"{name}\s*=\s*([\d.]+)([KMG])", swap)
            if match:
                scale = {"K": 1024, "M": 1024**2, "G": 1024**3}[match.group(2)]
                result[key] = int(float(match.group(1)) * scale)
    return result


def memory_snapshot() -> dict[str, int | None]:
    if sys.platform == "linux":
        try:
            return linux_memory()
        except (OSError, ValueError, IndexError):
            pass
    elif sys.platform == "darwin":
        return mac_memory()
    return {
        "memory_total_bytes": None,
        "memory_available_bytes": None,
        "swap_total_bytes": None,
        "swap_used_bytes": None,
    }


def git_value(*args: str) -> str | None:
    return command_output(["git", *args])


def source_is_dirty() -> bool | None:
    try:
        result = subprocess.run(
            [
                "git",
                "status",
                "--porcelain",
                "--untracked-files=all",
                "--",
                "Cargo.toml",
                "Cargo.lock",
                "rust-toolchain.toml",
                "build.rs",
                "Makefile",
                "Trunk.toml",
                ".cargo",
                "src",
                "levels",
                "assets",
                "index.html",
            ],
            cwd=ROOT,
            check=True,
            capture_output=True,
            text=True,
            timeout=10,
        )
    except (OSError, subprocess.SubprocessError):
        return None
    return bool(result.stdout.strip())


def file_size(path: Path) -> int | None:
    try:
        return path.stat().st_size
    except OSError:
        return None


def package_sizes() -> dict[str, int | None]:
    wasm_files = list((ROOT / "build" / "web").glob("*.wasm"))
    wasm_bytes = sum(path.stat().st_size for path in wasm_files) if wasm_files else None
    return {
        "wasm_bytes": wasm_bytes,
        "zip_bytes": file_size(ROOT / "build" / "paradigm-shift-web.zip"),
    }


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--machine", required=True, help="Stable label, e.g. flex13-wsl or mac-64gb")
    parser.add_argument("--cache-state", choices=("cold", "warm"), required=True)
    parser.add_argument("--cache-note", help="Explain a partial or invalidated cache for this run")
    parser.add_argument(
        "--host-memory-gib",
        type=float,
        help="Physical host RAM when the build runs inside a VM/WSL; omit on macOS",
    )
    args = parser.parse_args()
    if not re.fullmatch(r"[A-Za-z0-9_-]{1,40}", args.machine):
        parser.error("--machine may contain only letters, numbers, underscores and hyphens")
    if args.host_memory_gib is not None and args.host_memory_gib <= 0:
        parser.error("--host-memory-gib must be positive")

    started_at = dt.datetime.now(dt.timezone.utc)
    started = time.monotonic()
    before = memory_snapshot()
    min_available = before["memory_available_bytes"]
    max_swap_used = before["swap_used_bytes"]
    load_average_1m_max = os.getloadavg()[0] if hasattr(os, "getloadavg") else None

    process = subprocess.Popen(["make", "web"], cwd=ROOT)
    try:
        while process.poll() is None:
            snapshot = memory_snapshot()
            available = snapshot["memory_available_bytes"]
            swap_used = snapshot["swap_used_bytes"]
            if available is not None and (min_available is None or available < min_available):
                min_available = available
            if swap_used is not None and (max_swap_used is None or swap_used > max_swap_used):
                max_swap_used = swap_used
            if hasattr(os, "getloadavg"):
                current_load = os.getloadavg()[0]
                load_average_1m_max = max(load_average_1m_max or 0.0, current_load)
            time.sleep(1)
    except KeyboardInterrupt:
        process.terminate()
        process.wait()
        raise

    finished_at = dt.datetime.now(dt.timezone.utc)
    after = memory_snapshot()
    if after["memory_available_bytes"] is not None:
        min_available = min(min_available or after["memory_available_bytes"], after["memory_available_bytes"])
    if after["swap_used_bytes"] is not None:
        max_swap_used = max(max_swap_used or 0, after["swap_used_bytes"])

    sizes = package_sizes() if process.returncode == 0 else {"wasm_bytes": None, "zip_bytes": None}
    record = {
        "record_type": "web_build",
        "schema_version": 1,
        "machine": args.machine,
        "cache_state": args.cache_state,
        "cache_note": args.cache_note,
        "host_memory_gib": args.host_memory_gib,
        "os": platform.platform(),
        "architecture": platform.machine(),
        "cpu_count": os.cpu_count(),
        "source_commit": git_value("rev-parse", "HEAD"),
        "source_dirty": source_is_dirty(),
        "started_at_utc": started_at.isoformat(),
        "finished_at_utc": finished_at.isoformat(),
        "duration_seconds": round(time.monotonic() - started, 2),
        "exit_code": process.returncode,
        "memory_total_bytes": before["memory_total_bytes"],
        "memory_available_min_bytes": min_available,
        "swap_total_bytes": before["swap_total_bytes"],
        "swap_used_start_bytes": before["swap_used_bytes"],
        "swap_used_peak_bytes": max_swap_used,
        "load_average_1m_max": round(load_average_1m_max, 2) if load_average_1m_max is not None else None,
        "rustc": tool_version(["rustc", "--version"]),
        "cargo": tool_version(["cargo", "--version"]),
        "trunk": tool_version(["trunk", "--version"]),
        "wasm_opt": wasm_opt_version(),
        **sizes,
    }

    METRICS_FILE.parent.mkdir(parents=True, exist_ok=True)
    with METRICS_FILE.open("a", encoding="utf-8") as metrics:
        metrics.write(json.dumps(record, sort_keys=True) + "\n")
        metrics.flush()
        os.fsync(metrics.fileno())
    print(json.dumps(record, indent=2, sort_keys=True))
    print(f"Metric saved to {METRICS_FILE.relative_to(ROOT)}")
    return process.returncode


if __name__ == "__main__":
    raise SystemExit(main())
