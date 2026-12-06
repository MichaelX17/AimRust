//! System font loader providing real Regular, Medium, Bold, and Monospace weights.
//!
//! `egui`'s `.strong()` only changes text color, not glyph weight. Loading real
//! static sans-serif weights from standard OS font directories gives crisp modern
//! typographic hierarchy with zero binary bloat, falling back cleanly to egui's
//! bundled fonts when unavailable.

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use bevy_egui::egui::{self, FontData, FontDefinitions, FontFamily, FontId};

pub const FAMILY_MEDIUM: &str = "aimrust_medium";
pub const FAMILY_BOLD: &str = "aimrust_bold";

static FONTS_INSTALLED: AtomicBool = AtomicBool::new(false);
static CUSTOM_FAMILIES_READY: AtomicBool = AtomicBool::new(false);

const REGULAR_CANDIDATES: &[&str] = &[
    "/usr/share/fonts/truetype/inter/Inter-Regular.ttf",
    "/usr/share/fonts/inter/Inter-Regular.ttf",
    "/usr/share/fonts/Adwaita/AdwaitaSans-Regular.ttf",
    "/usr/share/fonts/noto/NotoSans-Regular.ttf",
    "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
    "/usr/share/fonts/google-noto/NotoSans-Regular.ttf",
    "/usr/share/fonts/cantarell/Cantarell-Regular.otf",
    "/usr/share/fonts/truetype/ubuntu/Ubuntu-R.ttf",
    "/usr/share/fonts/TTF/DejaVuSans.ttf",
    "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
    "/usr/share/fonts/liberation/LiberationSans-Regular.ttf",
    "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
    "C:\\Windows\\Fonts\\segoeui.ttf",
];

const MEDIUM_CANDIDATES: &[&str] = &[
    "/usr/share/fonts/truetype/inter/Inter-Medium.ttf",
    "/usr/share/fonts/inter/Inter-Medium.ttf",
    "/usr/share/fonts/noto/NotoSans-Medium.ttf",
    "/usr/share/fonts/truetype/noto/NotoSans-Medium.ttf",
    "/usr/share/fonts/google-noto/NotoSans-Medium.ttf",
    "/usr/share/fonts/truetype/ubuntu/Ubuntu-M.ttf",
    "/usr/share/fonts/cantarell/Cantarell-Bold.otf",
    "C:\\Windows\\Fonts\\seguisb.ttf",
];

const BOLD_CANDIDATES: &[&str] = &[
    "/usr/share/fonts/truetype/inter/Inter-SemiBold.ttf",
    "/usr/share/fonts/truetype/inter/Inter-Bold.ttf",
    "/usr/share/fonts/inter/Inter-Bold.ttf",
    "/usr/share/fonts/noto/NotoSans-Bold.ttf",
    "/usr/share/fonts/truetype/noto/NotoSans-Bold.ttf",
    "/usr/share/fonts/google-noto/NotoSans-Bold.ttf",
    "/usr/share/fonts/cantarell/Cantarell-Bold.otf",
    "/usr/share/fonts/truetype/ubuntu/Ubuntu-B.ttf",
    "/usr/share/fonts/TTF/DejaVuSans-Bold.ttf",
    "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
    "/usr/share/fonts/liberation/LiberationSans-Bold.ttf",
    "/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf",
    "C:\\Windows\\Fonts\\segoeuib.ttf",
];

const MONO_CANDIDATES: &[&str] = &[
    "/usr/share/fonts/TTF/JetBrainsMono-Regular.ttf",
    "/usr/share/fonts/truetype/jetbrains-mono/JetBrainsMono-Regular.ttf",
    "/usr/share/fonts/Adwaita/AdwaitaMono-Regular.ttf",
    "/usr/share/fonts/noto/NotoSansMono-Regular.ttf",
    "/usr/share/fonts/truetype/noto/NotoSansMono-Regular.ttf",
    "/usr/share/fonts/TTF/DejaVuSansMono.ttf",
    "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
    "C:\\Windows\\Fonts\\consola.ttf",
];

fn load_first(candidates: &[&str]) -> Option<Arc<FontData>> {
    for path in candidates {
        if Path::new(path).is_file()
            && let Ok(bytes) = std::fs::read(path)
        {
            return Some(Arc::new(FontData::from_owned(bytes)));
        }
    }
    None
}

