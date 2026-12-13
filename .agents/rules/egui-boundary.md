---
trigger: glob
globs: "src/core/ui/**/*.rs"
---

# egui UI conventions

- One screen = one `pub fn <name>_ui(mut contexts: EguiContexts, ...)`.
- Always start with:
  ```rust
  let Ok(ctx) = contexts.ctx_mut() else { return; };
  let Ok(window) = windows.single() else { return; };
  let size = crate::core::ui::page_size(ctx, window);
  ```
- Wrap content in `widgets::page(ctx, "<id>", size, |ui| { ... })`.
- Use existing `widgets::*` helpers (`page`, `page_inner`, `fixed_card`, `tile`, `primary_button`, `ghost_button`, `chip`, `big_value`, `small_label`, `muted`, `bar_chart`, `thousands`) and `theme::*` helpers. Avoid raw hardcoded colors or ad-hoc `egui::Frame` styling when a shared helper exists.
- Colors and radii must come from `theme_palette::current()` (`UiPalette`) or `widgets::{bg(), surface(), surface_2(), surface_hover(), border(), text(), text_weak(), text_subtle(), grid(), positive(), negative(), target_yellow()}`; accent comes from `UiAccent` / `theme_palette::current().accent`. Do not hardcode `Color32::from_rgb` outside `theme*.rs`, `palette.rs`, or `appearance/`.
- Layout: for the main page grid use exact rects (`allocate_exact_size` + `new_child` + `UiBuilder`), as in `src/core/ui/menu/mod.rs`. Never use `horizontal_top` for the main grid.
- Navigation: `next_state.set(AppState::X)`; never push/pop screens manually.
- Data: `Res<TaskRegistry>`, `ResMut<SelectedTask>`, `Res<Scores>`; never query the ECS directly from UI.
