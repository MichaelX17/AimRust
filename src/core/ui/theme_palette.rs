//! Live dynamic UI color, radius, and detail palette derived from `AppearanceCfg`.
//!
//! Computes harmonious elevation ramps, legible text ink, and high-contrast borders
//! for Dark mode, Light mode, and arbitrary custom canvas/surface colors with zero
//! per-frame heap allocations.

use std::cell::Cell;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{OnceLock, RwLock};

use bevy_egui::egui::Color32;

use crate::core::config::{AppearanceCfg, BackgroundStyle, CornerStyle, ThemeMode};

/// Complete resolved visual token set used by all egui screens.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UiPalette {
    pub generation: u64,
    pub dark_mode: bool,

    // Canvas & elevated surfaces
    pub bg: Color32,
    pub surface: Color32,
    pub surface_2: Color32,
    pub surface_hover: Color32,
    pub capsule_bg: Color32,
    pub recess_bg: Color32,

    // Borders & hairlines
    pub border: Color32,
    pub border_hover: Color32,
    pub divider: Color32,
    pub grid: Color32,
    pub specular: Color32,

    // Typography ink
    pub text: Color32,
    pub text_weak: Color32,
    pub text_subtle: Color32,

    // Brand & semantic colors
    pub accent: Color32,
    pub accent_glow: Color32,
    pub on_accent: Color32,
    pub highlight: Color32,
    pub highlight_dim: Color32,
    pub accent_violet: Color32,
    pub positive: Color32,
    pub negative: Color32,

    // Primary hero CTA ("Play Now") & chart foreground
    pub play_fill: Color32,
    pub play_fill_hover: Color32,
    pub play_text: Color32,
    pub chart_line: Color32,
    pub backdrop: Color32,

    // Geometry & atmospheric detail
    pub radius_panel: u8,
    pub radius_lg: u8,
    pub radius_md: u8,
    pub radius_sm: u8,
    pub ambient_glow: f32,
    pub specular_rim: bool,
    pub border_enabled: bool,
    pub high_contrast_borders: bool,
    pub background_style: BackgroundStyle,
    pub animated_bg_color: Color32,
}

impl Default for UiPalette {
    fn default() -> Self {
        Self::from_appearance(&AppearanceCfg::default(), 0)
    }
}

