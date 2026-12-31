//! Showcase application demonstrating all egui-next modules and widgets.
//!
//! Run with: `cargo run --example showcase`

use eframe::egui;
use egui_next::prelude::*;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("egui-next Showcase")
            .with_inner_size([1040.0, 760.0])
            .with_min_inner_size([720.0, 520.0]),
        ..Default::default()
    };

    eframe::run_native(
        "egui-next Showcase",
        options,
        Box::new(|cc| {
            apply_theme(&cc.egui_ctx, &Tokens::dark());
            Ok(Box::new(ShowcaseApp::new()))
        }),
    )
}

struct Session {
    title: String,
    when: String,
}

struct ShowcaseApp {
    recording: bool,
    show_hud: bool,
    show_presence: bool,
    search_query: String,
    palette: CommandPalette,
    toasts: ToastManager,
    inspector: ThemeInspector,
    sessions: Vec<Session>,
    transcript_rows: Vec<String>,
}

impl ShowcaseApp {
    fn new() -> Self {
        let sessions = vec![
            Session {
                title: "Weekly Product Sync".into(),
                when: "10:30 WIB".into(),
            },
            Session {
                title: "TinyASR Sidecar Review".into(),
                when: "Yesterday".into(),
            },
            Session {
                title: "egui-next Design Crit".into(),
                when: "2 days ago".into(),
            },
            Session {
                title: "Customer Discovery Call".into(),
                when: "Last week".into(),
            },
            Session {
                title: "Release Checklist".into(),
                when: "Last week".into(),
            },
        ];

        let transcript_rows = (0..600)
            .map(|i| {
                format!(
                    "[{:02}:{:02}] Speaker {} — transcript line #{:04} about recording, summaries and privacy.",
                    i / 60,
                    i % 60,
                    if i % 2 == 0 { "You" } else { "Remote" },
                    i + 1
                )
            })
            .collect();

        Self {
            recording: false,
            show_hud: true,
            show_presence: false,
            search_query: String::new(),
            palette: CommandPalette::new(),
            toasts: ToastManager::new(),
            inspector: ThemeInspector::new(),
            sessions,
            transcript_rows,
        }
    }

    fn handle_action(&mut self, action: &str) {
        match action {
            "toggle_rec" => {
                self.recording = !self.recording;
                if self.recording {
                    self.toasts.success("Recording started.");
                } else {
                    self.toasts.info("Recording stopped and saved.");
                }
            }
            "toggle_hud" => {
                self.show_hud = !self.show_hud;
                self.toasts.info(if self.show_hud {
                    "Floating HUD shown."
                } else {
                    "Floating HUD hidden."
                });
            }
            "toggle_inspector" => {
                self.inspector.toggle();
                self.toasts.info(if self.inspector.open {
                    "Theme inspector opened."
                } else {
                    "Theme inspector closed."
                });
            }
            "toast_info" => self.toasts.info("This is an informational toast."),
            "toast_success" => self.toasts.success("Changes saved successfully."),
            "toast_warning" => self.toasts.warning("Storage is running low."),
            "toast_error" => self.toasts.error("Unable to reach the sidecar engine."),
            "export_md" => self.toasts.success("Transcript exported to Markdown."),
            _ => {}
        }
    }

    fn render_floating_hud(&mut self, ctx: &egui::Context) {
        if !self.show_hud {
            return;
        }

        let t = tokens(ctx);
        let recording = self.recording;
        let mut close_requested = false;

        let hud_id = egui::ViewportId::from_hash_of("egui_next_showcase_hud");
        let builder = WindowPreset::floating_hud("egui-next HUD", 360.0, 108.0);

        ctx.show_viewport_immediate(hud_id, builder, |hud_ui, _class| {
            let hud_ctx = hud_ui.ctx().clone();
            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(egui::Color32::TRANSPARENT))
                .show(hud_ui, |ui| {
                    WindowPreset::show_hud_surface(ui, &hud_ctx, |ui| {
                        ui.horizontal(|ui| {
                            let dot_color = if recording { t.danger } else { t.text_subtle };
                            pulse_dot(ui, dot_color, recording, 4.0);
                            ui.label(
                                Text::label(if recording { "LIVE" } else { "IDLE" })
                                    .color(dot_color),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if Button::ghost("")
                                        .icon(icons::CLOSE)
                                        .size(ButtonSize::Sm)
                                        .show(ui)
                                        .clicked()
                                    {
                                        close_requested = true;
                                    }
                                },
                            );
                        });
                        ui.add_space(4.0);
                        ui.label(Text::body(if recording {
                            "Listening to mic + system audio..."
                        } else {
                            "Floating HUD is ready. Drag to move."
                        }));
                    });
                });

            if hud_ctx.input(|i| i.viewport().close_requested()) {
                close_requested = true;
            }
        });
        if close_requested {
            self.show_hud = false;
        }
    }
}

