//! Minimal command-line interface for the Liquid Sonics Seventh Heaven Professional helper binary.

use std::env;

pub enum Command {
    Version,
    Help,
    Install,
    Repair,
    Uninstall,
    Unknown(String),
}

pub fn parse() -> Command {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()).unwrap_or("") {
        "--version" | "-v" => Command::Version,
        "--help"    | "-h" => Command::Help,
        "install"          => Command::Install,
        "repair"           => Command::Repair,
        "uninstall"        => Command::Uninstall,
        other              => Command::Unknown(other.to_string()),
    }
}

pub fn help_text() -> &'static str {
    "Liquid Sonics Seventh Heaven Professional v3.3.18 - Windows helper\n\
     \n\
     USAGE:\n\
         liquid-sonics-seventh-heaven-professional-helper <COMMAND>\n\
     \n\
     COMMANDS:\n\
         install    Install or update Liquid Sonics Seventh Heaven Professional\n\
         repair     Repair a broken installation\n\
         uninstall  Remove Liquid Sonics Seventh Heaven Professional and its config\n\
         --version  Print version and exit\n\
         --help     Show this help\n"
}
