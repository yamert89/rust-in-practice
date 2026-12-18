# Rust in Practice

Learn Rust by building useful Linux tools, one small working step at a time.

This repository records my practice as a Rust beginner. I am not a Rust expert
or a Linux systems programming specialist. The code reflects my current
understanding and may contain mistakes or choices that an experienced developer
would make differently. Treat it as learning material, not as production guidance.
Constructive feedback with explanations is welcome.

## How to practice

You can build each project yourself. You do not need to copy the implementation
here or use an AI agent to follow the plans.

1. Pick a project and read its work plan.
2. Choose one small stage with a result you can observe.
3. Inspect the Linux interface the stage uses, then write your own code.
4. Run the program and check its behavior.
5. Ask for a focused review if you need help. Fix important issues, understand
   why they matter, and move on when the stage works.

The aim is to learn Rust and Linux together: where data comes from, what units
it uses, how resources are managed, and what happens when an operation fails.
Introduce language features when the application needs them. A finished small
tool is a useful milestone; optional polish can wait.

## Projects

Each project lives in its own directory at the repository root and has its own
Cargo package. Run Cargo commands from that project's directory.

| Project | Status | What you build | Start here |
| --- | --- | --- | --- |
| `mytop` | Core learning scope complete | An interactive process monitor using `/proc` | [Overview](mytop/README.md) · [Work plan](mytop/PLAN.md) |
| `mydu` | Core learning scope complete | A directory analyzer with logical and allocated sizes, hard-link accounting, and readable output | [Overview](mydu/README.md) · [Work plan](mydu/PLAN.md) |

The implementation is available as a reference. If you want to solve the stages
independently, begin with the work plan and create your own Cargo project before
reading `src/`.

## Learning roadmap

The first two projects, `mytop` and `mydu`, include implementations and work
plans. The remaining entries are future practice ideas. The order and depth
can be adapted to your interests.

| # | Project | Rust practice | Linux practice |
| --- | --- | --- | --- |
| 1 | [Process monitor: `mytop`](mytop/README.md) | Ownership and borrowing with state, enums, modules, closures, `Drop` | `/proc`, CPU counters, terminal output, keyboard input |
| 2 | [Directory analyzer: `mydu`](mydu/README.md) | Recursion, iterators, custom errors, generics and trait bounds when needed | Files, links, inodes, permissions, logical and allocated sizes |
| 3 | Task runner | Threads, `move`, channels, `Send`/`Sync`, shared state when needed | Child processes, pipes, exit codes, signals |
| 4 | Log watcher, a small multi-file `tail -f` | Buffers, byte slices, lifetimes, state and resource ownership | File descriptors, `inotify`, renaming and log rotation |
| 5 | Local key-value service and client | Crate boundaries, traits, serialization, then `async`/`await` | Unix sockets, TCP, protocols, nonblocking I/O, systemd |
| 6 | File viewer using `mmap` (advanced) | FFI, `unsafe`, pointers, safe wrappers | Virtual memory, pages, `mmap`/`munmap` |
| 7 | TCP proxy with traffic counters | `async`/`await`, byte buffers, task ownership and cancellation | TCP, DNS, bidirectional transfer, half-closes, timeouts, slow receivers |

## Working with a mentor agent

The repository includes an English example of the
[`rust-linux-mentor` skill](.agents/skills/rust-linux-mentor/SKILL.md).
It describes the learning approach used here. The learner writes the application;
the agent gives direction, explains Rust and Linux APIs, and reviews the current
code. It provides implementations or edits only when asked.

The file is stored at `.agents/skills/rust-linux-mentor/SKILL.md`. In an agent
that supports repository skills, select or invoke `rust-linux-mentor`. Otherwise,
provide the file as context and ask the agent to follow it. Automatic discovery
depends on the tool you use; keeping the file in the repository alone does not
activate it in every agent.

For example:

```text
Use the rust-linux-mentor skill from
.agents/skills/rust-linux-mentor/SKILL.md.
I am a Rust beginner working on mytop/PLAN.md, stage 2.
Explain the next small goal and the relevant Rust and Linux APIs.
Leave the implementation to me unless I ask you to write code.
```

After implementing a stage:

```text
Review my current code against stage 2 of the mytop work plan.
Explain important errors with a concrete example and a small suggested fix.
Do not edit files. Separate required fixes from optional improvements.
```

An agent's review can help you learn, but it can miss bugs. Check its reasoning
against the program's behavior and the relevant documentation.

## License

The code, documentation, and included skill example are available under the
[MIT License](LICENSE).
