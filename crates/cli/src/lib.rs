use clap::{Parser, ValueEnum};
use clap_complete::Shell;

#[derive(Debug, Parser)]
#[command(
    name = "json5-fmt",
    version,
    about = "High-performance JSON/JSONC/JSON5/JSONA formatter",
    disable_help_subcommand = true,
    disable_version_flag = true
)]
pub struct Cli {
    #[arg(short = 'f', long)]
    pub fix: bool,
    #[arg(short = 'v', long)]
    pub version: bool,
    #[arg(long, hide = true, value_name = "SHELL")]
    pub completions: Option<CompletionShell>,
    #[arg(
        value_name = "files",
        num_args = 1..,
        required_unless_present_any = ["completions", "version"]
    )]
    pub files: Vec<String>,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
pub enum CompletionShell {
    Bash,
    Elvish,
    Fish,
    #[value(alias = "pwsh")]
    Powershell,
    Zsh,
}

impl CompletionShell {
    pub fn to_shell(self) -> Shell {
        match self {
            CompletionShell::Bash => Shell::Bash,
            CompletionShell::Elvish => Shell::Elvish,
            CompletionShell::Fish => Shell::Fish,
            CompletionShell::Powershell => Shell::PowerShell,
            CompletionShell::Zsh => Shell::Zsh,
        }
    }
}