impl UiPalette {
    pub fn from_appearance(cfg: &AppearanceCfg, generation: u64) -> Self {
        let rgb = |[r, g, b]: [u8; 3]| Color32::from_rgb(r, g, b);
        let accent = rgb(cfg.accent);
        let highlight = rgb(cfg.highlight);

        let dark_mode = if cfg.custom_surfaces {
            luminance(rgb(cfg.surface_color)) < 142.0
        } else {
            cfg.mode == ThemeMode::Dark
        };

        let (
            bg,
            surface,
            surface_2,
            surface_hover,
            capsule_bg,
            recess_bg,
            divider,
            grid,
            specular,
        ) = if cfg.custom_surfaces {
            let bg = rgb(cfg.canvas_color);
            let surface = rgb(cfg.surface_color);
            if dark_mode {
                let s2 = mix(surface, Color32::WHITE, 0.055);
                let sh = mix(surface, Color32::WHITE, 0.115);
                let cap = mix(bg, surface, 0.78);
                let rec = mix(bg, surface, 0.48);
                (
                    bg,
                    surface,
                    s2,
                    sh,
                    cap,
                    rec,
                    mix(surface, Color32::WHITE, 0.09),
                    mix(surface, Color32::WHITE, 0.08),
                    mix(surface, Color32::WHITE, 0.18),
                )
            } else {
                let s2 = mix(surface, Color32::BLACK, 0.065);
                let sh = mix(surface, Color32::BLACK, 0.115);
                let cap = mix(bg, surface, 0.72);
                let rec = mix(bg, surface, 0.35);
                (
                    bg,
                    surface,
                    s2,
                    sh,
                    cap,
                    rec,
                    mix(surface, Color32::BLACK, 0.09),
                    mix(surface, Color32::BLACK, 0.08),
                    Color32::WHITE,
                )
            }
        } else if dark_mode {
            (
                Color32::from_rgb(7, 9, 12),
                Color32::from_rgb(20, 25, 34),
                Color32::from_rgb(27, 33, 44),
                Color32::from_rgb(35, 42, 56),
                Color32::from_rgb(18, 22, 31),
                Color32::from_rgb(13, 17, 24),
                Color32::from_rgb(31, 38, 50),
                Color32::from_rgb(31, 38, 50),
                Color32::from_rgb(44, 52, 68),
            )
        } else {
            (
                Color32::from_rgb(239, 243, 248),
                Color32::from_rgb(255, 255, 255),
                Color32::from_rgb(230, 236, 244),
                Color32::from_rgb(218, 227, 239),
                Color32::from_rgb(248, 250, 252),
                Color32::from_rgb(241, 245, 250),
                Color32::from_rgb(222, 230, 240),
                Color32::from_rgb(226, 233, 242),
                Color32::WHITE,
            )
        };

        let (border, border_hover) = if !cfg.border_enabled {
            (Color32::TRANSPARENT, Color32::TRANSPARENT)
        } else {
            let base = rgb(cfg.border_color);
            let b = if cfg.high_contrast_borders {
                if dark_mode {
                    mix(base, Color32::WHITE, 0.16)
                } else {
                    mix(base, Color32::BLACK, 0.16)
                }
            } else {
                base
            };
            let bh = if dark_mode {
                mix(b, Color32::WHITE, 0.22)
            } else {
                mix(b, Color32::BLACK, 0.22)
            };
            (b, bh)
        };

        let (text, text_weak, text_subtle) = if dark_mode {
            (
                Color32::from_rgb(238, 242, 247),
                Color32::from_rgb(168, 179, 194),
                Color32::from_rgb(112, 123, 140),
            )
        } else {
            (
                Color32::from_rgb(15, 23, 42),
                Color32::from_rgb(71, 85, 105),
                Color32::from_rgb(100, 116, 139),
            )
        };

        let on_accent = if luminance(accent) > 152.0 {
            Color32::from_rgb(12, 22, 30)
        } else {
            Color32::from_rgb(248, 251, 255)
        };
        let accent_glow = if dark_mode {
            mix(accent, Color32::WHITE, 0.28)
        } else {
            mix(accent, Color32::BLACK, 0.16)
        };
        let highlight_dim = if dark_mode {
            mix(highlight, surface, 0.16)
        } else {
            mix(highlight, Color32::BLACK, 0.14)
        };

        let (positive, negative, accent_violet) = if dark_mode {
            (
                Color32::from_rgb(148, 241, 171),
                Color32::from_rgb(240, 114, 122),
                Color32::from_rgb(144, 133, 233),
            )
        } else {
            (
                Color32::from_rgb(21, 128, 61),
                Color32::from_rgb(220, 38, 38),
                Color32::from_rgb(109, 92, 214),
            )
        };

        let (play_fill, play_fill_hover, play_text, chart_line, backdrop) = if dark_mode {
            (
                Color32::from_rgb(243, 245, 247),
                Color32::WHITE,
                Color32::from_rgb(12, 18, 24),
                Color32::from_rgb(236, 244, 252),
                Color32::from_black_alpha(160),
            )
        } else {
            (
                Color32::from_rgb(17, 24, 39),
                Color32::from_rgb(31, 41, 55),
                Color32::from_rgb(248, 250, 252),
                Color32::from_rgb(15, 23, 42),
                Color32::from_rgba_unmultiplied(15, 23, 42, 110),
            )
        };

        let (radius_panel, radius_lg, radius_md, radius_sm) = cfg.corner_style.radii();

        Self {
            generation,
            dark_mode,
            bg,
            surface,
            surface_2,
            surface_hover,
            capsule_bg,
            recess_bg,
            border,
            border_hover,
            divider,
            grid,
            specular,
            text,
            text_weak,
            text_subtle,
            accent,
            accent_glow,
            on_accent,
            highlight,
            highlight_dim,
            accent_violet,
            positive,
            negative,
            play_fill,
            play_fill_hover,
            play_text,
            chart_line,
            backdrop,
            radius_panel,
            radius_lg,
            radius_md,
            radius_sm,
            ambient_glow: cfg.ambient_glow.clamp(0.0, 1.0),
            specular_rim: cfg.specular_rim,
            border_enabled: cfg.border_enabled,
            high_contrast_borders: cfg.high_contrast_borders,
            background_style: cfg.background_style,
            animated_bg_color: rgb(cfg.animated_bg_color),
        }
    }
}

static ACTIVE: OnceLock<RwLock<UiPalette>> = OnceLock::new();
static GENERATION: AtomicU64 = AtomicU64::new(0);

thread_local! {
    static LOCAL_CACHE: Cell<(u64, UiPalette)> = Cell::new((u64::MAX, UiPalette::default()));
}

fn store() -> &'static RwLock<UiPalette> {
    ACTIVE.get_or_init(|| RwLock::new(UiPalette::default()))
}

/// Returns the active live `UiPalette` via a lock-free thread-local snapshot
/// synchronized against `GENERATION` (zero RwLock contention during UI passes).
#[inline]
pub fn current() -> UiPalette {
    let generation = GENERATION.load(Ordering::Acquire);
    LOCAL_CACHE.with(|cell| {
        let (cached_gen, cached_pal) = cell.get();
        if cached_gen == generation {
            return cached_pal;
        }
        let fresh = store()
            .read()
            .map(|g| *g)
            .unwrap_or_else(|_| UiPalette::default());
        cell.set((generation, fresh));
        fresh
    })
}

/// Updates the active palette whenever `Settings.appearance` changes.
pub fn update_from_appearance(cfg: &AppearanceCfg) -> UiPalette {
    let mut next_gen = 1;
    let pal = if let Ok(mut guard) = store().write() {
        next_gen = guard.generation.wrapping_add(1);
        let pal = UiPalette::from_appearance(cfg, next_gen);
        *guard = pal;
        pal
    } else {
        UiPalette::from_appearance(cfg, next_gen)
    };
    GENERATION.store(next_gen, Ordering::Release);
    LOCAL_CACHE.with(|cell| cell.set((next_gen, pal)));
    pal
}

