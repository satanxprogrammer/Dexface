//! Persistent user settings for Dexface.
//!
//! The format is deliberately simple key/value text so the settings service
//! has no serialization dependencies and remains easy to inspect or edit.

use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::{Appearance, PanelPosition, ShellSettings};
use dextk::Color;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SettingsStore {
    path: PathBuf,
}

impl SettingsStore {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    pub fn default_path() -> PathBuf {
        if let Some(config_home) = env::var_os("XDG_CONFIG_HOME") {
            return PathBuf::from(config_home).join("dexface/settings.conf");
        }
        if let Some(home) = env::var_os("HOME") {
            return PathBuf::from(home).join(".config/dexface/settings.conf");
        }
        PathBuf::from(".config/dexface/settings.conf")
    }

    pub fn user() -> Self {
        Self::new(Self::default_path())
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn load(&self) -> io::Result<ShellSettings> {
        match fs::read_to_string(&self.path) {
            Ok(contents) => parse_settings(&contents),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                Ok(ShellSettings::default())
            }
            Err(error) => Err(error),
        }
    }

    pub fn save(&self, settings: &ShellSettings) -> io::Result<()> {
        let parent = self.path.parent().unwrap_or_else(|| Path::new("."));
        fs::create_dir_all(parent)?;

        let temporary = self.path.with_extension("conf.tmp");
        fs::write(&temporary, format_settings(settings))?;
        if let Err(error) = fs::rename(&temporary, &self.path) {
            let _ = fs::remove_file(&temporary);
            return Err(error);
        }
        Ok(())
    }
}

pub fn parse_settings(contents: &str) -> io::Result<ShellSettings> {
    let mut settings = ShellSettings::default();

    for (line_number, raw_line) in contents.lines().enumerate() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        let (key, value) = line.split_once('=').ok_or_else(|| {
            invalid_data(line_number, "expected key=value")
        })?;
        let key = key.trim();
        let value = value.trim();

        match key {
            "appearance" => {
                settings.appearance = match value {
                    "dark" => Appearance::Dark,
                    "light" => Appearance::Light,
                    "system" => Appearance::System,
                    _ => return Err(invalid_data(line_number, "invalid appearance")),
                };
            }
            "accent" => settings.accent = parse_color(value)
                .ok_or_else(|| invalid_data(line_number, "accent must be #RRGGBB"))?,
            "panel_position" => {
                settings.panel_position = match value {
                    "top" => PanelPosition::Top,
                    "bottom" => PanelPosition::Bottom,
                    "left" => PanelPosition::Left,
                    "right" => PanelPosition::Right,
                    _ => return Err(invalid_data(line_number, "invalid panel position")),
                };
            }
            "panel_size" => {
                let size = value.parse::<u16>()
                    .map_err(|_| invalid_data(line_number, "panel size must be a number"))?;
                if !(24..=128).contains(&size) {
                    return Err(invalid_data(line_number, "panel size must be between 24 and 128"));
                }
                settings.panel_size = size;
            }
            "show_seconds" => settings.show_seconds = parse_bool(value)
                .ok_or_else(|| invalid_data(line_number, "expected true or false"))?,
            "animations" => settings.animations = parse_bool(value)
                .ok_or_else(|| invalid_data(line_number, "expected true or false"))?,
            "reduce_transparency" => settings.reduce_transparency = parse_bool(value)
                .ok_or_else(|| invalid_data(line_number, "expected true or false"))?,
            _ => return Err(invalid_data(line_number, "unknown setting")),
        }
    }

    Ok(settings)
}

pub fn format_settings(settings: &ShellSettings) -> String {
    let appearance = match settings.appearance {
        Appearance::Dark => "dark",
        Appearance::Light => "light",
        Appearance::System => "system",
    };
    let panel_position = match settings.panel_position {
        PanelPosition::Top => "top",
        PanelPosition::Bottom => "bottom",
        PanelPosition::Left => "left",
        PanelPosition::Right => "right",
    };

    format!(
        "# Dexface desktop preferences\nappearance={appearance}\naccent=#{:02X}{:02X}{:02X}\npanel_position={panel_position}\npanel_size={}\nshow_seconds={}\nanimations={}\nreduce_transparency={}\n",
        settings.accent.red,
        settings.accent.green,
        settings.accent.blue,
        settings.panel_size,
        settings.show_seconds,
        settings.animations,
        settings.reduce_transparency,
    )
}

fn parse_bool(value: &str) -> Option<bool> {
    match value {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

fn parse_color(value: &str) -> Option<Color> {
    let hex = value.strip_prefix('#')?;
    if hex.len() != 6 {
        return None;
    }
    let red = u8::from_str_radix(&hex[0..2], 16).ok()?;
    let green = u8::from_str_radix(&hex[2..4], 16).ok()?;
    let blue = u8::from_str_radix(&hex[4..6], 16).ok()?;
    Some(Color::rgb(red, green, blue))
}

fn invalid_data(line: usize, message: &'static str) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        format!("settings line {}: {message}", line + 1),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_round_trip() {
        let original = ShellSettings {
            appearance: Appearance::Light,
            accent: Color::rgb(32, 128, 240),
            panel_position: PanelPosition::Left,
            panel_size: 56,
            show_seconds: true,
            animations: true,
            reduce_transparency: false,
        };
        let parsed = parse_settings(&format_settings(&original)).unwrap();
        assert_eq!(parsed, original);
    }

    #[test]
    fn rejects_invalid_panel_sizes() {
        assert!(parse_settings("panel_size=500").is_err());
    }

    #[test]
    fn ignores_comments_and_blank_lines() {
        let parsed = parse_settings("# preferences\n\nappearance=light\n").unwrap();
        assert_eq!(parsed.appearance, Appearance::Light);
    }

    #[test]
    fn store_loads_defaults_when_file_is_missing() {
        let path = std::env::temp_dir()
            .join(format!("dexface-settings-missing-{}.conf", std::process::id()));
        let _ = fs::remove_file(&path);
        let loaded = SettingsStore::new(path).load().unwrap();
        assert_eq!(loaded, ShellSettings::default());
    }
}
