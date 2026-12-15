//! Top-bar Update button and egui context bridge for AimRust's self-updater.

use bevy_egui::egui::{
    self, Color32, CornerRadius, Id, Sense, Stroke, StrokeKind, Vec2, pos2, vec2,
};

use crate::core::ui::icons::{self, Icon};
use crate::core::ui::{fonts, theme};
use crate::core::updater::UpdaterPhase;

pub use super::update_modal_card::render_update_modal;

const MODAL_OPEN_KEY: &str = "aimrust_update_modal_open";
const SNAPSHOT_KEY: &str = "aimrust_update_ui_snapshot";
const ACTION_KEY: &str = "aimrust_update_ui_action";

#[derive(Clone, Debug)]
pub struct UpdateUiSnapshot {
    pub current_version: String,
    pub platform_key: String,
    pub auto_update_check: bool,
    pub phase: UpdaterPhase,
    pub status_message: String,
    pub latest_version: Option<String>,
    pub release_notes: Option<String>,
    pub artifact_filename: Option<String>,
    pub size_bytes: u64,
    pub verified_sha256: Option<String>,
}

impl Default for UpdateUiSnapshot {
    fn default() -> Self {
        Self {
            current_version: env!("CARGO_PKG_VERSION").to_string(),
            platform_key: format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH),
            auto_update_check: true,
            phase: UpdaterPhase::Idle,
            status_message: "Check GitHub Releases for new AimRust versions.".into(),
            latest_version: None,
            release_notes: None,
            artifact_filename: None,
            size_bytes: 0,
            verified_sha256: None,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum UpdateUiAction {
    #[default]
    CheckForUpdates,
    DownloadAndStage,
    InstallAndRestart,
    OpenReleasesPage,
    SetAutoCheck(bool),
}

pub fn is_open(ctx: &egui::Context) -> bool {
    ctx.data(|d| d.get_temp::<bool>(Id::new(MODAL_OPEN_KEY)))
        .unwrap_or(false)
}

pub fn set_open(ctx: &egui::Context, open: bool) {
    ctx.data_mut(|d| d.insert_temp(Id::new(MODAL_OPEN_KEY), open));
}

pub fn store_snapshot(ctx: &egui::Context, snapshot: UpdateUiSnapshot) {
    ctx.data_mut(|d| d.insert_temp(Id::new(SNAPSHOT_KEY), snapshot));
}

pub fn current_snapshot(ctx: &egui::Context) -> UpdateUiSnapshot {
    ctx.data(|d| d.get_temp::<UpdateUiSnapshot>(Id::new(SNAPSHOT_KEY)))
        .unwrap_or_default()
}

pub fn request_action(ctx: &egui::Context, action: UpdateUiAction) {
    ctx.data_mut(|d| d.insert_temp(Id::new(ACTION_KEY), action));
    ctx.request_repaint();
}

pub fn take_pending_action(ctx: &egui::Context) -> Option<UpdateUiAction> {
    ctx.data_mut(|d| {
        let val = d.get_temp::<UpdateUiAction>(Id::new(ACTION_KEY));
        if val.is_some() {
            d.remove_temp::<UpdateUiAction>(Id::new(ACTION_KEY));
        }
        val
    })
}

/// Returns whether the top-bar update control wants an expanded status pill at the current state.
pub fn wants_status_pill(ctx: &egui::Context) -> bool {
    let snap = current_snapshot(ctx);
    matches!(
        snap.phase,
        UpdaterPhase::UpdateAvailable
            | UpdaterPhase::Downloading { .. }
            | UpdaterPhase::Verifying
            | UpdaterPhase::ReadyToInstall
    )
}

/// Top navigation bar Update button.
/// Renders as a subtle circular icon button when idle/up-to-date, and elevates into an
/// accent/positive status pill when an update is available, downloading, or ready to restart.
pub fn update_nav_button(ui: &mut egui::Ui, size: f32, allow_pill: bool) {
    let snap = current_snapshot(ui.ctx());
    let pal = theme::palette();

    let pill_label: Option<(String, Color32)> = match &snap.phase {
        UpdaterPhase::UpdateAvailable if allow_pill => {
            let label = snap
                .latest_version
                .as_deref()
                .map(|v| format!("v{v}"))
                .unwrap_or_else(|| "Update".into());
            Some((label, pal.accent))
        }
        UpdaterPhase::Downloading { downloaded, total } if allow_pill => {
            let pct = if *total > 0 {
                ((*downloaded as f64 / *total as f64) * 100.0).clamp(0.0, 99.0) as u32
            } else {
                0
            };
            Some((format!("{pct}%"), pal.accent))
        }
        UpdaterPhase::Verifying if allow_pill => Some(("Verify".into(), pal.accent)),
        UpdaterPhase::ReadyToInstall if allow_pill => Some(("Restart".into(), pal.positive)),
        _ => None,
    };

    if let Some((label, tint)) = pill_label {
        let galley = ui
            .painter()
            .layout_no_wrap(label, fonts::bold(11.5), Color32::PLACEHOLDER);
        let pill_w = (galley.size().x + 36.0).clamp(72.0, 114.0);
        let (rect, resp) = ui.allocate_exact_size(vec2(pill_w, size), Sense::click());
        let resp = resp
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text(&snap.status_message);

        let hover = ui
            .ctx()
            .animate_bool_with_time(resp.id, resp.hovered(), 0.16);
        let fill = theme::with_alpha(tint, (36.0 + hover * 28.0).round() as u8);
        let stroke = theme::with_alpha(tint, (125.0 + hover * 85.0).round() as u8);
        let cr = CornerRadius::same(theme::RADIUS_PILL);
        let p = ui.painter_at(rect);
        p.rect_filled(rect, cr, fill);
        p.rect_stroke(rect, cr, Stroke::new(1.0, stroke), StrokeKind::Inside);

        let icon = match snap.phase {
            UpdaterPhase::ReadyToInstall => Icon::Refresh,
            _ => Icon::Download,
        };
        let fg = if pal.dark_mode {
            theme::lerp_color(tint, pal.text, 0.45)
        } else {
            tint
        };
        icons::paint(&p, icon, pos2(rect.left() + 14.0, rect.center().y), 14.0, fg);
        p.galley(
            pos2(rect.left() + 26.0, rect.center().y - galley.size().y * 0.5),
            galley,
            fg,
        );
        if resp.clicked() {
            set_open(ui.ctx(), true);
        }
        return;
    }

    let has_badge = matches!(
        snap.phase,
        UpdaterPhase::UpdateAvailable
            | UpdaterPhase::Downloading { .. }
            | UpdaterPhase::Verifying
            | UpdaterPhase::ReadyToInstall
    );
    let badge_col = if snap.phase == UpdaterPhase::ReadyToInstall {
        pal.positive
    } else {
        pal.accent
    };
    let tooltip = match snap.phase {
        UpdaterPhase::Checking { .. } => "Checking for updates...".to_string(),
        UpdaterPhase::UpdateAvailable => snap.status_message.clone(),
        UpdaterPhase::ReadyToInstall => "Update ready — click to Install & Restart".to_string(),
        _ if !snap.auto_update_check => {
            format!("Updates (v{} • Auto-check off)", snap.current_version)
        }
        _ => format!("Check for Updates (v{})", snap.current_version),
    };

    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    let resp = resp
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(tooltip);
    let hover = ui
        .ctx()
        .animate_bool_with_time(resp.id, resp.hovered(), 0.16);

    let fill = theme::lerp_color(pal.capsule_bg, pal.surface_hover, hover);
    let fg = if has_badge {
        badge_col
    } else {
        theme::lerp_color(pal.text_weak, pal.text, hover)
    };
    let cr = CornerRadius::same(theme::RADIUS_PILL);
    let p = ui.painter_at(rect);
    p.rect_filled(rect, cr, fill);
    if pal.border_enabled || hover > 0.02 {
        let base_stroke = if pal.border_enabled {
            pal.border
        } else {
            Color32::TRANSPARENT
        };
        let stroke = theme::lerp_color(base_stroke, pal.accent, hover * 0.45);
        if stroke.a() > 0 {
            p.rect_stroke(rect, cr, Stroke::new(1.0, stroke), StrokeKind::Inside);
        }
    }
    icons::paint(&p, Icon::Download, rect.center(), size * 0.46, fg);

    if has_badge {
        p.circle_filled(pos2(rect.right() - 5.5, rect.top() + 5.5), 3.8, badge_col);
    }

    if resp.clicked() {
        set_open(ui.ctx(), true);
    }
}