impl eframe::App for ShowcaseApp {
    fn ui(&mut self, root_ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = root_ui.ctx().clone();
        let t = tokens(&ctx);

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(t.bg_base)
                    .inner_margin(egui::Margin::same(t.space_lg as i8)),
            )
            .show(root_ui, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        // Header
                        between(
                            ui,
                            |ui| {
                                ui.vertical(|ui| {
                                    ui.label(Text::h1("egui-next"));
                                    ui.label(Text::muted(
                                        "Modern UI framework layer for egui — v0.1 showcase",
                                    ));
                                });
                            },
                            |ui| {
                                row(ui, t.space_sm, |ui| {
                                    if self.recording {
                                        Badge::danger("Recording").dot().show(ui);
                                    } else {
                                        Badge::success("Ready (Local)").dot().show(ui);
                                    }
                                    if Button::secondary("Command Palette")
                                        .icon(icons::COMMAND)
                                        .show(ui)
                                        .clicked()
                                    {
                                        self.palette.open();
                                    }
                                    if Button::ghost("Theme Inspector")
                                        .icon(icons::SETTINGS)
                                        .show(ui)
                                        .clicked()
                                    {
                                        self.inspector.toggle();
                                    }
                                    if Button::secondary("HUD")
                                        .icon(icons::MONITOR)
                                        .show(ui)
                                        .clicked()
                                    {
                                        self.handle_action("toggle_hud");
                                    }
                                });
                            },
                        );

                        ui.add_space(t.space_md);
                        divider(ui);
                        ui.add_space(t.space_md);

                        // Controls
                        card(ui, |ui| {
                            between(
                                ui,
                                |ui| {
                                    ui.label(Text::h2("Controls"));
                                },
                                |ui| {
                                    ui.label(Text::caption("Buttons & badges"));
                                },
                            );
                            ui.add_space(t.space_md);

                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing =
                                    egui::vec2(t.space_sm, t.space_sm);
                                if self.recording {
                                    if Button::destructive("Stop Recording")
                                        .icon(icons::PAUSE)
                                        .size(ButtonSize::Sm)
                                        .show(ui)
                                        .clicked()
                                    {
                                        self.handle_action("toggle_rec");
                                    }
                                } else if Button::primary("Start Recording")
                                    .icon(icons::MIC)
                                    .show(ui)
                                    .clicked()
                                {
                                    self.handle_action("toggle_rec");
                                }

                                if Button::secondary("Toggle HUD")
                                    .show(ui)
                                    .clicked()
                                {
                                    self.handle_action("toggle_hud");
                                }
                                if Button::ghost("Export Markdown")
                                    .icon(icons::DOWNLOAD)
                                    .show(ui)
                                    .clicked()
                                {
                                    self.handle_action("export_md");
                                }
                                Button::secondary("Disabled")
                                    .enabled(false)
                                    .show(ui);
                            });

                            ui.add_space(t.space_md);
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing =
                                    egui::vec2(t.space_sm, t.space_sm);
                                Button::primary("Small").size(ButtonSize::Sm).show(ui);
                                Button::primary("Medium").size(ButtonSize::Md).show(ui);
                                Button::primary("Large").size(ButtonSize::Lg).show(ui);
                                ui.add_space(t.space_sm);
                                Badge::neutral("Neutral").show(ui);
                                Badge::info("Info").show(ui);
                                Badge::success("Success").dot().show(ui);
                                Badge::warning("Warning").show(ui);
                                Badge::danger("Danger").dot().show(ui);
                                Badge::info("Synced").icon(icons::CHECK).show(ui);
                            });
                        });

                        ui.add_space(t.space_md);

                        // Sessions + search
                        card(ui, |ui| {
                            between(
                                ui,
                                |ui| {
                                    ui.label(Text::h2("Sessions"));
                                },
                                |ui| {
                                    ui.label(Text::caption(format!(
                                        "{} saved",
                                        self.sessions.len()
                                    )));
                                },
                            );
                            ui.add_space(t.space_sm);
                            Input::search(&mut self.search_query, "Search sessions...")
                                .show(ui);
                            ui.add_space(t.space_sm);

                            let query = self.search_query.trim().to_lowercase();
                            let filtered: Vec<usize> = self
                                .sessions
                                .iter()
                                .enumerate()
                                .filter(|(_, s)| {
                                    query.is_empty()
                                        || s.title.to_lowercase().contains(&query)
                                })
                                .map(|(i, _)| i)
                                .collect();

                            if filtered.is_empty() {
                                ui.label(Text::muted("No sessions match your search."));
                            } else {
                                stack(ui, t.space_sm, |ui| {
                                    for idx in filtered {
                                        let title = self.sessions[idx].title.clone();
                                        let when = self.sessions[idx].when.clone();
                                        let clicked = InteractiveCard::new(("session", idx))
                                            .padding(12.0)
                                            .show(ui, |ui, state| {
                                                between(
                                                    ui,
                                                    |ui| {
                                                        let title_color = if state.hovered {
                                                            t.text_primary
                                                        } else {
                                                            t.text_secondary
                                                        };
                                                        ui.label(
                                                            Text::label(title.clone())
                                                                .color(title_color),
                                                        );
                                                    },
                                                    |ui| {
                                                        ui.label(Text::caption(when.clone()));
                                                    },
                                                );
                                            })
                                            .clicked();

                                        if clicked {
                                            self.toasts
                                                .info(format!("Opened session: {title}"));
                                        }
                                    }
                                });
                            }
                        });

                        ui.add_space(t.space_md);

                        // Motion & notifications
                        card(ui, |ui| {
                            ui.label(Text::h2("Motion & Notifications"));
                            ui.add_space(t.space_sm);

                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = t.space_sm;
                                let dot_color = if self.recording {
                                    t.danger
                                } else {
                                    t.text_subtle
                                };
                                pulse_dot(ui, dot_color, self.recording, 4.0);
                                ui.label(
                                    Text::label(if self.recording {
                                        "LIVE"
                                    } else {
                                        "IDLE"
                                    })
                                    .color(dot_color),
                                );
                                ui.add_space(t.space_md);
                                skeleton_block(ui, 180.0, 12.0);
                                skeleton_block(ui, 120.0, 12.0);
                            });

                            ui.add_space(t.space_md);
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing =
                                    egui::vec2(t.space_sm, t.space_sm);
                                if Button::secondary("Info Toast").show(ui).clicked() {
                                    self.handle_action("toast_info");
                                }
                                if Button::secondary("Success Toast").show(ui).clicked() {
                                    self.handle_action("toast_success");
                                }
                                if Button::secondary("Warning Toast").show(ui).clicked() {
                                    self.handle_action("toast_warning");
                                }
                                if Button::secondary("Error Toast").show(ui).clicked() {
                                    self.handle_action("toast_error");
                                }
                                if Button::ghost(if self.show_presence {
                                    "Hide Presence Panel"
                                } else {
                                    "Show Presence Panel"
                                })
                                .show(ui)
                                .clicked()
                                {
                                    self.show_presence = !self.show_presence;
                                }
                            });

                            if let Some(p) = presence(
                                ui.ctx(),
                                egui::Id::unique("showcase_presence"),
                                self.show_presence,
                                t.anim_medium,
                            ) {
                                let alpha = ease_out_cubic(p);
                                ui.add_space(t.space_sm);
                                egui::Frame::new()
                                    .fill(egui::Color32::from_rgba_unmultiplied(
                                        39,
                                        39,
                                        42,
                                        (255.0 * alpha) as u8,
                                    ))
                                    .corner_radius(egui::CornerRadius::same(t.radius_md))
                                    .inner_margin(egui::Margin::symmetric(12, 8))
                                    .show(ui, |ui| {
                                        ui.label(
                                            egui::RichText::new(
                                                "Animated presence panel — fades and collapses smoothly.",
                                            )
                                            .size(12.5)
                                            .color(egui::Color32::from_rgba_unmultiplied(
                                                228,
                                                228,
                                                231,
                                                (255.0 * alpha) as u8,
                                            )),
                                        );
                                    });
                            }
                        });

                        ui.add_space(t.space_md);

                        // Virtual transcript
                        card(ui, |ui| {
                            between(
                                ui,
                                |ui| {
                                    ui.label(Text::h2("Virtual Transcript"));
                                },
                                |ui| {
                                    ui.label(Text::caption(format!(
                                        "{} rows",
                                        self.transcript_rows.len()
                                    )));
                                },
                            );
                            ui.add_space(t.space_sm);

                            let rows = &self.transcript_rows;
                            ui.allocate_ui_with_layout(
                                egui::vec2(ui.available_width(), 200.0),
                                egui::Layout::top_down(egui::Align::Min),
                                |ui| {
                                    virtual_list(ui, 22.0, rows.len(), |ui, idx| {
                                        ui.label(Text::mono(rows[idx].clone()));
                                    });
                                },
                            );
                        });

                        ui.add_space(t.space_lg);
                        ui.label(Text::caption(
                            "Press Ctrl/Cmd+K to open the command palette.",
                        ));
                    });
            });

        // Command palette overlay
        let commands = [
            CommandItem {
                id: "toggle_rec",
                label: "Start / Stop Recording",
                shortcut: Some("Cmd+R"),
            },
            CommandItem {
                id: "toggle_hud",
                label: "Toggle Floating HUD",
                shortcut: Some("Cmd+H"),
            },
            CommandItem {
                id: "toggle_inspector",
                label: "Toggle Theme Inspector",
                shortcut: Some("Cmd+I"),
            },
            CommandItem {
                id: "toast_info",
                label: "Trigger Info Toast",
                shortcut: None,
            },
            CommandItem {
                id: "toast_success",
                label: "Trigger Success Toast",
                shortcut: None,
            },
            CommandItem {
                id: "toast_warning",
                label: "Trigger Warning Toast",
                shortcut: None,
            },
            CommandItem {
                id: "toast_error",
                label: "Trigger Error Toast",
                shortcut: None,
            },
            CommandItem {
                id: "export_md",
                label: "Export Transcript to Markdown",
                shortcut: None,
            },
        ];

        if let Some(action) = self.palette.show(&ctx, &commands) {
            self.handle_action(action);
        }

        self.toasts.show(&ctx);
        self.inspector.show(&ctx);
        self.render_floating_hud(&ctx);
    }
}
