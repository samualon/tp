use anyhow::{Result, anyhow};

pub(crate) fn provide_shell_command(shell: &str) -> Result<()> {
    match shell {
        "bash" | "zsh" => {
            println!(
                "tp() {{
                    local dir
                    dir=\"$(command tp \"$@\")\" || return
                    [ -n \"$dir\" ] && cd -- \"$dir\"
                }}
                "
            );
            Ok(())
        }
        "fish" => {
            println!(
                "function tp
                    set -l dir (command tp $argv)
                    or return
                    test -n \"$dir\"; and cd -- $dir
                end"
            );
            Ok(())
        }
        _ => Err(anyhow!("tp: unknown shell in shell config: {}", shell)),
    }
}

struct Config {
    max_search_depth: u8,
    min_search_depth: u8,
    use_ignore_files: bool,
    ignore_hidden: bool,
    disable_woosh: bool,
    case_sensitive: bool
}