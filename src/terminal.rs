use std::io::{self, Write};

pub struct TerminalGuard;

impl TerminalGuard {
    ///creates a new terminal state
    pub fn new() -> Self {
        print!("\x1b[2J\x1b[?25l");
        let _ = io::stdout().flush();
        Self
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        print!("\x1b[?25h\x1b[0m");
        let _ = io::stdout().flush();
    }
}
