use clap::ValueEnum;

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum Theme {
    Kanagawa,
    Purple,
    Green,
    Red,
    Mono,
}

impl Theme {
    ///resets terminal formatting
    pub const RESET: &'static str = "\x1b[0m";

    /// returns the eye color for the selected theme
    pub fn eye_color(&self) -> &'static str {
        match self {
            Self::Kanagawa => "\x1b[38;2;126;156;216m",
            Self::Purple => "\x1b[38;2;187;154;247m",
            Self::Green => "\x1b[38;2;158;206;106m",
            Self::Red => "\x1b[38;2;247;118;142m",
            Self::Mono => "\x1b[38;2;255;255;255m",
        }
    }
}