fn build_font_definitions() -> FontDefinitions {
    let mut defs = FontDefinitions::default();

    let has_sys_regular = if let Some(data) = load_first(REGULAR_CANDIDATES) {
        defs.font_data.insert("sys_regular".to_owned(), data);
        defs.font_data.remove("Ubuntu-Light");
        if let Some(list) = defs.families.get_mut(&FontFamily::Proportional) {
            list.retain(|name| name != "Ubuntu-Light");
            list.insert(0, "sys_regular".to_owned());
        }
        true
    } else {
        false
    };

    let base = defs
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();

    let mut medium_list = base.clone();
    if let Some(data) = load_first(MEDIUM_CANDIDATES) {
        defs.font_data.insert("sys_medium".to_owned(), data);
        medium_list.insert(0, "sys_medium".to_owned());
    }
    defs.families
        .insert(FontFamily::Name(FAMILY_MEDIUM.into()), medium_list);

    let mut bold_list = base;
    if let Some(data) = load_first(BOLD_CANDIDATES) {
        defs.font_data.insert("sys_bold".to_owned(), data);
        bold_list.insert(0, "sys_bold".to_owned());
    }
    defs.families
        .insert(FontFamily::Name(FAMILY_BOLD.into()), bold_list);

    if let Some(data) = load_first(MONO_CANDIDATES) {
        defs.font_data.insert("sys_mono".to_owned(), data);
        defs.font_data.remove("Hack");
        if let Some(list) = defs.families.get_mut(&FontFamily::Monospace) {
            list.retain(|name| name != "Hack");
            list.insert(0, "sys_mono".to_owned());
        }
    }

    // Replace any remaining fallback references to removed bundled fonts across ALL families.
    for list in defs.families.values_mut() {
        for name in list.iter_mut() {
            if has_sys_regular && name == "Ubuntu-Light" {
                *name = "sys_regular".to_owned();
            }
        }
        list.retain(|name| defs.font_data.contains_key(name));
    }

    defs
}

/// Installs crisp system sans-serif (Regular, Medium, Bold) and Monospace fonts
/// once at startup, dropping redundant bundled base fonts (`Ubuntu-Light`/`Hack`)
/// when system fonts load while preserving emoji/symbol fallbacks.
pub fn install(ctx: &egui::Context) {
    if FONTS_INSTALLED.swap(true, Ordering::AcqRel) {
        return;
    }
    ctx.set_fonts(build_font_definitions());
}

/// Checks whether the current egui pass has already bound the custom font
/// families (`ctx.set_fonts` takes effect on the next `begin_pass`).
pub fn sync_ready(ctx: &egui::Context) -> bool {
    if CUSTOM_FAMILIES_READY.load(Ordering::Relaxed) {
        return true;
    }
    let ready = ctx.fonts(|f| {
        let fams = f.families();
        fams.iter().any(|fam| *fam == FontFamily::Name(FAMILY_BOLD.into()))
            && fams
                .iter()
                .any(|fam| *fam == FontFamily::Name(FAMILY_MEDIUM.into()))
    });
    if ready {
        CUSTOM_FAMILIES_READY.store(true, Ordering::Relaxed);
    }
    ready
}

#[inline]
pub fn regular(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

#[inline]
pub fn medium(size: f32) -> FontId {
    if CUSTOM_FAMILIES_READY.load(Ordering::Relaxed) {
        FontId::new(size, FontFamily::Name(FAMILY_MEDIUM.into()))
    } else {
        FontId::new(size, FontFamily::Proportional)
    }
}

#[inline]
pub fn bold(size: f32) -> FontId {
    if CUSTOM_FAMILIES_READY.load(Ordering::Relaxed) {
        FontId::new(size, FontFamily::Name(FAMILY_BOLD.into()))
    } else {
        FontId::new(size, FontFamily::Proportional)
    }
}

#[inline]
pub fn mono(size: f32) -> FontId {
    FontId::new(size, FontFamily::Monospace)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn font_definitions_have_no_dangling_family_entries() {
        let defs = build_font_definitions();
        for (family, names) in &defs.families {
            assert!(!names.is_empty(), "font family {family:?} should not be empty");
            for name in names {
                assert!(
                    defs.font_data.contains_key(name),
                    "font family {family:?} references missing font data {name:?}"
                );
            }
        }
    }
}
