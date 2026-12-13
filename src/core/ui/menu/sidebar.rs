//! Navigation tab identity and shared egui context keys for AimRust's top-capsule launcher bar.

use bevy_egui::egui;

const DASHBOARD_TAB_KEY: &str = "dashboard_active_tab";
pub const APP_LOGO_KEY: &str = "aimrust_app_logo_tex";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NavTab {
    Dashboard,
    PlayTasks,
    SensFinder,
    Leaderboard,
    Appearance,
    Settings,
}

impl NavTab {
    pub const fn order(self) -> i32 {
        match self {
            Self::Dashboard => 0,
            Self::PlayTasks => 1,
            Self::SensFinder => 2,
            Self::Leaderboard => 3,
            Self::Appearance => 4,
            Self::Settings => 5,
        }
    }
}

pub fn active_dashboard_tab(ctx: &egui::Context) -> NavTab {
    ctx.data(|d| d.get_temp::<NavTab>(egui::Id::new(DASHBOARD_TAB_KEY)))
        .unwrap_or(NavTab::Dashboard)
}

pub fn set_dashboard_tab(ctx: &egui::Context, tab: NavTab) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::new(DASHBOARD_TAB_KEY), tab));
}
