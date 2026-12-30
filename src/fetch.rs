use std::env;
use sysinfo::System;

pub struct SystemInfo {
    hostname: String,
    os: String,
    kernel: String,
    cpu: String,
    wm: String,
    shell: String,
    used_memory: u64,
    total_memory: u64,
    uptime: u64,
}

impl SystemInfo {
    /// collects system info
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let system = System::new_all()?;
        Ok(Self {
            hostname: System::host_name().unwrap_or_else(|_| String::from("Unknown")),

            os: System::long_os_version().unwrap_or_else(|_| String::from("Unknown")),

            kernel: System::kernel_version().unwrap_or_else(|_| String::from("Unknown")),

            cpu: system
                .cpus()
                .first()
                .map(|cpu| cpu.brand().to_string())
                .unwrap_or_else(|| String::from("Unknown")),

            wm: env::var("XDG_CURRENT_DESKTOP").unwrap_or_else(|_| String::from("Unknown")),

            shell: env::var("SHELL").unwrap_or_else(|_| String::from("Unknown")),

            used_memory: system.used_memory(),
            total_memory: system.total_memory(),
            uptime: System::uptime()?,
        })
    }

    /// returns formatted system info
    pub fn lines(&self) -> Vec<String> {
        let used_gib = self.used_memory as f64 / 1024.0_f64.powi(3);
        let total_gib = self.total_memory as f64 / 1024.0_f64.powi(3);

        let hours = self.uptime / 3600;
        let minutes = (self.uptime % 3600) / 60;

        vec![
            Self::format_line("Host:", &self.hostname),
            Self::format_line("OS:", &self.os),
            Self::format_line("Kernel:", &self.kernel),
            Self::format_line("CPU:", &self.cpu),
            Self::format_line("WM:", &self.wm),
            Self::format_line("Shell:", &self.shell),
            Self::format_line("RAM:", &format!("{:.2}/{:.2} GiB", used_gib, total_gib)),
            Self::format_line("Uptime:", &format!("{}h {}m", hours, minutes)),
        ]
    }

    /// returns a formatted line
    fn format_line(label: &str, value: &str) -> String {
        format!("\x1b[1;36m{:<8}\x1b[0m {}", label, value)
    }

    /// refreshes dynamic system info
    pub fn refresh(&mut self, system: &mut System) -> Result<(), Box<dyn std::error::Error>> {
        system.refresh_memory();

        self.used_memory = system.used_memory();
        self.total_memory = system.total_memory();
        self.uptime = System::uptime()?;

        Ok(())
    }
}
