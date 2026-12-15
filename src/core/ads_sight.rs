//! Configurable Valorant-inspired holographic ADS sight styles and settings.

use serde::{Deserialize, Serialize};

/// Selectable holographic ADS optic frames inspired by Valorant weapon skins.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AdsSightStyle {
    #[default]
    ChamberHeadhunter,
    Prime,
    Reaver,
    Ion,
    Kuronami,
    RadiantPixel,
    Spectrum,
    SentinelsOfLight,
    Oni,
    Araxys,
    Rgx11zPro,
    Neptune,
    GaiasVengeance,
    Mystbloom,
    ProtocolTactical,
    Singularity,
    Chronovoid,
    ReconNode,
}

impl AdsSightStyle {
    pub const ALL: [Self; 18] = [
        Self::ChamberHeadhunter,
        Self::Prime,
        Self::Reaver,
        Self::Ion,
        Self::Kuronami,
        Self::RadiantPixel,
        Self::Spectrum,
        Self::SentinelsOfLight,
        Self::Oni,
        Self::Araxys,
        Self::Rgx11zPro,
        Self::Neptune,
        Self::GaiasVengeance,
        Self::Mystbloom,
        Self::ProtocolTactical,
        Self::Singularity,
        Self::Chronovoid,
        Self::ReconNode,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ChamberHeadhunter => "Chamber HeadHunter",
            Self::Prime => "Prime",
            Self::Reaver => "Reaver",
            Self::Ion => "Ion",
            Self::Kuronami => "Kuronami",
            Self::RadiantPixel => "Radiant Pixel",
            Self::Spectrum => "Spectrum",
            Self::SentinelsOfLight => "Sentinels of Light",
            Self::Oni => "Oni",
            Self::Araxys => "Araxys",
            Self::Rgx11zPro => "RGX 11z Pro",
            Self::Neptune => "Neptune",
            Self::GaiasVengeance => "Gaia's Vengeance",
            Self::Mystbloom => "Mystbloom",
            Self::ProtocolTactical => "Protocol Tactical",
            Self::Singularity => "Singularity",
            Self::Chronovoid => "Chronovoid",
            Self::ReconNode => "Recon Node",
        }
    }

    pub const fn short_desc(self) -> &'static str {
        match self {
            Self::ChamberHeadhunter => "Golden stepped-octagon frame with side dot-matrix stipple",
            Self::Prime => "Golden octagon with split accent bars",
            Self::Reaver => "Gothic violet concave brackets & diamond pips",
            Self::Ion => "Clean luminous cyan circular energy ring",
            Self::Kuronami => "Twin emerald calligraphic crescent blades",
            Self::RadiantPixel => "Retro arcade pixel-stepped square brackets",
            Self::Spectrum => "Magenta hex brackets with cardinal triangles",
            Self::SentinelsOfLight => "Radiant gold double crystalline side clasps",
            Self::Oni => "Coral crimson frame with flared corner horns",
            Self::Araxys => "Segmented silver alien geometric bevel plates",
            Self::Rgx11zPro => "Dual-segment 45-degree cyber tech brackets",
            Self::Neptune => "Nautical teal porthole arcs with side rings",
            Self::GaiasVengeance => "Crystalline ring with inward cardinal thorns",
            Self::Mystbloom => "Rose-ivory ring crowned with lotus petals",
            Self::ProtocolTactical => "Neon green stadium rangefinder crossbars",
            Self::Singularity => "Minimalist four diagonal laser corner slashes",
            Self::Chronovoid => "Electric blue radiant double-halo energy ring",
            Self::ReconNode => "Neon green brackets anchored by corner nodes",
        }
    }

    /// Signature primary holographic RGB color matching the Valorant skin aesthetic.
    pub const fn default_color(self) -> [u8; 3] {
        match self {
            Self::ChamberHeadhunter => [255, 198, 62],
            Self::Prime => [255, 208, 72],
            Self::Reaver => [186, 130, 255],
            Self::Ion => [130, 232, 255],
            Self::Kuronami => [64, 240, 198],
            Self::RadiantPixel => [255, 168, 54],
            Self::Spectrum => [218, 96, 255],
            Self::SentinelsOfLight => [255, 224, 128],
            Self::Oni => [255, 102, 92],
            Self::Araxys => [228, 236, 248],
            Self::Rgx11zPro => [210, 202, 255],
            Self::Neptune => [88, 226, 214],
            Self::GaiasVengeance => [248, 86, 76],
            Self::Mystbloom => [246, 212, 222],
            Self::ProtocolTactical => [72, 245, 126],
            Self::Singularity => [198, 248, 228],
            Self::Chronovoid => [68, 152, 255],
            Self::ReconNode => [98, 245, 122],
        }
    }

    /// Secondary accent RGB color used for highlights, pips, or inner arcs when custom tint is off.
    pub const fn accent_color(self) -> [u8; 3] {
        match self {
            Self::ChamberHeadhunter => [196, 120, 255],
            Self::Prime => [255, 244, 196],
            Self::Reaver => [235, 220, 255],
            Self::Ion => [228, 250, 255],
            Self::Kuronami => [210, 255, 244],
            Self::RadiantPixel => [255, 232, 168],
            Self::Spectrum => [255, 255, 255],
            Self::SentinelsOfLight => [255, 248, 214],
            Self::Oni => [255, 190, 168],
            Self::Araxys => [165, 185, 220],
            Self::Rgx11zPro => [145, 235, 255],
            Self::Neptune => [220, 252, 250],
            Self::GaiasVengeance => [255, 196, 172],
            Self::Mystbloom => [255, 244, 248],
            Self::ProtocolTactical => [210, 255, 224],
            Self::Singularity => [255, 255, 255],
            Self::Chronovoid => [196, 232, 255],
            Self::ReconNode => [222, 255, 226],
        }
    }
}

/// Persisted ADS holographic sight configuration inside `settings.toml`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AdsSightCfg {
    pub style: AdsSightStyle,
    /// Sight frame scale multiplier (`0.60..=1.40`).
    pub scale: f32,
    /// Holographic opacity (`0.25..=1.00`).
    pub opacity: f32,
    /// When `false`, uses each sight's authentic Valorant signature colors.
    pub use_custom_color: bool,
    /// Custom RGB tint applied when `use_custom_color` is `true`.
    pub color: [u8; 3],
    /// Enables a dark drop shadow behind holographic lines for contrast on bright walls.
    pub drop_shadow: bool,
    /// Opacity of the drop shadow (`0.10..=1.00`).
    pub drop_shadow_opacity: f32,
}

impl Default for AdsSightCfg {
    fn default() -> Self {
        Self {
            style: AdsSightStyle::ChamberHeadhunter,
            scale: 1.0,
            opacity: 1.0,
            use_custom_color: false,
            color: [255, 185, 30],
            drop_shadow: true,
            drop_shadow_opacity: 0.65,
        }
    }
}

impl AdsSightCfg {
    /// Resolves the active primary RGB color (custom tint or signature default).
    pub const fn resolved_primary(self) -> [u8; 3] {
        if self.use_custom_color {
            self.color
        } else {
            self.style.default_color()
        }
    }

    /// Resolves the active secondary/accent RGB color.
    pub const fn resolved_accent(self) -> [u8; 3] {
        if self.use_custom_color {
            let [r, g, b] = self.color;
            [
                r.saturating_add((255 - r) / 2),
                g.saturating_add((255 - g) / 2),
                b.saturating_add((255 - b) / 2),
            ]
        } else {
            self.style.accent_color()
        }
    }
}
