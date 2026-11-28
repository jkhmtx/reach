# Reach

Extend your grasp!

Reach is a CLI tool that builds a dependency graph of your code.

From a single entrypoint, Reach walks the dependency graph and prints it to `stdout`. How you use it from there is up to you!

Reach supports Rust module declarations (WIP).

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

Each line is one edge, `from=to`. Paths are relative to the current directory. Lines are sorted. Each file is read once, so import cycles do not repeat.

### Help and version

```shell-session
$ reach --help
$ reach --version
```

`--help` (`-h`) prints the help text and `--version` (`-V`) prints the version. Both print to `stderr` and exit with a non-zero code.

Reach prints only the graph to `stdout`. Errors, warnings and help text go to `stderr`.

### Rust (WIP)

Reach follows `mod` declarations. In `src/main.rs`, `mod cli;` resolves to `src/cli.rs` or `src/cli/mod.rs`. In `src/graph.rs`, `mod node;` resolves to `src/graph/node.rs` or `src/graph/node/mod.rs`.
