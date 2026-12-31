//! Toast notification manager: stacked, auto-dismissing notifications.

use std::time::{Duration, Instant};

use egui::{
    Align2, Area, Color32, Context, CornerRadius, FontFamily, FontId, Frame, Id, Layout, Margin,
    Order, RichText, Stroke, Vec2,
};

use crate::icons;
use crate::motion::ease_out_cubic;
use crate::theme::{tokens, FAMILY_ICONS};

/// Severity/kind of a toast notification.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToastKind {
    Info,
    Success,
    Warning,
    Error,
}

struct ToastItem {
    id: u64,
    message: String,
    kind: ToastKind,
    created_at: Instant,
    duration: Duration,
}

/// Owns and renders the stack of active toast notifications.
#[derive(Default)]
pub struct ToastManager {
    next_id: u64,
    items: Vec<ToastItem>,
}

impl ToastManager {
    /// Creates an empty toast manager.
    pub fn new() -> Self {
        Self::default()
    }

    /// Pushes a toast with a custom duration in seconds.
    pub fn push(&mut self, message: impl Into<String>, kind: ToastKind, duration_secs: f32) {
        self.next_id += 1;
        self.items.push(ToastItem {
            id: self.next_id,
            message: message.into(),
            kind,
            created_at: Instant::now(),
            duration: Duration::from_secs_f32(duration_secs),
        });
    }

    /// Pushes an informational toast (3s).
    pub fn info(&mut self, msg: impl Into<String>) {
        self.push(msg, ToastKind::Info, 3.0);
    }

    /// Pushes a success toast (3s).
    pub fn success(&mut self, msg: impl Into<String>) {
        self.push(msg, ToastKind::Success, 3.0);
    }

    /// Pushes a warning toast (4s).
    pub fn warning(&mut self, msg: impl Into<String>) {
        self.push(msg, ToastKind::Warning, 4.0);
    }

    /// Pushes an error toast (4.5s).
    pub fn error(&mut self, msg: impl Into<String>) {
        self.push(msg, ToastKind::Error, 4.5);
    }

    /// Renders all active toasts in the bottom-right corner.
    pub fn show(&mut self, ctx: &Context) {
        let now = Instant::now();
        self.items
            .retain(|item| now.duration_since(item.created_at) < item.duration);

        if self.items.is_empty() {
            return;
        }

        ctx.request_repaint_after(Duration::from_millis(16));
        let t = tokens(ctx);
        let mut dismissed: Vec<u64> = Vec::new();
        let items = &self.items;

        Area::new(Id::unique("egui_next_toasts"))
            .anchor(Align2::RIGHT_BOTTOM, Vec2::new(-20.0, -20.0))
            .order(Order::Tooltip)
            .show(ctx, |ui| {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = t.space_sm;

                    for item in items.iter().rev() {
                        let elapsed = now.duration_since(item.created_at).as_secs_f32();
                        let total = item.duration.as_secs_f32();

                        // Fade-in 0.15s, fade-out 0.25s.
                        let alpha = if elapsed < 0.15 {
                            elapsed / 0.15
                        } else if total - elapsed < 0.25 {
                            (total - elapsed) / 0.25
                        } else {
                            1.0
                        }
                        .clamp(0.0, 1.0);

                        let slide_in =
                            (1.0 - ease_out_cubic((elapsed / 0.15).clamp(0.0, 1.0))) * 14.0;

                        let (accent, icon) = match item.kind {
                            ToastKind::Info => (t.info, icons::INFO),
                            ToastKind::Success => (t.success, icons::CHECK),
                            ToastKind::Warning => (t.warning, icons::TRIANGLE_ALERT),
                            ToastKind::Error => (t.danger, icons::CIRCLE_ALERT),
                        };

                        let bg = with_alpha(t.bg_surface, 0.96 * alpha);
                        let stroke = with_alpha(t.border_strong, alpha);
                        let text_color = with_alpha(t.text_primary, alpha);
                        let muted_color = with_alpha(t.text_muted, alpha);

                        ui.horizontal(|ui| {
                            if slide_in > 0.5 {
                                ui.add_space(slide_in);
                            }
                            Frame::new()
                                .fill(bg)
                                .stroke(Stroke::new(1.0, stroke))
                                .corner_radius(CornerRadius::same(10))
                                .inner_margin(Margin::symmetric(14, 10))
                                .show(ui, |ui| {
                                    ui.set_min_width(240.0);
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            RichText::new(icon)
                                                .font(FontId::new(
                                                    14.0,
                                                    FontFamily::Name(FAMILY_ICONS.into()),
                                                ))
                                                .color(with_alpha(accent, alpha)),
                                        );
                                        ui.add_space(2.0);
                                        ui.label(
                                            RichText::new(&item.message)
                                                .size(13.0)
                                                .color(text_color),
                                        );
                                        ui.with_layout(
                                            Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                let close = ui.add(
                                                    egui::Button::new(
                                                        RichText::new(icons::CLOSE)
                                                            .font(FontId::new(
                                                                10.5,
                                                                FontFamily::Name(
                                                                    FAMILY_ICONS.into(),
                                                                ),
                                                            ))
                                                            .color(muted_color),
                                                    )
                                                    .frame(false),
                                                );
                                                if close.clicked() {
                                                    dismissed.push(item.id);
                                                }
                                            },
                                        );
                                    });
                                });
                        });
                    }
                });
            });

        if !dismissed.is_empty() {
            self.items.retain(|item| !dismissed.contains(&item.id));
        }
    }
}

fn with_alpha(color: Color32, alpha: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(
        color.r(),
        color.g(),
        color.b(),
        (color.a() as f32 * alpha.clamp(0.0, 1.0)).round() as u8,
    )
}
