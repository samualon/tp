# tp

**Teleport instantly to any directory in your project.**

[![GitHub release](https://img.shields.io/github/v/release/samualon/tp?style=flat-square)](https://github.com/samualon/tp/releases)
![Rust](https://img.shields.io/badge/Rust-edition%202024-000000?style=flat-square&logo=rust&logoColor=white)

![Demo of tp in use](./assets/demo.gif)

`tp` is a project-scoped `cd`. Type `tp src` and land in the `src` directory inside the project you are already in. Type `tp main.rs` and land in the directory that contains `main.rs`.

The search never leaves the project. The boundary is the nearest `tp.toml` above your current directory, so a name can never send you to an unrelated part of the system.

No history database, no daemon, no background index. One binary, one config file, and one line of shell. It is a Rust utility for people who live in a shell.

## Why tp?

History-based jumpers like `zoxide` and `autojump` can only take you where
you've already been, and they rank guesses by how often you went there. That's
great for reaching a project, but inside one it turns into a gamble: `z src`
might land you in a different repo's `src`.

`tp` asks a different question: *where in this project is this name?*

- **Works on day one.** Cloned a repo a minute ago? `tp` already knows every
  directory in it. There's no history to build up first.
- **Same answer every time.** `tp src` always means this project's `src`,
  never one from another repo you visited more often.
- **Nothing to maintain.** No database to grow, prune or corrupt, no daemon,
  no ranking rules. The project tree is the source of truth.
- **Can't wander off.** The search stops at the `tp.toml` boundary.

Use `zoxide` to get to the project, and `tp` to move around inside it.

## Features

- **Project-scoped.** The search is bounded by the nearest `tp.toml`.
- **Files and directories.** A matching directory is the target. A matching file resolves to the directory that contains it.
- **Ignore-aware.** `.ignore` and `.gitignore` files are respected during the search.
- **Configurable.** `tp.toml` controls depth limits, ignore files, hidden entries, case sensitivity, and display options.
- **Root shortcut.** `tp /` jumps to the project root.
- **Shell-friendly output.** The target path goes to stdout. Messages and errors go to stderr.
- **User-friendly menu.** For multiple matches, a selection menu that allows Vim-like navigation appears.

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

For bash, add this to `~/.bashrc`:

```sh
eval "$(tp init bash)"
```

For zsh, add this to `~/.zshrc`:

```sh
eval "$(tp init zsh)"
```

For fish, add this to `~/.config/fish/config.fish`:

```fish
tp init fish | source
```

Reload your shell configuration or open a new terminal.

## Set up a project

Mark the project root with an empty `tp.toml`:

```sh
cd ~/code/myproject
touch tp.toml
```

An empty `tp.toml` marks the project root and uses all default settings.

If no `tp.toml` is found when you run `tp`, it asks whether to create one in the current directory. You can accept the defaults or configure the search interactively.

## Configuration

The available keys and their defaults are:

| Key | Default | Description |
| --- | --- | --- |
| `max_search_depth` | `0` | Maximum depth below the project root. `0` means no limit. Direct children are depth `1`. |
| `min_search_depth` | `0` | Minimum depth below the project root. `0` means no minimum. |
| `use_ignore_files` | `true` | Respect `.ignore` and `.gitignore` files when true. |
| `ignore_hidden` | `false` | Skip hidden files and directories when true. |
| `disable_woosh` | `false` | Hide the `»»»  Wooosh  »»»` banner when true. |
| `case_sensitive` | `false` | Require exact case when true. Case-insensitive matching is ASCII-only. |

Example:

```toml
max_search_depth = 4
min_search_depth = 1
use_ignore_files = true
ignore_hidden = true
disable_woosh = false
case_sensitive = true
```

## Usage

```console
$ tp src
»»»  Wooosh  »»»
$ pwd
/home/you/code/myproject/src
```

A matching file resolves to its directory:

```console
$ tp main.rs
»»»  Wooosh  »»»
$ pwd
/home/you/code/myproject/src
```

On multiple matches, a selection menu is shown:
```console
$ tp wheel
Select a match for 'wheel' (3 found, q/ESC to cancel):
  myproject    (file 'wheel')
  myproject/assets/cars/wheel
> myproject/assets/trains      (file 'wheel')
```

Jump back to the project root:

```console
$ tp /
»»»  Wooosh  »»»
$ pwd
/home/you/code/myproject
```

Basic options:

- `tp -h` or `tp --help` prints the help text.
- `tp -V` or `tp --version` prints the version.
- `tp -- <name>` searches for a literal name that starts with `-`, such as `tp -- -h`.

## Current limitations

- Exact names only. No fuzzy matching (yet).
- Aliases and configurable sorting are not implemented.
- Case-insensitive matching is ASCII-only.
- Shell integration is available for bash, zsh, and fish.
- Linux is the tested platform.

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

## License
Copyright 2026 samualon

Licensed under the Apache License, Version 2.0 (the "License");

You may obtain a copy of the License at

       http://www.apache.org/licenses/LICENSE-2.0