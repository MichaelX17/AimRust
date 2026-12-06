//! Gameplay HUD (timer, score, accuracy/tracking) and 3-2-1 countdown overlay rendered in egui.
//! Caches shaped `Arc<Galley>`s keyed by displayed values so active gameplay frames incur zero
//! string allocations and half the text-layout work.

use std::sync::Arc;

use bevy::prelude::*;
use bevy_egui::{EguiContexts, egui};
use egui::{Align2, Color32, FontId, Galley, Id, LayerId, Order, Pos2, Vec2};

use crate::core::round::{Countdown, RoundTimer};
use crate::core::score::{RoundScore, click_accuracy, scoring_mode};
use crate::core::task_api::{ScoringMode, SelectedTask, TaskRegistry};

/// Formats whole seconds as `mm:ss`.
pub fn format_time(seconds: u32) -> String {
    format!("{:02}:{:02}", seconds / 60, seconds % 60)
}

fn draw_shadowed_galley(
    painter: &egui::Painter,
    pos: Pos2,
    align: Align2,
    galley: &Arc<Galley>,
    shadow_offset: Vec2,
    shadow_alpha: u8,
) {
    let top_left = align.anchor_size(pos, galley.size()).min;
    painter.galley(
        top_left + shadow_offset,
        Arc::clone(galley),
        Color32::from_rgba_unmultiplied(0, 0, 0, shadow_alpha),
    );
    painter.galley(top_left, Arc::clone(galley), Color32::WHITE);
}

#[derive(Default)]
pub struct HudCache {
    mode: Option<ScoringMode>,
    ppp_bits: u32,
    seconds: Option<u32>,
    time_galley: Option<Arc<Galley>>,
    points: Option<i32>,
    score_galley: Option<Arc<Galley>>,
    acc_key: Option<(ScoringMode, u64)>,
    acc_galley: Option<Arc<Galley>>,
}

/// Top bar displaying remaining time, score, and accuracy/tracking time during gameplay.
pub fn hud_ui(
    mut contexts: EguiContexts,
    timer: Res<RoundTimer>,
    score: Res<RoundScore>,
    registry: Res<TaskRegistry>,
    selected: Res<SelectedTask>,
    mut cache: Local<HudCache>,
) {
    let Ok(ctx) = contexts.ctx_mut() else {
        return;
    };
    let rect = ctx.content_rect();
    let painter = ctx.layer_painter(LayerId::new(Order::Foreground, Id::new("gameplay_hud")));
    let ppp_bits = ctx.pixels_per_point().to_bits();
    if cache.ppp_bits != ppp_bits {
        cache.ppp_bits = ppp_bits;
        cache.seconds = None;
        cache.points = None;
        cache.acc_key = None;
    }

    let mode = if selected.is_changed() || cache.mode.is_none() {
        let m = scoring_mode(&registry, &selected);
        cache.mode = Some(m);
        m
    } else {
        cache.mode.unwrap_or(ScoringMode::Click)
    };

    let font = FontId::proportional(24.0);
    let seconds = timer.remaining.ceil().max(0.0) as u32;
    if cache.seconds != Some(seconds) || cache.time_galley.is_none() {
        cache.seconds = Some(seconds);
        cache.time_galley = Some(painter.layout_no_wrap(
            format_time(seconds),
            font.clone(),
            Color32::PLACEHOLDER,
        ));
    }

    let points = score.points.max(0);
    if cache.points != Some(points) || cache.score_galley.is_none() {
        cache.points = Some(points);
        cache.score_galley = Some(painter.layout_no_wrap(
            points.to_string(),
            font.clone(),
            Color32::PLACEHOLDER,
        ));
    }

    let acc_val = match mode {
        ScoringMode::Click => click_accuracy(&score).round().max(0.0) as u64,
        ScoringMode::Tracking => score.tracking_ms.max(0.0).floor() as u64,
    };
    let acc_key = (mode, acc_val);
    if cache.acc_key != Some(acc_key) || cache.acc_galley.is_none() {
        cache.acc_key = Some(acc_key);
        let acc_str = match mode {
            ScoringMode::Click => format!("{acc_val}%"),
            ScoringMode::Tracking => format!("{acc_val} ms"),
        };
        cache.acc_galley = Some(painter.layout_no_wrap(acc_str, font, Color32::PLACEHOLDER));
    }

    let y = rect.top() + 14.0;
    let pad_x = 20.0;
    let shadow = Vec2::new(2.0, 2.0);

    if let Some(galley) = cache.time_galley.as_ref() {
        draw_shadowed_galley(
            &painter,
            Pos2::new(rect.left() + pad_x, y),
            Align2::LEFT_TOP,
            galley,
            shadow,
            215,
        );
    }
    if let Some(galley) = cache.score_galley.as_ref() {
        draw_shadowed_galley(
            &painter,
            Pos2::new(rect.center().x, y),
            Align2::CENTER_TOP,
            galley,
            shadow,
            215,
        );
    }
    if let Some(galley) = cache.acc_galley.as_ref() {
        draw_shadowed_galley(
            &painter,
            Pos2::new(rect.right() - pad_x, y),
            Align2::RIGHT_TOP,
            galley,
            shadow,
            215,
        );
    }
}

#[derive(Default)]
pub struct CountdownCache {
    digit: u32,
    ppp_bits: u32,
    galley: Option<Arc<Galley>>,
}

/// Big centered 3-2-1 text during the countdown with a drop shadow for contrast.
pub fn countdown_ui(
    mut contexts: EguiContexts,
    countdown: Res<Countdown>,
    mut cache: Local<CountdownCache>,
) {
    let Ok(ctx) = contexts.ctx_mut() else {
        return;
    };
    let digit = countdown.remaining.ceil().clamp(1.0, 3.0) as u32;
    let ppp_bits = ctx.pixels_per_point().to_bits();
    let painter = ctx.layer_painter(LayerId::new(Order::Foreground, Id::new("countdown")));

    if cache.digit != digit || cache.ppp_bits != ppp_bits || cache.galley.is_none() {
        cache.digit = digit;
        cache.ppp_bits = ppp_bits;
        let label = match digit {
            1 => "1",
            2 => "2",
            _ => "3",
        };
        cache.galley = Some(painter.layout_no_wrap(
            label.to_owned(),
            FontId::proportional(140.0),
            Color32::PLACEHOLDER,
        ));
    }

    if let Some(galley) = cache.galley.as_ref() {
        draw_shadowed_galley(
            &painter,
            ctx.content_rect().center(),
            Align2::CENTER_CENTER,
            galley,
            Vec2::new(4.0, 6.0),
            200,
        );
    }
}
