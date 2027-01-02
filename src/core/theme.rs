//! MD3 tonal palette generation and theme loading for MateChimi.
//!
//! Delegates dynamic scheme generation, achromatic fallback, and swatch
//! previews directly to `egui_material3::color`, keeping only cache-key
//! management, corner-radius/density wiring, and manual overrides here.

use std::collections::HashMap;
use std::path::Path;
use std::sync::Mutex;

use egui::Color32;
use log::error;

use egui_material3::color::{self, SpecVersion, Variant};
use egui_material3::theme::{
    apply_theme, get_global_theme, load_theme_from_json_str, set_global_button_corner_radius,
    set_global_card_corner_radius, set_global_corner_radius, set_global_corner_scope,
    set_global_density, ContrastLevel, Density, ShapeCornerScope, ThemeMode,
};

use crate::core::hachimi::{UiColorSchemeMode, UiContrastLevel, UiPaletteVariant, UiThemeMode};

pub const MAX_WINDOW_CORNER_RADIUS: f32 = 28.0;
pub const MAX_CARD_CORNER_RADIUS: f32 = 28.0;
pub const MAX_BUTTON_CORNER_RADIUS: f32 = 16.0;

#[derive(Clone, Copy, PartialEq)]
struct CacheKey {
    seed: Color32,
    mode: UiThemeMode,
    contrast: UiContrastLevel,
    scheme_mode: UiColorSchemeMode,
    palette_variant: UiPaletteVariant,
    surface_alpha: u8,
    rounding_bits: u32,
    card_rounding_bits: u32,
    button_rounding_bits: u32,
}

static CURRENT_KEY: Mutex<Option<CacheKey>> = Mutex::new(None);

/// Returns the seed color that was last successfully applied, or `None`.
pub fn current_seed() -> Option<Color32> {
    CURRENT_KEY.lock().ok().and_then(|g| g.map(|k| k.seed))
}

/// Parameters bundled from `hachimi::Config` for theme application.
pub struct ThemeParams<'a> {
    pub seed: Color32,
    pub cached_json: Option<&'a str>,
    pub theme_mode: UiThemeMode,
    pub contrast_level: UiContrastLevel,
    pub scheme_mode: UiColorSchemeMode,
    pub palette_variant: UiPaletteVariant,
    /// Manual per-role overrides (used when scheme_mode == Manual).
    pub manual_colors: &'a HashMap<String, [u8; 3]>,
    /// Alpha (0–255) applied to surface-tier colors for transparency.
    pub surface_alpha: u8,
    /// Window corner radius in logical pixels.
    pub window_rounding: f32,
    /// Card corner radius in logical pixels.
    pub card_rounding: f32,
    pub button_rounding: f32,
}

