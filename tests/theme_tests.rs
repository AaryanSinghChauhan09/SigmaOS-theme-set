use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

use sigmaos_theme_set_lib::{ColorScheme, PaletteSpec, ThemeError, ThemeSpec};

#[test]
fn test_parse_valid_theme_and_render_css_aaa() {
    // Arrange
    let raw = "\
# SigmaOS theme
NAME=arctic-blue
SCHEME=light
BACKGROUND=#f8fafc
FOREGROUND=#0f172a
ACCENT=#2563eb
color0=#000000
";

    // Act
    let spec = ThemeSpec::parse(raw).expect("valid theme should parse");
    let css = spec.to_css_vars();

    // Assert
    assert_eq!(spec.name, "arctic-blue");
    assert_eq!(spec.scheme, ColorScheme::Light);
    assert!(css.contains("--sigma-accent: #2563eb;"));
    assert!(css.contains("--sigma-color0: #000000;"));
}

#[test]
fn test_parse_rejects_invalid_hex_fail_fast_aaa() {
    // Arrange
    let raw = "NAME=bad\nBACKGROUND=not-hex\nFOREGROUND=#ffffff\nACCENT=#2563eb\n";

    // Act
    let res = ThemeSpec::parse(raw);

    // Assert
    assert!(matches!(res, Err(ThemeError::InvalidHexColor { .. })));
}

#[test]
fn test_apply_to_dir_writes_css_and_env_aaa() {
    // Arrange
    let spec = ThemeSpec::default_dark();
    let suffix = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let out = std::env::temp_dir().join(format!("sigmaos-theme-set-test-{suffix}"));

    // Act
    spec.apply_to_dir(&out).expect("apply should succeed");

    // Assert
    assert!(out.join("theme.css").exists());
    assert!(out.join("active-theme.env").exists());
    let _ = fs::remove_dir_all(&out);
}

#[test]
fn test_palette_parse_colors_toml_style_aaa() {
    // Arrange — upstream-style semantic palette (quoted values, mode key)
    let raw = "\
mode = \"dark\"

accent = \"#89b4fa\"
background = \"#1e1e2e\"
foreground = \"#cdd6f4\"
red = \"#f38ba8\"
bright_blue = \"#89b4fa\"
selection = \"#45475a\"
muted = \"#585b70\"
";

    // Act
    let palette = PaletteSpec::parse(raw).expect("palette should parse");

    // Assert
    assert_eq!(palette.mode, Some(ColorScheme::Dark));
    assert_eq!(
        palette.colors.get("accent").map(String::as_str),
        Some("#89b4fa")
    );
    assert_eq!(
        palette.colors.get("bright_blue").map(String::as_str),
        Some("#89b4fa")
    );
    assert_eq!(palette.colors.len(), 7);
}

#[test]
fn test_palette_rejects_invalid_hex_fail_fast_aaa() {
    // Arrange
    let raw = "accent = \"blue\"\nbackground = \"#1e1e2e\"\n";

    // Act
    let res = PaletteSpec::parse(raw);

    // Assert
    assert!(matches!(res, Err(ThemeError::InvalidHexColor { .. })));
}

#[test]
fn test_palette_rejects_uppercase_keys_aaa() {
    // Arrange — .theme files use UPPERCASE keys; palette format is lowercase-only
    let raw = "NAME=foo\naccent=#89b4fa\n";

    // Act
    let res = PaletteSpec::parse(raw);

    // Assert
    assert!(res.is_err());
}

#[test]
fn test_palette_render_substitutes_tokens_aaa() {
    // Arrange
    let palette = PaletteSpec::parse("accent = \"#89b4fa\"\nbackground = \"#1e1e2e\"\n").unwrap();
    let tpl = "bg = \"{{ background }}\"\naccent={{accent}}\nunknown={{ missing }}\n";

    // Act
    let out = palette.render(tpl);

    // Assert
    assert!(out.contains("bg = \"#1e1e2e\""));
    assert!(out.contains("accent=#89b4fa"));
    assert!(out.contains("{{ missing }}"));
}

#[test]
fn test_palette_render_dir_writes_templates_aaa() {
    // Arrange
    let suffix = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let base = std::env::temp_dir().join(format!("sigmaos-palette-test-{suffix}"));
    let tpl_dir = base.join("templates");
    let out_dir = base.join("out");
    fs::create_dir_all(&tpl_dir).unwrap();
    fs::write(tpl_dir.join("app.conf.tpl"), "color = \"{{ accent }}\"\n").unwrap();
    fs::write(tpl_dir.join("readme.txt"), "not a template\n").unwrap();
    let palette = PaletteSpec::parse("accent = \"#89b4fa\"\n").unwrap();

    // Act
    let n = palette
        .render_dir(&tpl_dir, &out_dir)
        .expect("render_dir should succeed");

    // Assert
    assert_eq!(n, 1);
    assert_eq!(
        fs::read_to_string(out_dir.join("app.conf")).unwrap(),
        "color = \"#89b4fa\"\n"
    );
    assert!(!out_dir.join("readme.txt").exists());
    let _ = fs::remove_dir_all(&base);
}
