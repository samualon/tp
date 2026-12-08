pub(crate) fn provide_shell_command(shell: &str) {
    match shell {
        "bash" | "zsh" => println!(
            "tp() {{
                local dir
                dir=\"$(command tp \"$@\")\" || return
                [ -n \"$dir\" ] && cd -- \"$dir\"
            }}
            "
        ),
        "fish" => println!(
            "function tp
                set -l dir (command tp $argv)
                or return
                test -n \"$dir\"; and cd -- $dir
            end"
        ),
        _ => println!(
            "echo tp: {} is not a known or supported shell. Check your shell config file.",
            shell
        ),
    }
}
