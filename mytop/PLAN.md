# Build a process monitor in Rust

Build a small Linux process monitor, starting with a single static table and
adding CPU measurements and terminal interaction in small stages.

This is a guide for your own implementation. The code in this directory already
implements the core stages, but you can work in a separate Cargo project and use
it as a reference later. The stages describe a learning route, not a checklist
of unfinished work in the published application.

For each stage, aim for a visible result before adding more features. Learn the
Rust concepts needed for that result, check the Linux data yourself, then write
the code. If you use an agent, ask it to follow the
[mentor skill](../.agents/skills/rust-linux-mentor/SKILL.md) and review your work
without implementing the next stage for you.

## 1. Inspect the data Linux provides

**Goal:** Understand the source of one process row before writing a parser.

Inspect a process from your terminal:

```bash
cat /proc/self/status
cat /proc/$$/status
```

In the first command, `self` refers to the process reading the file: `cat`.
In the second, the shell expands `$$` to its own PID.

Find `Name`, `Pid`, `PPid`, `State`, and `VmRSS`. Notice that these files contain
more fields than your first program needs. Some processes have no `VmRSS` field.

**Rust to learn:** `String` and `&str`, reading a file with
`std::fs::read_to_string`, and the meaning of `Result` and `?`.

**Linux to learn:** `/proc` exposes kernel information through a filesystem
interface. A process ID identifies a process for a limited time. The memory
value labeled `kB` in `VmRSS` is expressed in 1024-byte units.

**Check:** Read one status file in Rust and print its contents. Explain where
the PID, name, and memory value come from and what a read error could mean.

## 2. Print a static process table

**Goal:** Run the program once, print a table, and exit.

Use `std::fs::read_dir("/proc")`. Keep directory entries whose names parse as
numeric PIDs, then read each process's `status` file. Parse only the fields you
need. `str::lines`, `split_once`, `trim`, and `parse` are useful building blocks.

Represent a process with a struct. Keep missing resident memory as
`Option<u64>` so that missing data differs from a measured zero. Collect rows
in a `Vec`, sort by PID, and print a header and readable columns.

**Rust to learn:** Loops, structs, owned strings, borrowing parser input,
`Option`, `Result`, numeric parsing, collections, and formatted output. A simple
map of parsed fields can be a useful intermediate step; it is not required.

**Linux to learn:** Not every entry in `/proc` is a process. Process state and
resident memory are different kinds of data; keep units clear in field names
and column headers.

**Check:** Compare a few rows with their status files while the processes are
still running. Verify that absent RSS prints a marker such as `-`, and that
PIDs are sorted numerically rather than as text.

## 3. Handle changing processes and separate responsibilities

**Goal:** Produce a fresh process snapshot even when individual entries fail.

A process may exit after you discover its PID but before you read its files.
Other processes may be inaccessible. Choose an explicit policy: skip failed
individual entries, while reporting a failure to open `/proc` itself.

Separate reading files, parsing text, representing a process, and displaying
rows. A function such as `get_processes()` should collect a fresh snapshot each
time it is called. Introduce modules as the responsibilities become clearer;
avoid building an elaborate architecture for a small table.

**Rust to learn:** `match`, handling errors at the appropriate level, modules,
function signatures, visibility, and ownership across function boundaries.
An implementation of `Display` can hold row formatting if it helps readability.

**Linux to learn:** Directory listings and subsequent file reads do not form an
atomic snapshot. Missing data can be an ordinary effect of a changing system.

**Check:** Run the table repeatedly while ordinary programs start and exit.
The monitor should keep working when one process disappears. Read the error
paths and explain which failures stop the whole collection and which skip a row.

## 4. Read CPU counters and process start time

**Goal:** Extend each process snapshot with `utime`, `stime`, and `starttime`
from `/proc/<pid>/stat`.

