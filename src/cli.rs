use clap::{Parser, ValueEnum};

use crate::theme::Theme;

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum GazeMode {
    Auto,
    Mouse,
    Random,
}

#[derive(Parser, Debug)]
pub struct Cli {
    #[arg(long, value_enum, default_value = "auto")]
    pub mode: GazeMode,

    #[arg(long)]
    pub fetch: bool,

    #[arg(long, value_enum, default_value = "mono")]
    pub theme: Theme,
}
