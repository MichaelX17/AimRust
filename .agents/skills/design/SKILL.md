---
name: design
description: egui UI architecture, dynamic UiPalette tokens, and UI boundary enforcement for AimRust. Use when editing src/core/ui/ screens, themes, appearance controls, or widgets.
---

# AimRust UI & Design System Skill

## Scope
- All UI lives strictly inside `src/core/ui/` using `bevy_egui = "=0.43.1"`.
- Visual tokens come from `UiPalette` (`src/core/ui/theme_palette.rs`, derived from `AppearanceCfg`) accessed via `theme_palette::current()` or `widgets::{bg(), surface(), surface_2(), surface_hover(), border(), text(), text_weak(), text_subtle(), grid(), positive(), negative(), target_yellow()}`.

## Invariants
1. **No `bevy_ui`:** Never use `bevy_ui`, `Node`, or `Text2d` anywhere in `src/`.
2. **Strict egui boundary:** Never import `egui` or `bevy_egui` in `src/tasks/` or `src/world/`.
3. **Token discipline:** Avoid raw `Color32::from_rgb` / `Color32::from_rgba` in screen files (`menu/`, `settings/`, `results/`, `task_select/`, `hud.rs`, `pause.rs`). Route colors and corner radii through `theme_palette::current()` or `widgets::*()`.
4. **Responsive layout:** Derive page dimensions via `crate::core::ui::page_size(ctx, window)` and wrap screens in `widgets::page(ctx, "<id>", size, |ui| ...)`.
5. **State-driven navigation:** Switch screens with `next_state.set(AppState::X)`; never manually push/pop screens or query 3D ECS entities from UI.

## Verification
Run the zero-dependency UI boundary checker:
```bash
python3 .agents/skills/design/scripts/verify_ui.py
```
Pass `--show-colors` to list hardcoded `Color32` sites outside theme/palette/appearance modules.
