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

/// Semantic palette parsed from `colors.toml`-style `key = "#RRGGBB"` files
/// (the layout used by upstream opinionated distros: accent, background,
/// foreground, ANSI colors, bright_* variants, mode).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaletteSpec {
    pub mode: Option<ColorScheme>,
    pub colors: BTreeMap<String, String>,
}

impl PaletteSpec {
    /// Parses `key = value` lines. Every value must be `#RRGGBB` except the
    /// optional `mode = "dark"|"light"` key. Quoted and unquoted values accepted.
    pub fn parse(content: &str) -> Result<Self, ThemeError> {
        let mut mode = None;
        let mut colors = BTreeMap::new();
        for raw_line in content.lines() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            let key = k.trim().to_string();
            let val = v.trim().trim_matches('"').trim_matches('\'').to_string();
            if key == "mode" {
                mode = match val.as_str() {
                    "dark" => Some(ColorScheme::Dark),
                    "light" => Some(ColorScheme::Light),
                    _ => return Err(ThemeError::MissingField("mode must be dark|light")),
                };
                continue;
            }
            if !key.chars().next().is_some_and(|c| c.is_ascii_lowercase())
                || !key
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
            {
                return Err(ThemeError::Io(format!("invalid palette key: {key}")));
            }
            validate_hex(&key, &val)?;
            colors.insert(key, val);
        }
        if colors.is_empty() {
            return Err(ThemeError::MissingField("palette colors"));
        }
        Ok(Self { mode, colors })
    }

    /// Substitutes `{{ key }}` / `{{key}}` tokens in a template with palette
    /// colors. Unknown tokens are left untouched so shared templates degrade
    /// gracefully across palettes.
    pub fn render(&self, template: &str) -> String {
        let mut out = template.to_string();
        for (key, value) in &self.colors {
            for token in [
                format!("{{{{{key}}}}}"),
                format!("{{{{ {key} }}}}"),
                format!("{{{{  {key}  }}}}"),
            ] {
                out = out.replace(&token, value);
            }
        }
        out
    }

    /// Renders CSS custom properties for every palette entry.
    pub fn to_css_vars(&self) -> String {
        let mut out = String::from("/* SigmaOS Palette */\n:root {\n");
        if let Some(mode) = self.mode {
            out.push_str(&format!("  --sigma-scheme: {};\n", mode.as_str()));
        }
        for (k, v) in &self.colors {
            out.push_str(&format!("  --sigma-{k}: {v};\n"));
        }
        out.push_str("}\n");
        out
    }

    /// Renders every `*.tpl` file in `tpl_dir` into `out_dir`, stripping the
    /// `.tpl` suffix. Returns the number of files rendered.
    pub fn render_dir(&self, tpl_dir: &Path, out_dir: &Path) -> Result<usize, ThemeError> {
        let entries = fs::read_dir(tpl_dir).map_err(|e| ThemeError::Io(e.to_string()))?;
        fs::create_dir_all(out_dir).map_err(|e| ThemeError::Io(e.to_string()))?;
        let mut rendered = 0usize;
        for entry in entries {
            let entry = entry.map_err(|e| ThemeError::Io(e.to_string()))?;
            let path = entry.path();
            if path.extension().is_some_and(|e| e == "tpl") {
                let raw = fs::read_to_string(&path).map_err(|e| ThemeError::Io(e.to_string()))?;
                let name = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .map(|n| n.trim_end_matches(".tpl").to_string())
                    .ok_or_else(|| {
                        ThemeError::Io(format!("invalid template name: {}", path.display()))
                    })?;
                fs::write(out_dir.join(name), self.render(&raw))
                    .map_err(|e| ThemeError::Io(e.to_string()))?;
                rendered += 1;
            }
        }
        Ok(rendered)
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
