#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::path::Path;

/// Errors raised during `.theme` parsing, validation, or application.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ThemeError {
    InvalidHexColor { key: String, value: String },
    MissingField(&'static str),
    Io(String),
}

impl fmt::Display for ThemeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidHexColor { key, value } => {
                write!(
                    f,
                    "invalid hex color for '{key}': '{value}' (expected #RRGGBB)"
                )
            }
            Self::MissingField(field) => write!(f, "missing required theme field: {field}"),
            Self::Io(msg) => write!(f, "theme I/O error: {msg}"),
        }
    }
}

impl std::error::Error for ThemeError {}

/// Color scheme hint for GTK/Qt toolkits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorScheme {
    Dark,
    Light,
}

impl ColorScheme {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Dark => "prefer-dark",
            Self::Light => "prefer-light",
        }
    }
}

/// Parsed SigmaOS `.theme` definition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThemeSpec {
    pub name: String,
    pub scheme: ColorScheme,
    pub background: String,
    pub foreground: String,
    pub accent: String,
    pub wallpaper: Option<String>,
    pub palette: BTreeMap<String, String>,
}

impl ThemeSpec {
    /// Returns the built-in SigmaOS Nightfall dark theme.
    pub fn default_dark() -> Self {
        let mut palette = BTreeMap::new();
        for (i, hex) in [
            "#0f172a", "#ef4444", "#22c55e", "#f59e0b", "#3b82f6", "#a855f7", "#06b6d4", "#e2e8f0",
        ]
        .iter()
        .enumerate()
        {
            palette.insert(format!("color{i}"), (*hex).to_string());
        }
        Self {
            name: "sigmaos-nightfall".to_string(),
            scheme: ColorScheme::Dark,
            background: "#0f172a".to_string(),
            foreground: "#f8fafc".to_string(),
            accent: "#2563eb".to_string(),
            wallpaper: None,
            palette,
        }
    }

    /// Parses a `KEY=VALUE` `.theme` file content, validating hex colors fail-fast.
    pub fn parse(content: &str) -> Result<Self, ThemeError> {
        let mut map = BTreeMap::new();
        for raw_line in content.lines() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some((k, v)) = line.split_once('=') {
                let key = k.trim().to_string();
                let val = v.trim().trim_matches('"').trim_matches('\'').to_string();
                map.insert(key, val);
            }
        }

        let name = map
            .remove("NAME")
            .filter(|s| !s.is_empty())
            .ok_or(ThemeError::MissingField("NAME"))?;
        let background = require_hex(&map, "BACKGROUND")?;
        let foreground = require_hex(&map, "FOREGROUND")?;
        let accent = require_hex(&map, "ACCENT")?;
        let scheme = match map.get("SCHEME").map(String::as_str) {
            Some("light") | Some("prefer-light") => ColorScheme::Light,
            _ => ColorScheme::Dark,
        };
        let wallpaper = map.get("WALLPAPER").cloned().filter(|s| !s.is_empty());

        let mut palette = BTreeMap::new();
        for (k, v) in &map {
            if k.starts_with("color") {
                validate_hex(k, v)?;
                palette.insert(k.clone(), v.clone());
            }
        }

        Ok(Self {
            name,
            scheme,
            background,
            foreground,
            accent,
            wallpaper,
            palette,
        })
    }

    /// Renders a CSS custom-property snippet for GTK/Waybar/Web surfaces.
    pub fn to_css_vars(&self) -> String {
        let mut out = format!(
            "/* SigmaOS Theme: {} */\n:root {{\n  --sigma-bg: {};\n  --sigma-fg: {};\n  --sigma-accent: {};\n  --sigma-scheme: {};\n",
            self.name,
            self.background,
            self.foreground,
            self.accent,
            self.scheme.as_str()
        );
        for (k, v) in &self.palette {
            out.push_str(&format!("  --sigma-{k}: {v};\n"));
        }
        out.push_str("}\n");
        out
    }

    /// Applies the theme by writing `theme.css` and `active-theme.env` into `target_dir`.
    pub fn apply_to_dir(&self, target_dir: &Path) -> Result<(), ThemeError> {
        fs::create_dir_all(target_dir).map_err(|e| ThemeError::Io(e.to_string()))?;
        fs::write(target_dir.join("theme.css"), self.to_css_vars())
            .map_err(|e| ThemeError::Io(e.to_string()))?;
        let env_content = format!(
            "SIGMA_THEME_NAME={}\nSIGMA_THEME_SCHEME={}\nSIGMA_THEME_ACCENT={}\n",
            self.name,
            self.scheme.as_str(),
            self.accent
        );
        fs::write(target_dir.join("active-theme.env"), env_content)
            .map_err(|e| ThemeError::Io(e.to_string()))?;
        Ok(())
    }
}

fn validate_hex(key: &str, value: &str) -> Result<(), ThemeError> {
    let valid = value.len() == 7
        && value.starts_with('#')
        && value[1..].bytes().all(|b| b.is_ascii_hexdigit());
    if valid {
        Ok(())
    } else {
        Err(ThemeError::InvalidHexColor {
            key: key.to_string(),
            value: value.to_string(),
        })
    }
}

fn require_hex(map: &BTreeMap<String, String>, key: &'static str) -> Result<String, ThemeError> {
    let val = map.get(key).ok_or(ThemeError::MissingField(key))?;
    validate_hex(key, val)?;
    Ok(val.clone())
}
