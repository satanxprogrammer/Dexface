use std::env;
use std::process::ExitCode;

use dex_shell::settings::SettingsStore;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("dex-settings: {message}");
            ExitCode::from(2)
        }
    }
}

fn run() -> Result<(), String> {
    let mut args = env::args().skip(1);
    let command = args.next().unwrap_or_else(|| "show".to_owned());
    let store = SettingsStore::user();
    let mut settings = store.load().map_err(|error| error.to_string())?;

    match command.as_str() {
        "show" => {
            println!("Settings file: {}", store.path().display());
            print!("{}", dex_shell::settings::format_settings(&settings));
        }
        "reset" => {
            settings = dex_shell::ShellSettings::default();
            store.save(&settings).map_err(|error| error.to_string())?;
            println!("Restored Dexface default preferences.");
        }
        "set" => {
            let key = args.next().ok_or_else(usage)?;
            let value = args.next().ok_or_else(usage)?;
            if args.next().is_some() {
                return Err(usage());
            }
            let line = format!("{key}={value}\n");
            let current = dex_shell::settings::format_settings(&settings);
            let mut lines = current.lines()
                .filter(|line| !line.starts_with(&format!("{key}=")))
                .map(str::to_owned)
                .collect::<Vec<_>>();
            lines.push(line.trim().to_owned());
            settings = dex_shell::settings::parse_settings(&lines.join("\n"))
                .map_err(|error| error.to_string())?;
            store.save(&settings).map_err(|error| error.to_string())?;
            println!("Updated {key}.");
        }
        _ => return Err(usage()),
    }

    Ok(())
}

fn usage() -> String {
    "usage: dex-settings [show|reset|set KEY VALUE]\nkeys: appearance, accent, panel_position, panel_size, show_seconds, animations, reduce_transparency".to_owned()
}