Inspect a stat file and consult the field definitions in
[`proc_pid_stat(5)`](https://man7.org/linux/man-pages/man5/proc_pid_stat.5.html).
The relevant fields are 14 (`utime`), 15 (`stime`), and 22 (`starttime`).

The process name is enclosed in parentheses and can contain spaces and closing
parentheses. Splitting the entire line on whitespace shifts field positions.
Locate the end of the name before splitting the remaining fields, and relate
your parser's indices to the documented field numbers.

**Rust to learn:** String slices, indexing a parsed sequence safely, `u64`
counters, and returning parse errors. Keep file access separate from parsing
so that sample text can be checked without a live process.

**Linux to learn:** `utime` and `stime` are accumulated user and kernel CPU
time in clock ticks. `starttime` identifies when this process began, in ticks
since boot. These are counters, not percentages.

**Check:** Parse a known sample and verify each value by its documented field
number. Include a name with spaces and parentheses when checking your parser.
If the project already has parser tests, run them. Add tests if useful for your
learning; a new test suite is not a prerequisite for the next stage.

## 5. Turn two snapshots into CPU usage

**Goal:** Measure CPU use over an interval and add a `CPU%` column.

Collect a snapshot, wait for an interval, then collect another. Match processes
using both PID and `starttime`; a reused PID must not connect two unrelated
processes. Begin by reporting CPU only for processes found in both snapshots.

Obtain clock ticks per second through `libc::sysconf(libc::_SC_CLK_TCK)` and
check its result. Measure the actual elapsed interval with
`std::time::Instant` rather than assuming a requested sleep lasted exactly as
long as requested. Record snapshot timestamps at a consistent point in collection.

```text
old_ticks = old_utime + old_stime
new_ticks = new_utime + new_stime
cpu_seconds = (new_ticks - old_ticks) / ticks_per_second
cpu_percent = 100 * cpu_seconds / elapsed_seconds
```

Convert to floating point before divisions that need fractional results.
This defines `100%` as one logical CPU; a multithreaded process may exceed it.

**Rust to learn:** Persistent state, borrowing values from two collections,
matching keys, numeric conversions, and `Duration` versus `Instant`. Depending
on the collection you choose, explore `Hash`, `Eq`, and `PartialEq` when needed.
Understand the small FFI call and the contract of its `unsafe` block.

**Linux to learn:** The difference between accumulated time and a rate; user
versus kernel CPU time; PID reuse; and system clock ticks versus elapsed seconds.

**Check:** Observe both idle and busy processes. Explain one calculation using
two sets of counters and a measured interval. A comparison with `top` is useful,
but sampling times and percentage conventions can differ.

## 6. Refresh the table in a terminal

**Goal:** Show successive frames using current process values.

Keep the previous snapshot, collect a new one, calculate CPU, display the new
snapshot's fields, then retain it for the next calculation. Borrow process
values for display where that keeps ownership simple.

Use terminal operations to clear and redraw the table. Read the terminal size
and limit rows to the available height. Move to the alternate screen so that
the normal terminal contents can return when the program exits. The reference
implementation uses `crossterm` for terminal operations.

**Rust to learn:** Borrowed rows, mutable state, passing a writer, and propagating
I/O errors. Keep collection, CPU calculation, and drawing understandable.

**Linux to learn:** Terminal output is a stream of bytes. Cursor movement,
screen clearing, and terminal dimensions affect what the user sees.

**Check:** Watch several refreshes without accumulating a new table below the
old one. Resize the terminal vertically and confirm that the displayed row
count adapts. Check that memory and state come from the newest snapshot.

## 7. Add keyboard input and own terminal cleanup

**Goal:** Quit with `q` and restore the terminal when leaving the application.

Introduce keyboard events and raw mode. Raw mode lets the program react to
individual keys without waiting for Enter, but changes normal terminal input
behavior. Initially trace both setup and cleanup explicitly so that you
understand which operations must be paired.

Then introduce a `TerminalSession` type that owns the terminal session and
restores its mode and screen in `Drop`. Handle failure partway through setup
by undoing work that has already succeeded. Cleanup in `Drop` must not panic
if restoring the terminal fails.

**Rust to learn:** Resource ownership, constructors that return `Result`,
`Drop`, and cleanup during early returns and panic unwinding.

**Linux to learn:** Raw mode, alternate screens, keyboard input, and why abrupt
termination such as `SIGKILL` cannot rely on ordinary cleanup code.

**Check:** Press `q` and use the shell normally afterward. Trace an error return
after session creation and explain why cleanup runs. Treat dedicated signal
handling as an optional extension, not a requirement for this stage.

## 8. Keep refresh and keyboard input responsive

**Goal:** Refresh without key presses and handle keys without waiting for a
blocking sleep to end.

Replace a simple sleep loop with an event loop. Keep a deadline for the next
refresh. Use `crossterm::event::poll` to wait until a key arrives or the time
remaining until that deadline expires. Read an event when one is available,
then independently check whether a refresh is due.

Keep refresh deadlines separate from the timestamps used to calculate CPU.
After collecting a new snapshot, retain the previous/new snapshot relationship
and their measured interval. Do not reset the refresh deadline on every key
press, or frequent input can postpone updates indefinitely.

**Rust to learn:** `enum` variants and pattern matching in events, control flow,
state across loop iterations, and saturating duration calculations.

**Linux to learn:** Coordinating input and periodic work without busy waiting.

**Check:** The table refreshes when you press nothing. Press several unrelated
keys and confirm updates continue. Press `q` between refreshes and check that
it exits promptly.

## 9. Add sorting controls and finish the core project

**Goal:** Choose which processes are visible when the terminal cannot show them all.

Introduce `SortMode` and retain the selected mode in the event loop:

| Key | Order |
| --- | --- |
| `p` | PID ascending |
| `c` | CPU descending, then PID ascending for equal values |
| `m` | RSS descending, with missing values last |

Sort all candidate rows before applying the terminal height limit. Explore
`sort_by`, closures, `total_cmp` for floating-point values, and the ordering of
`Option` as they become relevant. Changes may take effect on the next refresh.

**Rust to learn:** An enum for application state, comparison functions,
closures, and borrowing the chosen mode when rendering a frame.

**Linux to learn:** Sorting and sampling are choices made by the monitor, not
properties supplied by `/proc` as a ready-made table.

**Check:** Switch among all three modes. CPU and memory modes should show the
largest measured values first. Confirm that quitting still restores the terminal.

The core project is now complete. You have connected Rust ownership, error
handling, modules, traits, closures, and resource cleanup to real Linux process
data and terminal behavior. Optional work can wait while you move on to the
directory analyzer in the [learning roadmap](../README.md#learning-roadmap).

## Useful references

Read the relevant part when a stage needs it; there is no need to read every
manual before starting.

- [Rust standard library](https://doc.rust-lang.org/std/): search for the specific
  function or type named in a stage.
- [`proc(5)`](https://man7.org/linux/man-pages/man5/proc.5.html): the `/proc` interface.
- [`proc_pid_status(5)`](https://man7.org/linux/man-pages/man5/proc_pid_status.5.html):
  process fields and memory units.
- [`proc_pid_stat(5)`](https://man7.org/linux/man-pages/man5/proc_pid_stat.5.html):
  CPU counters and process start time.
- [`sysconf(3)`](https://man7.org/linux/man-pages/man3/sysconf.3.html): clock ticks per second.
- [`crossterm` documentation](https://docs.rs/crossterm/0.29.0/crossterm/):
  terminal operations and events used by the reference implementation.
