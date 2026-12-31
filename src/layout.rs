//! Declarative layout primitives bound to the active design tokens.

use egui::{
    Align, CornerRadius, Frame, InnerResponse, Layout, Margin, ScrollArea, Sense, Stroke, Ui, Vec2,
};

use crate::theme::tokens;

/// Standard card container: `bg_surface`, 1px border, soft radius, and token padding.
pub fn card<R>(ui: &mut Ui, add_contents: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
    let t = tokens(ui.ctx());
    Frame::new()
        .fill(t.bg_surface)
        .stroke(Stroke::new(1.0, t.border))
        .corner_radius(CornerRadius::same(t.radius_lg))
        .inner_margin(Margin::same(t.space_md as i8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add_contents(ui)
        })
}

/// Horizontal row with a controlled gap and centered vertical alignment.
pub fn row<R>(ui: &mut Ui, gap: f32, add_contents: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        add_contents(ui)
    })
}

/// Vertical stack with a controlled gap.
pub fn stack<R>(
    ui: &mut Ui,
    gap: f32,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> InnerResponse<R> {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = gap;
        add_contents(ui)
    })
}

/// `justify-between` layout: one group on the left, one group pinned to the right.
pub fn between(ui: &mut Ui, left: impl FnOnce(&mut Ui), right: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        left(ui);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            right(ui);
        });
    });
}

/// Horizontal divider line using the active border token.
pub fn divider(ui: &mut Ui) {
    let t = tokens(ui.ctx());
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
    ui.painter()
        .hline(rect.x_range(), rect.center().y, Stroke::new(1.0, t.border));
}

/// Adds space along the current layout direction.
pub fn spacer(ui: &mut Ui, amount: f32) {
    ui.add_space(amount);
}

/// Lays out `count` items in a grid with `cols` columns and a fixed gap.
pub fn grid_cards(
    ui: &mut Ui,
    cols: usize,
    gap: f32,
    count: usize,
    mut add_item: impl FnMut(&mut Ui, usize),
) {
    let cols = cols.max(1);
    let total_width = ui.available_width();
    let cell_width =
        ((total_width - gap * (cols.saturating_sub(1) as f32)) / cols as f32).max(40.0);

    for row_start in (0..count).step_by(cols) {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for i in 0..cols {
                let idx = row_start + i;
                if idx >= count {
                    break;
                }
                ui.vertical(|ui| {
                    ui.set_width(cell_width);
                    add_item(ui, idx);
                });
            }
        });
        if row_start + cols < count {
            ui.add_space(gap);
        }
    }
}

/// Virtualized list wrapper around `ScrollArea::show_rows`.
///
/// Only visible rows are laid out, keeping long transcript/log lists smooth.
pub fn virtual_list(
    ui: &mut Ui,
    row_height: f32,
    row_count: usize,
    mut add_row: impl FnMut(&mut Ui, usize),
) {
    ScrollArea::vertical()
        .auto_shrink([false, false])
        .show_rows(ui, row_height, row_count, |ui, range| {
            for idx in range {
                add_row(ui, idx);
            }
        });
}