#[inline]
pub fn luminance(c: Color32) -> f32 {
    0.299 * c.r() as f32 + 0.587 * c.g() as f32 + 0.114 * c.b() as f32
}

#[inline]
fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let f = |x: u8, y: u8| ((x as f32) + ((y as f32) - (x as f32)) * t).round() as u8;
    Color32::from_rgba_premultiplied(f(a.r(), b.r()), f(a.g(), b.g()), f(a.b(), b.b()), f(a.a(), b.a()))
}

/// Curated 1-click theme preset shown in the Appearance screen.
#[derive(Clone, Copy)]
pub struct ThemePreset {
    pub name: &'static str,
    pub subtitle: &'static str,
    pub cfg: AppearanceCfg,
}

pub const PRESETS: &[ThemePreset] = &[
    ThemePreset {
        name: "Heronite Ice",
        subtitle: "Nord dark · Glacial ice & gold",
        cfg: AppearanceCfg {
            mode: ThemeMode::Dark,
            accent: [165, 220, 235],
            highlight: [245, 205, 91],
            custom_surfaces: false,
            canvas_color: [7, 9, 12],
            surface_color: [20, 25, 34],
            corner_style: CornerStyle::Soft,
            ambient_glow: 1.0,
            specular_rim: true,
            border_enabled: true,
            border_color: [36, 43, 56],
            high_contrast_borders: false,
            background_style: BackgroundStyle::Static,
            animated_bg_color: [14, 132, 245],
        },
    },
    ThemePreset {
        name: "Daylight Frost",
        subtitle: "Clean light · Sky & warm amber",
        cfg: AppearanceCfg {
            mode: ThemeMode::Light,
            accent: [14, 132, 199],
            highlight: [217, 119, 6],
            custom_surfaces: false,
            canvas_color: [239, 243, 248],
            surface_color: [255, 255, 255],
            corner_style: CornerStyle::Soft,
            ambient_glow: 0.75,
            specular_rim: true,
            border_enabled: true,
            border_color: [210, 220, 232],
            high_contrast_borders: false,
            background_style: BackgroundStyle::Static,
            animated_bg_color: [14, 132, 245],
        },
    },
    ThemePreset {
        name: "Obsidian Gold",
        subtitle: "Carbon dark · Pure gold & ice",
        cfg: AppearanceCfg {
            mode: ThemeMode::Dark,
            accent: [245, 205, 91],
            highlight: [108, 207, 246],
            custom_surfaces: true,
            canvas_color: [9, 9, 12],
            surface_color: [21, 21, 26],
            corner_style: CornerStyle::Balanced,
            ambient_glow: 0.85,
            specular_rim: true,
            border_enabled: true,
            border_color: [44, 44, 54],
            high_contrast_borders: false,
            background_style: BackgroundStyle::Static,
            animated_bg_color: [245, 158, 11],
        },
    },
    ThemePreset {
        name: "Midnight Violet",
        subtitle: "Deep indigo · Lavender & rose",
        cfg: AppearanceCfg {
            mode: ThemeMode::Dark,
            accent: [167, 139, 250],
            highlight: [244, 114, 182],
            custom_surfaces: true,
            canvas_color: [9, 8, 18],
            surface_color: [22, 20, 38],
            corner_style: CornerStyle::Soft,
            ambient_glow: 1.0,
            specular_rim: true,
            border_enabled: true,
            border_color: [46, 42, 74],
            high_contrast_borders: false,
            background_style: BackgroundStyle::Static,
            animated_bg_color: [139, 92, 246],
        },
    },
    ThemePreset {
        name: "Emerald Pro",
        subtitle: "Esports dark · Mint & gold",
        cfg: AppearanceCfg {
            mode: ThemeMode::Dark,
            accent: [52, 211, 153],
            highlight: [251, 191, 36],
            custom_surfaces: true,
            canvas_color: [7, 13, 11],
            surface_color: [17, 28, 24],
            corner_style: CornerStyle::Balanced,
            ambient_glow: 0.90,
            specular_rim: true,
            border_enabled: true,
            border_color: [34, 54, 46],
            high_contrast_borders: false,
            background_style: BackgroundStyle::Static,
            animated_bg_color: [16, 185, 129],
        },
    },
    ThemePreset {
        name: "Warm Paper",
        subtitle: "Soft ivory · Cobalt & ember",
        cfg: AppearanceCfg {
            mode: ThemeMode::Light,
            accent: [37, 99, 235],
            highlight: [234, 88, 12],
            custom_surfaces: true,
            canvas_color: [246, 243, 236],
            surface_color: [255, 253, 250],
            corner_style: CornerStyle::Soft,
            ambient_glow: 0.65,
            specular_rim: true,
            border_enabled: true,
            border_color: [220, 214, 202],
            high_contrast_borders: false,
            background_style: BackgroundStyle::Static,
            animated_bg_color: [37, 99, 235],
        },
    },
];