/// Apply the theme to `ctx` from the given parameters.
///
/// Returns the generated theme JSON string if a new one was produced, so the
/// caller can persist it back into `Config::ui_theme_json`.
pub fn apply_seed(
    ctx: &egui::Context,
    params: ThemeParams<'_>,
    _data_dir: &Path,
) -> Option<String> {
    let egui_mode = match params.theme_mode {
        UiThemeMode::Dark => ThemeMode::Dark,
        UiThemeMode::Light => ThemeMode::Light,
    };
    let egui_contrast = match params.contrast_level {
        UiContrastLevel::Normal => ContrastLevel::Normal,
        UiContrastLevel::Medium => ContrastLevel::Medium,
        UiContrastLevel::High => ContrastLevel::High,
    };

    let window_rounding = params.window_rounding.clamp(0.0, MAX_WINDOW_CORNER_RADIUS);
    let card_rounding = params.card_rounding.clamp(0.0, MAX_CARD_CORNER_RADIUS);
    let button_rounding = params.button_rounding.clamp(0.0, MAX_BUTTON_CORNER_RADIUS);
    let cache_key = CacheKey {
        seed: params.seed,
        mode: params.theme_mode,
        contrast: params.contrast_level,
        scheme_mode: params.scheme_mode,
        palette_variant: params.palette_variant,
        surface_alpha: params.surface_alpha,
        rounding_bits: window_rounding.to_bits(),
        card_rounding_bits: card_rounding.to_bits(),
        button_rounding_bits: button_rounding.to_bits(),
    };
    if let Ok(guard) = CURRENT_KEY.lock() {
        if *guard == Some(cache_key) {
            return None;
        }
    }

    let mut produced_json: Option<String> = None;

    match params.scheme_mode {
        UiColorSchemeMode::Auto => {
            let json = if let Some(j) = params.cached_json.filter(|s| !s.is_empty()) {
                j.to_owned()
            } else {
                generate_theme_json(params.seed, params.palette_variant)
            };

            match load_theme_from_json_str(&json) {
                Ok(()) => {
                    produced_json = Some(json);
                }
                Err(e) => {
                    error!("theme: load failed ({}), regenerating", e);
                    let fresh = generate_theme_json(params.seed, params.palette_variant);
                    match load_theme_from_json_str(&fresh) {
                        Ok(()) => {
                            produced_json = Some(fresh);
                        }
                        Err(e2) => {
                            error!("theme: regeneration also failed: {}", e2);
                        }
                    }
                }
            }
        }
        UiColorSchemeMode::Manual => {
            let json = if let Some(j) = params.cached_json.filter(|s| !s.is_empty()) {
                j.to_owned()
            } else {
                generate_theme_json(params.seed, params.palette_variant)
            };
            match load_theme_from_json_str(&json) {
                Ok(()) => {
                    produced_json = Some(json);
                }
                Err(e) => {
                    error!("theme: manual base load failed: {}", e);
                }
            }
        }
    }

    if let Ok(mut theme) = get_global_theme().lock() {
        theme.theme_mode = egui_mode;
        theme.contrast_level = egui_contrast;
        theme.selected_colors.clear();

        if params.scheme_mode == UiColorSchemeMode::Manual {
            for (role, rgb) in params.manual_colors {
                theme
                    .selected_colors
                    .insert(role.clone(), Color32::from_rgb(rgb[0], rgb[1], rgb[2]));
            }
        }
    }

    let mode_clone = egui_mode;
    set_global_corner_radius(Some(window_rounding));
    set_global_corner_scope(ShapeCornerScope::Windows);
    set_global_card_corner_radius(Some(card_rounding));
    set_global_button_corner_radius(Some(button_rounding));
    set_global_density(if cfg!(target_os = "android") {
        Density::Touch
    } else {
        Density::Compact
    });
    apply_theme(ctx, Some(move || mode_clone));

    if params.surface_alpha < 255 {
        let alpha = params.surface_alpha;
        ctx.style_mut(|style| {
            let pf = style.visuals.panel_fill;
            style.visuals.panel_fill =
                Color32::from_rgba_unmultiplied(pf.r(), pf.g(), pf.b(), alpha);
        });
    }

    {
        let window_cr = egui::CornerRadius::same(window_rounding.round() as u8);
        let button_cr = egui::CornerRadius::same(button_rounding.round() as u8);
        ctx.style_mut(|style| {
            style.visuals.window_corner_radius = window_cr;
            style.visuals.widgets.noninteractive.corner_radius = button_cr;
            style.visuals.widgets.inactive.corner_radius = button_cr;
            style.visuals.widgets.hovered.corner_radius = button_cr;
            style.visuals.widgets.active.corner_radius = button_cr;
            style.visuals.widgets.open.corner_radius = button_cr;
        });
    }

    if let Ok(mut guard) = CURRENT_KEY.lock() {
        *guard = Some(cache_key);
    }

    produced_json
}

/// Resolves the effective MD3 [`Variant`] via `egui_material3::color`.
pub fn resolve_variant(seed: Color32, requested: UiPaletteVariant) -> Variant {
    color::resolve_variant(seed, requested.to_m3())
}

/// Returns `(primary, secondary, tertiary)` swatch preview colors via
/// `egui_material3::color`.
pub fn preview_swatch_colors(
    seed: Color32,
    variant: UiPaletteVariant,
    mode: UiThemeMode,
    contrast: UiContrastLevel,
) -> (Color32, Color32, Color32) {
    let is_dark = mode == UiThemeMode::Dark;
    let contrast_val = match contrast {
        UiContrastLevel::Normal => 0.0,
        UiContrastLevel::Medium => 0.5,
        UiContrastLevel::High => 1.0,
    };
    color::preview_swatch_colors(
        seed,
        variant.to_m3(),
        is_dark,
        contrast_val,
        SpecVersion::Spec2021,
    )
}

/// Build a MaterialThemeFile-format JSON string via `egui_material3::color`.
pub fn generate_theme_json(seed: Color32, requested_variant: UiPaletteVariant) -> String {
    color::generate_theme_json(seed, requested_variant.to_m3(), SpecVersion::Spec2021)
}
