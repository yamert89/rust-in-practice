# Build a directory size analyzer in Rust

Build a small Linux tool like `du`. Start by listing files in one directory,
then add recursive totals, size modes, and a way to report filesystem errors.

The core stages are implemented in this directory. To practice independently,
start in a separate Cargo project and use the code here as a reference after
trying each stage. If you use an agent, ask it to follow the
[mentor skill](../.agents/skills/rust-linux-mentor/SKILL.md) and review your code.

## 1. List files and read their lengths

**Goal** — Print the name and logical length of each regular file in a directory.

Create a small fixture and inspect it with `stat`:

```bash
demo=$(mktemp -d)
printf 'abc' > "$demo/small"
printf 'hello' > "$demo/longer"
stat -c '%n %s bytes' -- "$demo/small" "$demo/longer"
```

Read a directory path from `args_os()` and keep it in a `PathBuf`. Use
`std::fs::read_dir` for the entries and `symlink_metadata()` for their types and
lengths. Keep entry names as `OsString` and convert them for display.

**Rust to learn** — `PathBuf`, `OsString`, `Result`, `?`, and a struct for a row
with a name and a numeric size.

**Linux to learn** — A directory contains entries with names. A file's logical
length is part of its metadata, and Linux paths can contain bytes that are
invalid UTF-8.

**Check** — Print the two files with sizes 3 and 5 bytes. Compare the sizes with
`stat`. Accept a directory path that contains spaces.

## 2. Add recursive directory totals

**Goal** — Give each immediate subdirectory one row with a total for its subtree.

Add nested data to the same fixture:

```bash
mkdir -p "$demo/child/deeper"
printf 'abcd' > "$demo/child/file"
printf '123456' > "$demo/child/deeper/file"
```

Make the scanning function call itself when it encounters a directory. Sum the
sizes returned by that call and use the total in the parent directory's row.
Regular files end the recursion with their measured size. Skip symbolic links
and special entries encountered in the walk.

**Rust to learn** — Recursive calls, borrowing paths, and summing sizes with
`iter().map(...).sum()`.

**Linux to learn** — A directory is itself a filesystem object. For this
project, a directory row accounts for file contents in the subtree and
excludes the directory's own allocation.

**Check** — The selected directory has a `child` row of 10 bytes. The two nested
files contribute to that row.

## 3. Compare apparent and allocated size

**Goal** — Add `--allocated` and observe how a sparse file differs between modes.

```bash
truncate -s 1M -- "$demo/sparse"
stat -c 'length=%s blocks=%b bytes_per_block=%B' -- "$demo/sparse"
```

Represent the mode with an enum. Use `metadata.len()` for apparent bytes
and `metadata.blocks() * 512` for allocated bytes. Use the same mode for every
recursive call.

**Rust to learn** — Enums, `match`, and methods made available by importing
the Unix `MetadataExt` trait.

