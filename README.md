# tp

**Teleport to a directory in your project.**

[![GitHub release](https://img.shields.io/github/v/release/samualon/tp?style=flat-square)](https://github.com/samualon/tp/releases)
![Rust](https://img.shields.io/badge/Rust-edition%202024-000000?style=flat-square&logo=rust&logoColor=white)

`tp` is a project-scoped `cd`. Type `tp src` and land in the `src` directory inside the project you are already in. Type `tp main.rs` and land in the directory that contains `main.rs`.

The search never leaves the project. The boundary is the nearest `tp.toml` above your current directory, so a name can never send you to an unrelated part of the system.

No history database, no daemon, no background index. One binary, one marker file, and a few lines of shell. It is a Rust utility for people who live in a shell.

## Why another directory jumper?

Tools like `zoxide` and `autojump` learn from your history and can jump anywhere. `fzf` lets you pick interactively. `tp` answers a narrower, deterministic question:

> Where in this project is this name?

The answer is read from the project tree on every run, not from a database. That makes `tp` predictable and keeps it from growing state, ranking rules, and pruning logic.

## Features

- **Project-scoped.** The search is bounded by the nearest `tp.toml`.
- **Files and directories.** A matching directory is the target. A matching file resolves to the directory that contains it.
- **Root shortcut.** `tp /` jumps to the project root.
- **Shell-friendly output.** The target path goes to stdout. Messages and errors go to stderr.
- **Standard library only.** No runtime dependencies.

## Requirements

- Linux. Other Unix systems will probably work, but only Linux is tested.
- A Rust toolchain to build from source. `tp` uses edition 2024.

## Install

From source:

```sh
git clone https://github.com/samualon/tp.git
cd tp
cargo install --path .
```

Directly from Git:

```sh
cargo install --git https://github.com/samualon/tp
```

`cargo install` places the binary in `~/.cargo/bin`. Make sure that directory is in your `PATH`.

## Shell setup

A program cannot change its parent shell's working directory. `tp` therefore prints the target path, and a shell function performs the `cd`.

Add this to `~/.bashrc` or `~/.zshrc`:

```sh
tp() {
    local dir
    dir="$(command tp "$@")" || return
    [ -n "$dir" ] && cd -- "$dir"
}
```

For fish, add this to `~/.config/fish/config.fish`:

```fish
function tp
    set -l dir (command tp $argv)
    test -n "$dir"; and cd -- $dir
end
```

The empty-output check matters. When nothing matches, `tp` prints an error to stderr and no path. On some shells, `cd ""` would send you home instead.

Reload your shell configuration or open a new terminal.

## Set up a project

Mark the project root with an empty `tp.toml`:

```sh
cd ~/code/myproject
touch tp.toml
git add tp.toml
```

Commit the marker so the project scope travels with the repository.

In 0.1.0 the file only marks the root. Configuration keys come later.

## Usage

```console
$ cd ~/code/myproject
$ tp src
== Wooosh ==>
$ pwd
/home/you/code/myproject/src
```

A matching file resolves to its directory:

```console
$ tp main.rs
== Wooosh ==>
$ pwd
/home/you/code/myproject/src
```

Jump back to the project root:

```console
$ tp /
== Wooosh ==>
$ pwd
/home/you/code/myproject
```

The shell function captures stdout, so only the `Wooosh` banner appears in the terminal. To get the path itself, bypass the function:

```sh
vim "$(command tp src)/main.rs"
```

## Matching rules

- Names are matched exactly and case-sensitively. `tp src` works. `tp src/parser` does not.
- A matching directory is returned as the target.
- A matching file returns its containing directory.
- The search is depth-first and stops at the first match. Directory order is whatever the filesystem returns; it is not sorted.
- The project boundary is the nearest ancestor containing `tp.toml`. `tp` never searches outside it.
- `tp /` is reserved for the project root.
- Entries whose names are not valid UTF-8 are skipped.

## Current limitations

Version 0.1.0 is intentionally small.

- First match only. There is no selection menu yet.
- Exact names only. No fuzzy matching.
- `tp.toml` is only a marker. Aliases, ignore lists, and depth limits are not implemented.
- `.gitignore` is not consulted. Directories such as `target/` and `node_modules/` are searched if they are inside the project.
- Not-found still exits with status 0 in 0.1.0. The shell functions above check for empty output instead.
- Symlinks are followed as directories. A recursive symlink can make the walk loop.
- Linux is the tested platform.

## Roadmap

- `tp.toml` configuration: aliases, ignore lists, depth limit
- `.gitignore`-aware traversal
- Interactive selection when several names match
- `clap`-based `--help` and `--version`
- Proper exit codes
- Man page and shell completions
- Test suite and CI
- Prebuilt release binaries

## Development

```sh
git clone https://github.com/samualon/tp.git
cd tp
touch tp.toml
cargo build
cargo run -- src
```

Formatting and lints:

```sh
cargo fmt --check
cargo clippy
```
