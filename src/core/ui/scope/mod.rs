//! Modular holographic ADS sight renderer supporting 18 Valorant-inspired optics.
//! Shared between live gameplay (`scope_ui`) and the Settings live preview & gallery.

mod classic;
mod ctx;
mod ornate;
mod tactical;

use bevy::prelude::*;
use bevy_egui::{EguiContexts, egui};
use egui::Pos2;

use crate::core::ads::AdsState;
use crate::core::config::{AdsSightCfg, AdsSightStyle, Settings};

use ctx::SightCtx;

/// System to render the configured holographic ADS optic overlay when ADS is active.
pub fn scope_ui(ads: Res<AdsState>, settings: Res<Settings>, mut contexts: EguiContexts) {
    if ads.progress <= 0.001 {
        return;
    }

    let Ok(ctx) = contexts.ctx_mut() else {
        return;
    };

    let center = ctx.content_rect().center();
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::new("ads_scope_overlay"),
    ));

    draw_ads_sight(&painter, center, ads.progress, 1.0, &settings.ads_sight);
}

/// Renders any `AdsSightCfg` centered at `center`.
///
/// - `progress`: `0.0..=1.0` ADS fade/zoom factor (`1.0` for static previews).
/// - `viewport_scale`: extra multiplier for preview boxes / thumbnails (`1.0` in gameplay).
pub fn draw_ads_sight(
    painter: &egui::Painter,
    center: Pos2,
    progress: f32,
    viewport_scale: f32,
    cfg: &AdsSightCfg,
) {
    let p = progress.clamp(0.0, 1.0);
    let alpha = (p * cfg.opacity.clamp(0.25, 1.0)).clamp(0.0, 1.0);
    if alpha <= 0.001 {
        return;
    }
    let scale = (0.94 + 0.06 * p) * cfg.scale.clamp(0.60, 1.40) * viewport_scale;
    let stroke_scale = viewport_scale.clamp(0.45, 1.35);

    let sc = SightCtx {
        painter,
        center,
        scale,
        stroke_scale,
        alpha,
        primary: cfg.resolved_primary(),
        accent: cfg.resolved_accent(),
        drop_shadow: cfg.drop_shadow,
        shadow_alpha: (p * cfg.drop_shadow_opacity.clamp(0.10, 1.0)).clamp(0.0, 1.0),
    };

    match cfg.style {
        AdsSightStyle::ChamberHeadhunter => classic::draw_chamber_headhunter(&sc),
        AdsSightStyle::Prime => classic::draw_prime(&sc),
        AdsSightStyle::Reaver => classic::draw_reaver(&sc),
        AdsSightStyle::Ion => classic::draw_ion(&sc),
        AdsSightStyle::Kuronami => classic::draw_kuronami(&sc),
        AdsSightStyle::RadiantPixel => classic::draw_radiant_pixel(&sc),
        AdsSightStyle::Spectrum => ornate::draw_spectrum(&sc),
        AdsSightStyle::SentinelsOfLight => ornate::draw_sentinels_of_light(&sc),
        AdsSightStyle::Oni => ornate::draw_oni(&sc),
        AdsSightStyle::Araxys => ornate::draw_araxys(&sc),
        AdsSightStyle::Rgx11zPro => ornate::draw_rgx(&sc),
        AdsSightStyle::Neptune => ornate::draw_neptune(&sc),
        AdsSightStyle::GaiasVengeance => tactical::draw_gaias_vengeance(&sc),
        AdsSightStyle::Mystbloom => tactical::draw_mystbloom(&sc),
        AdsSightStyle::ProtocolTactical => tactical::draw_protocol_tactical(&sc),
        AdsSightStyle::Singularity => tactical::draw_singularity(&sc),
        AdsSightStyle::Chronovoid => tactical::draw_chronovoid(&sc),
        AdsSightStyle::ReconNode => tactical::draw_recon_node(&sc),
    }
}
