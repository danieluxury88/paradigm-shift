# Web build benchmarks

Record `make web` runs on each computer before deciding whether the release build needs a different optimization profile. The measurement script appends one JSON record per run to `docs/build-metrics.jsonl`.

## Run a comparable build

Use the same clean Git commit and the same cache state on both machines. The script records the commit, toolchain versions, elapsed time, minimum available memory, swap use, system load, and final WASM and ZIP sizes. It runs the normal `make web` target and leaves the resulting package in `build/`.

On Flex13 WSL, the current `target/web` cache is already populated, so label the first measurement `warm`:

```sh
python3 scripts/measure_web_build.py --machine flex13-wsl --host-memory-gib 31.2 --cache-state warm
```

On the 64 GB Mac, label the first run `cold` only if its `target/web` release cache is absent; otherwise use `warm`. Run it again as `warm` after the initial build:

```sh
python3 scripts/measure_web_build.py --machine mac-64gb --cache-state cold
python3 scripts/measure_web_build.py --machine mac-64gb --cache-state warm
```

Do not clear an existing Cargo cache just to create a cold result. Compare warm runs from the same commit first; use cold runs to compare initial setup costs separately. Each run appends its result locally. The JSONL file can be committed or transferred with the benchmark results when ready; the script does not commit or push it.

## Flex13 WSL baseline

Observed on 2026-11-29:

| Setting or reading | Value |
|---|---:|
| Windows physical memory | 31.2 GiB |
| Windows logical processors | 16 |
| WSL memory limit | 10 GiB |
| WSL logical processors | 6 |
| WSL swap limit | 12 GiB |
| WSL memory available before a build | 7.3 GiB |
| WSL swap already in use before a build | 7.3 GiB |
| Existing `target/web` cache | 3.7 GiB |

Two runs were recorded on the same commit:

| Run | Duration | Minimum available | Swap at start → peak | WASM / ZIP |
|---|---:|---:|---:|---:|
| Warm cache directory, dependencies rebuilt | 14m 31.84s | 2.54 GiB | 5.96 → 6.75 GiB | 30.66 / 8.31 MB |
| Warm, repeated run | 4m 33.24s | 3.46 GiB | 6.75 → 6.83 GiB | 30.66 / 8.31 MB |

The repeated run was **68.7% shorter**, but Cargo still compiled Bevy and the game crate for 3m 28s. Treat this as a repeatable warm result for this checkout, while noting that its Rust artifacts were not a no-op cache hit. The package was identical in both runs.

The first build's lowest available memory was 2.54 GiB; on the repeated run it stayed above 3.46 GiB. Swap rose by about 0.08 GiB on the repeated run. This does not indicate that the current 10 GiB WSL limit is too low for this build. A 16 GiB limit could be tested later, but current evidence points more strongly to compile and optimization time than to RAM pressure.

On macOS, available memory is estimated from free, inactive, speculative and purgeable pages; compare that trend within a Mac run rather than treating it as exactly equivalent to Linux `MemAvailable`.

If the steady-state warm WSL build reaches the memory limit or increases swap use while available RAM drops sharply, compare another run with a 16 GiB WSL memory limit while keeping processor count and source commit fixed. The host has 16 logical processors and WSL currently receives 6, so CPU allocation can be compared in a separate run after the memory comparison. Change one setting at a time; applying `.wslconfig` changes requires restarting WSL.

## Reading the results

- Compare elapsed time only for matching commits and matching `cache_state` values.
- A low `memory_available_min_bytes` plus rising `swap_used_peak_bytes` points to memory pressure during that run.
- A high `load_average_1m_max` with memory headroom suggests CPU contention or a CPU-heavy optimization stage.
- Compare WASM and ZIP sizes as well as time; faster settings may produce a larger download.
- `source_dirty: true` means the checkout has uncommitted changes, so treat that result as a separate build.
