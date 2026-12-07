use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

use sigmaos_theme_set_lib::{ColorScheme, ThemeError, ThemeSpec};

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
