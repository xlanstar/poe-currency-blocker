//! Brand theme from `themes/ember.json`, palette in `docs/brand.md`.

use gpui::App;
use gpui_component::{Theme, ThemeRegistry};

const THEMES: &str = include_str!("../themes/ember.json");
const LIGHT: &str = "Ember Light";
const DARK: &str = "Ember Dark";

/// Registers the brand themes for both appearances; the default theme stays if they fail to load.
pub fn init(cx: &mut App) {
    if let Err(err) = ThemeRegistry::global_mut(cx).load_themes_from_str(THEMES) {
        eprintln!("failed to load theme: {err:#}");
        return;
    }
    let themes = ThemeRegistry::global(cx).themes();
    let (Some(light), Some(dark)) = (themes.get(LIGHT).cloned(), themes.get(DARK).cloned()) else {
        eprintln!("failed to load theme: missing {LIGHT} or {DARK}");
        return;
    };
    Theme::update(cx, |theme| {
        theme.light_theme = light;
        theme.dark_theme = dark;
    });
}