**Linux to learn** — Sparse regions contribute to logical length. Allocation
counts the blocks the filesystem reports for a file. Linux expresses the
reported block count in units of 512 bytes. Read the
[field definitions in inode(7)](https://man7.org/linux/man-pages/man7/inode.7.html).

**Check** — The logical size of `sparse` is 1,048,576 bytes. Calculate its
allocated size from the block count reported on your filesystem and compare it
with the program.

## 4. Count hard links once

**Goal** — Count one file once even if two names point to its inode.

```bash
ln -- "$demo/small" "$demo/another-name"
ln -s -- small "$demo/symbolic"
stat -c '%n device=%d inode=%i links=%h type=%F' -- \
  "$demo/small" "$demo/another-name" "$demo/symbolic"
```

Store `(metadata.dev(), metadata.ino())` pairs in a `HashSet`. Create one set for
the scan and pass it through each recursive call by mutable reference. Use the
return value of `insert` to decide whether to assign the size or zero.

**Rust to learn** — Tuples as keys, a hash set, and sharing mutable state across
recursive calls.

**Linux to learn** — Hard links are names for the same inode. A symbolic link
has its own metadata and stores a target path. Device and inode together
identify the file across filesystem boundaries.

**Check** — The rows for `small` and `another-name` add up to 3 bytes in apparent
mode, and `symbolic` is skipped. Move one hard link into `child` and check that
the total across both locations still counts the file once. The walk order
determines which location receives the size.

## 5. Sort and format the output

**Goal** — Show the largest entries first and support `--human-readable`.

Sort the rows by their numeric sizes in descending order. Format a size only
when rendering the row. For readable sizes, repeatedly divide by 1024 and
move through a fixed array from `B` up to `EiB`. Use floating-point division to
retain a fractional part. The reference uses one decimal place and omits a
trailing `.0`.

**Rust to learn** — Comparators and closures, fixed arrays, numeric conversion,
and `format!`.

**Linux to learn** — Binary units are powers of 1024. The display unit is
separate from the kind of size being measured.

**Check** — Compare `1023 B`, `1 KiB`, and `1.5 KiB` for 1023, 1024, and 1536
bytes. Verify that switching the display format preserves the row order within
a size mode.

## 6. Report failures with the path

**Goal** — A scan that fails prints which path caused the problem and exits
with a nonzero status.

Define a small `ScanError` that owns a path and the original `io::Error`.
Use `map_err` to add context before propagating an error with `?`. If opening
a directory or advancing its iterator fails, use the directory's path. If
reading metadata fails, use the individual entry's path. Let recursion pass
the error back to the caller.

Use `Display` to format the error and `Error` so it can be returned through
`Box<dyn Error>`. At the CLI boundary, print errors to standard error and
return `ExitCode::FAILURE`.

**Rust to learn** — Custom error types, `Debug`, `Display`, `Error`, and the
difference between handling and propagating a `Result`.

**Linux to learn** — A directory can be opened successfully and still fail
later during iteration. Permission changes or disappearing entries can affect
later operations. The shell uses the exit status to tell success from failure.

**Check** — Run the program with a missing directory. The diagnostic includes
the path and the shell sees a nonzero exit status. Check that a valid scan
still succeeds.

## 7. Make argument parsing independently testable

**Goal** — Read the required path followed by optional flags in either order.

Read argument values in `main` with `args_os().skip(1)`. Pass them into a
parser that takes `T: IntoIterator<Item = OsString>` so the same function can
accept process arguments or a collection in a test. Call `into_iter()`, take
the first item as the path, and inspect the rest as flags. Return the parsed
path and settings together.

**Rust to learn** — Generic functions, trait bounds, associated item types,
and the difference between `IntoIterator` and `Iterator`.

**Linux to learn** — The process receives its argument list from the caller.
Each path or flag is a separate argument, so the parser can keep path data in
OS-native strings.

**Check** — Feed the parser a path and both flags from a vector. From the
terminal, run with both flag orders and then try an unknown flag.

## 8. Check the command as a separate process

**Goal** — Verify the behavior a shell sees when it runs the compiled tool.

Put the integration check in `tests/cli.rs`. Use
`Command::new(env!("CARGO_BIN_EXE_mydu"))` to start the compiled program and
`.arg(...)` to pass each argument. Use `.output()` to collect the exit status,
standard output, and standard error.

**Rust to learn** — Cargo integration tests, the `Command` API, and inspecting
a child's output.

**Linux to learn** — A child process receives its own arguments and reports an
exit status to its caller. Standard output and standard error are separate
streams.

**Check** — Give the child a nonexistent path and confirm it returns a nonzero
status. Run the existing tests from `mydu/` with `cargo test --locked`.

The core project is complete when a scan can report both kinds of size,
count hard links once, and explain failures with a path. See the
[project overview](README.md) for the reference program's commands and limits.

## Useful references

- [`read_dir`](https://doc.rust-lang.org/std/fs/fn.read_dir.html) — directory
  entries, iteration errors, and ordering.
- [Unix `MetadataExt`](https://doc.rust-lang.org/std/os/unix/fs/trait.MetadataExt.html)
  — file identity, link count, and allocation.
- [`inode(7)`](https://man7.org/linux/man-pages/man7/inode.7.html) — Linux file
  metadata and its units.
- [Cargo integration tests](https://doc.rust-lang.org/cargo/reference/cargo-targets.html#integration-tests)
  — test targets and access to a package binary.
