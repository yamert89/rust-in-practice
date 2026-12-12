# mytop

A small interactive Linux process monitor written while learning Rust.
The core learning scope is complete. It is a reference implementation for the
[step-by-step work plan](PLAN.md), with room for optional experiments.

## What it does

- Reads process information directly from `/proc`.
- Shows PID, parent PID, state, resident memory, name, and CPU usage.
- Refreshes approximately once per second.
- Supports sorting by PID, CPU usage, and resident memory.
- Limits visible rows using the terminal height.
- Uses an alternate screen and restores terminal mode on normal exit and
  during Rust panic unwinding.

## Requirements and running

Use Linux with a mounted, readable `/proc`, a Rust toolchain supporting edition
2024, and an interactive terminal. [Rust 1.85 introduced edition 2024](https://doc.rust-lang.org/edition-guide/rust-2024/index.html); dependencies
can have their own compiler requirements, so use a current stable toolchain.

From the repository root:

```bash
cd mytop
cargo run --release --locked
```

The first table appears after the initial sampling interval, about one second.
Ordinary user permissions are enough; processes that cannot be read are skipped.

To build without running:

```bash
cargo build --release --locked
```

## Keyboard controls

| Key | Action |
| --- | --- |
| `q` | Quit and restore the terminal |
| `p` | Sort by PID, smallest first (default) |
| `c` | Sort by CPU usage, largest first; use PID to break ties |
| `m` | Sort by resident memory, largest first; missing values come last |

Sort changes take effect on the next refresh. Use `q` to exit; other quit
shortcuts are not implemented.

## Reading the table

| Column | Meaning |
| --- | --- |
| `PID` | Process ID |
| `PPID` | Parent process ID |
| `STATE` | State text from `/proc/<pid>/status` |
| `RSS_KiB` | Resident memory from `VmRSS`, in KiB; `-` means the field is absent |
| `NAME` | Process name from `status`, displayed with a 20-character limit |
| `CPU%` | CPU time used during the measured interval, as a percentage of one CPU |

Linux reports `utime` and `stime` as cumulative clock ticks in
`/proc/<pid>/stat`. The program reads the number of ticks per second through
`sysconf(_SC_CLK_TCK)` and measures elapsed time using `Instant`:

```text
delta_ticks = (new_utime + new_stime) - (old_utime + old_stime)
cpu_percent = 100 * delta_ticks / ticks_per_second / elapsed_seconds
```

At this scale, `100%` means one logical CPU was fully used during the interval.
A multithreaded process can exceed `100%`. CPU usage is not normalized by the
machine's CPU count.

Snapshots are matched by both PID and process start time. This avoids comparing
counters from different processes when a PID is reused. Only processes present
in both snapshots appear in a frame; a newly observed process needs another
sample before it is shown.

## Current limits

This is a beginner project with a deliberately small feature set:

- Reading `/proc` is not atomic. Processes can change or disappear while files
  are being read; unreadable or unparseable process entries are skipped.
- RSS comes from the kernel's `VmRSS` accounting and is an approximate resident
  memory measure.
- The table uses fixed column widths. Narrow windows and wide or control
  characters in process names are not handled specially.
- There is no scrolling, filtering, process control, or configuration interface.
- Terminal cleanup through `Drop` does not run after `SIGKILL` or other abrupt
  termination that bypasses unwinding. Dedicated signal handling is not included.

## Checks

Run these commands from `mytop/`:

```bash
cargo fmt --all -- --check
cargo test --locked
cargo build --locked
```

The existing tests cover parsing process fixtures and rejecting missing PID
data. They do not cover the interactive event loop. For a manual check, run the
program, try `p`, `c`, and `m`, wait for refreshes, then press `q` and check that
the terminal works normally.

See the [work plan](PLAN.md) to implement your own version, or return to the
[repository overview](../README.md).
