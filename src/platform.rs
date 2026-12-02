use std::process::Command;

pub fn os() -> &'static str {
    std::env::consts::OS
}

pub fn has_prog(prog: &str) -> bool {
    #[cfg(target_os = "windows")]
    {
        Command::new("where")
            .arg(prog)
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    }
    #[cfg(not(target_os = "windows"))]
    {
        Command::new("which")
            .arg(prog)
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    }
}

pub fn backend_ddc() -> &'static str {
    // Herramienta DDC recomendada por OS
    #[cfg(target_os = "linux")]
    { "ddcutil" }
    #[cfg(target_os = "windows")]
    { "ControlMyMonitor.exe / ControlMyMonitor (NirSoft) o ddcutil-w64" }
    #[cfg(target_os = "macos")]
    { "m1ddc / ddcctl" }
    #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
    { "ddcutil" }
}

pub fn kscreen_available() -> bool {
    #[cfg(target_os = "linux")]
    { has_prog("kscreen-doctor") }
    #[cfg(not(target_os = "linux"))]
    { false }
}

pub fn ddc_available() -> bool {
    #[cfg(target_os = "linux")]
    { has_prog("ddcutil") }
    #[cfg(target_os = "windows")]
    { has_prog("ControlMyMonitor.exe") || has_prog("ddcutil") }
    #[cfg(target_os = "macos")]
    { has_prog("m1ddc") || has_prog("ddcctl") || has_prog("ddcutil") }
    #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
    { false }
}
