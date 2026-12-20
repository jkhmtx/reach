# Reach

Extend your grasp!

Reach is a CLI tool that builds a dependency graph of your code.

From a single entrypoint, Reach walks the dependency graph and prints it to `stdout`. How you use it from there is up to you!

Reach supports Rust module declarations (WIP).

Reach runs on Unix (Linux and macOS). Windows is not supported.

## Usage

### Print a graph to stdout (WIP)

```shell-session
$ reach [entrypoint file path]
```

Example output for `reach src/main.rs`:

```text
src/graph.rs=src/graph/node.rs
src/main.rs=src/cli.rs
src/main.rs=src/graph.rs
```

Each line is one edge, `from=to`. Paths are relative to the current directory. Lines are sorted by the `from` path, then by the `to` path. Paths are compared by their bytes, the same order as `LC_ALL=C sort`. Each file is read once, so import cycles do not repeat.

Paths are written as their raw bytes. A path that is not valid UTF-8 is written unchanged, so the output is not always valid UTF-8.

### Help and version

```shell-session
$ reach --help
$ reach --version
```

`--help` (`-h`) prints the help text and `--version` (`-V`) prints the version. Both print to `stderr` and exit with a non-zero code.

Reach prints only the graph to `stdout`. Errors, warnings and help text go to `stderr`.

### Rust (WIP)

Reach follows `mod` declarations. In `src/main.rs`, `mod cli;` resolves to `src/cli.rs` or `src/cli/mod.rs`. In `src/graph.rs`, `mod node;` resolves to `src/graph/node.rs` or `src/graph/node/mod.rs`.
