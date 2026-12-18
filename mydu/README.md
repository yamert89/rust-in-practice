# mydu

A small Linux directory size analyzer written while learning Rust. The core
learning scope is complete. Use this implementation as a reference for the
[step-by-step work plan](PLAN.md).

## What it does

- Recursively scans a directory and prints one row per immediate regular file
  or subdirectory, largest first.
- Reports logical bytes by default and supports allocated bytes with
  `--allocated`.
- Counts a hard-linked file once per scan. Symbolic links encountered during
  the walk are skipped.
- Supports binary units such as KiB and MiB with `--human-readable`.
- Reports scan failures on standard error with the affected path and cause.

## Requirements and running

Use Linux and a stable Rust toolchain that supports edition 2024. From the
repository root, enter the project directory and run:

```bash
cd mydu
cargo run --release --locked -- .
cargo run --release --locked -- . --allocated
cargo run --release --locked -- . --allocated --human-readable
```

Replace `.` with the directory to scan. Pass the directory first. The two
flags can follow it in either order. Quote paths that contain spaces.

To build without scanning a directory:

```bash
cargo build --release --locked
```

## Reading the output

Each row shows a size and an entry name. For example, a directory containing a
1536-byte file named `notes` and a subdirectory named `data` with 4096 bytes of
file contents could produce this output with `--human-readable`:

```text
4 KiB      data
1.5 KiB    notes
```

| Mode | What the size reports |
| --- | --- |
| Default | The logical length of each regular file in bytes, from `Metadata::len()` |
| `--allocated` | Allocated bytes reported by Linux, calculated as `MetadataExt::blocks() * 512` |
| `--human-readable` | Formats the selected size in binary units. It can be combined with either size mode |

A sparse file can have a large logical length and use fewer allocated blocks.
See the [Linux inode documentation](https://man7.org/linux/man-pages/man7/inode.7.html)
for the fields that report these two values.

A subdirectory row sums the file sizes attributed to its subtree. When
multiple names refer to the same file inode on the same device, the first name
encountered receives the size and subsequent names contribute zero. This also
applies across subdirectories. The directory iterator determines which name
is visited first, and sorting happens after the sizes are calculated.

## Current limits

- Directory totals cover regular files. Space occupied by directories
  themselves is excluded.
- The output is limited to immediate children of the selected directory.
  Nested files contribute to their parent row.
- A failure while opening or iterating a directory, or reading entry metadata,
  stops the scan with a nonzero exit status.
- File names stay in OS-native form during the scan. The printed name uses
  replacement characters for bytes that cannot be displayed as UTF-8.

## Checks

Run these commands from `mydu/`:

```bash
cargo fmt --all -- --check
cargo test --locked
cargo build --locked
```

The tests cover recursive totals and sorting, sparse files, hard links,
formatted sizes, command-line argument parsing, and the exit status for a
missing directory. For a manual check, scan a small directory in both size
modes and compare a regular file with `stat`. Then scan a nonexistent path and
check the diagnostic and exit status.

See the [work plan](PLAN.md) to implement your own version, or return to the
[repository overview](../README.md).
