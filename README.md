<h1 align="center">egui-next</h1>

<p align="center">
  <b>A modern, lightweight, border-driven UI framework layer for <code>egui</code> / <code>eframe</code>.</b><br/>
  Native Rust speed and a Zinc design system — without the default "debug tool" look.
</p>

<p align="center">
  <a href="#license"><img alt="License: MIT OR Apache-2.0" src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg"></a>
  <img alt="egui 0.38" src="https://img.shields.io/badge/egui-0.38-1f6feb.svg">
  <img alt="Rust edition 2021" src="https://img.shields.io/badge/rust-edition%202021-orange.svg">
  <img alt="Status v0.1" src="https://img.shields.io/badge/status-v0.1-brightgreen.svg">
</p>

<p align="center">
  <img src="assets/screenshots/showcase.png" alt="egui-next showcase application" width="88%">
</p>

<p align="center">
  <sub>The bundled <code>showcase</code> example: Zinc dark theme, Inter + JetBrains Mono, Lucide icons, interactive cards, badges, focus-aware search input, and buttons with animated hover/press states.</sub>
</p>

---

## Why egui-next?

`egui` is fast, tiny, and pure Rust — but its default styling reads like an internal debug tool, and every app ends up rebuilding the same buttons, cards, toasts, and layout helpers.

**egui-next is that missing layer.** Built directly on `egui` / `eframe`, it gives you:

- **A real design system out of the box** — Zinc dark/light tokens, border-driven elevation, controlled spacing scale, soft radii, and density presets.
- **Modern typography and icons** — Inter (Regular/Medium/SemiBold), JetBrains Mono, and the Lucide icon font are bundled and wired into named font families. No asset hunting, no tofu icons.
- **Motion that feels alive** — animated hover/press/focus transitions, mount/unmount `presence`, pulsing status dots, and shimmer skeletons. Repaints are requested only while animations are active.
- **Pieces you would otherwise rewrite** — command palette (Cmd/Ctrl+K), searchable grouped picker dialog, modal loading overlay with progress, toast stack, interactive cards with selected state, badges, progress bars, search/text input, and a frameless always-on-top HUD viewport preset.
- **A live Theme Inspector (debug builds)** — tweak colors, spacing, radii, and animation timings at runtime; the release build compiles it to a no-op.
- **Commercial-friendly licensing** — `MIT OR Apache-2.0`, with permissive OFL/ISC font and icon assets attributed in `NOTICE`.

> **egui 0.38 ready.** egui-next targets the current root-`Ui` API: implement `eframe::App::ui`, show panels with `CentralPanel::default().show(ui, ...)`, and clone the context with `ui.ctx().clone()` for overlays.

## What's inside

| Area | What you get |
| --- | --- |
| **Tokens** | `Tokens` struct, `Density::{Compact, Default, Comfortable}`, `Tokens::dark()` / `Tokens::light()`, active tokens stored in `Context` and synced to `active_tokens()` for theme-aware text helpers. |
| **Theme & fonts** | `apply_theme`, `apply_tokens`, `install_fonts`; Inter, JetBrains Mono, and Lucide loaded as named families (`"medium"`, `"semibold"`, `"icons"`). |
| **Typography** | `Text::h1` 24 SemiBold, `h2` 18 Medium, `body` 14, `label` 13 Medium, `muted` 13, `mono` 13, `caption` 12, plus `icon()` helper; muted/mono/caption colors resolve from the active light/dark tokens. |
| **Motion** | `ease_out_cubic`, `ease_out_quint`, `ease_in_out_cubic`, `animate_bool`, `presence`, `pulse_dot`, `skeleton_block`. |
| **Layout** | `card`, `row`, `stack`, `between` (justify-between), `divider`, `spacer`, `grid_cards`, `virtual_list` (virtualized scrolling). |
| **Widgets** | `Button`, `Badge`, `InteractiveCard`, `Input`, `ProgressBar`, `LoadingOverlay`, `ToastManager`, `CommandPalette`, `SearchablePicker`, `WindowPreset::floating_hud`. |
| **Inspector** | `ThemeInspector` — debug-only live token editor (`#[cfg(debug_assertions)]`). |
| **Vibrancy (opt-in)** | `vibrancy` feature wrapping Windows Mica/Acrylic/blur and macOS `NSVisualEffectView`. |

### Widgets at a glance

| Widget | Highlights |
| --- | --- |
| `Button` | Primary, Secondary, Ghost, Destructive · `Sm` 28 / `Md` 36 / `Lg` 44 · 16px icons · leading icon · disabled · full-width · animated hover/press. |
| `Badge` | Neutral, Success, Warning, Danger, Info tones · quiet 6px tag radius · optional dot or icon. |
| `InteractiveCard` | Whole-card hover/pressed state plus `selected(true)` active surface step, passed into content via `CardState { hovered, pressed, selected, hover_t }`. |
| `Input` | 36px text field and search-bar preset · animated focus ring · clear button · 16px leading icon · vertically centered text. |
| `ProgressBar` | `Some(fraction)` determinate fill or `None` continuous indeterminate band (grow → slide → shrink, no pauses/jumps) · custom height · token track/accent. |
| `LoadingOverlay` | Dimmed modal backdrop + centered card with pulse dot, title, detail, stage, progress bar, and elapsed timer for long local jobs. |
| `ToastManager` | Bottom-right stack · Info/Success/Warning/Error · fade + slide-in · auto-dismiss · manual close. |
| `CommandPalette` | Cmd/Ctrl+K · live filtering · ArrowUp/ArrowDown/Enter/Esc · backdrop click · returns the selected action id. |
| `SearchablePicker` | Centered modal with backdrop, title/close, description, auto-focused search, grouped items with right-aligned group meta, selected highlight + check, empty state, Esc/backdrop close; returns `PickerChoice { group_id, item_id }`. |
| `WindowPreset::floating_hud` | Frameless, transparent, always-on-top, taskbar-less viewport builder + draggable glass surface that adapts to dark graphite or light frosted tokens. |

## Light and dark themes

Call `apply_theme` once to install fonts, then switch at runtime with `apply_tokens(ctx, &Tokens::light())` or `Tokens::dark()`. `apply_tokens` updates the egui visuals, text styles, and the thread-local `active_tokens()` used by `Text::muted`, `Text::mono`, and `Text::caption`, so existing widgets and labels follow the new theme. Light tokens use darker semantic colors (success, warning, danger, info) for contrast on near-white surfaces, and primary buttons keep an inverted foreground on press in both modes.

## Command palette

<p align="center">
  <img src="assets/screenshots/command-palette.png" alt="egui-next command palette" width="72%">
</p>

`CommandPalette::show(ctx, &commands)` renders a centered overlay, auto-focuses the filter input, and returns `Option<&str>` with the chosen command id — easy to wire into a plain `match` action handler.

## Searchable picker

`SearchablePicker` is a reusable grouped list dialog for choosing one item from a longer catalog (languages, models, accounts, …). Hold it in your app state, call `open()`, then render it every frame:

```rust
let groups = [PickerGroup {
    id: "id-ms",
    label: "Indonesian, Malay",
    meta: Some("~31.3 MB".to_string()),
    items: vec![
        PickerItem { id: "id", label: "Indonesian (Bahasa Indonesia)", detail: Some("id") },
        PickerItem { id: "ms", label: "Malay (Bahasa Melayu)", detail: Some("ms") },
    ],
}];
let options = PickerOptions::new("Choose recognition language")
    .description("Picking a language selects the matching model pack.")
    .search_placeholder("Search language, code, or model...");

if let Some(choice) = picker.show(ctx, &groups, Some(PickerChoice { group_id: "id-ms", item_id: "id" }), &options) {
    // choice.group_id + choice.item_id
}
```

Filtering is case-insensitive across group label/id and item label/id/detail; a query matching a group shows all its items. The search field is auto-focused, the dialog closes on Esc, backdrop click, or the close button, and the scroll area grows to `max_height` only when results need it.

## Loading overlay and progress

Use `ProgressBar::new(fraction)` for inline progress (`None` shows an animated indeterminate sweep) and `LoadingOverlay` to block the UI during a long local job:

```rust
if let Some(job) = &self.import_job {
    LoadingOverlay::new("Importing audio", &job.stage)
        .detail(&job.title)
        .fraction(job.fraction)
        .elapsed_ms(job.started_at.elapsed().as_millis() as u64)
        .show(ctx);
}
```

The overlay dims the app, centers a surface card with a live pulse dot, stage line, progress bar, and `mm:ss` elapsed timer, and keeps repainting until the job finishes.

## Installation

```toml
[dependencies]
egui-next = "0.1"
```

Working locally in a workspace:

```toml
[dependencies]
egui-next = { path = "../egui-next" }
```

`egui-next` intentionally enables no renderer feature on its `eframe` dependency; the application selects `eframe` with its own renderer (`glow`, `wgpu`, or both). The bundled showcase example uses `wgpu` via a dev-dependency.

## Quick start

```rust
use eframe::egui;
use egui_next::prelude::*;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("egui-next demo")
            .with_inner_size([960.0, 620.0]),
        ..Default::default()
    };

    eframe::run_native(
        "egui-next demo",
        options,
        Box::new(|cc| {
            apply_theme(&cc.egui_ctx, &Tokens::dark());
            Ok(Box::new(DemoApp::default()))
        }),
    )
}

#[derive(Default)]
struct DemoApp {
    palette: CommandPalette,
    toasts: ToastManager,
}

impl eframe::App for DemoApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();

        egui::CentralPanel::default().show(ui, |ui| {
            card(ui, |ui| {
                between(
                    ui,
                    |ui| {
                        ui.label(Text::h2("TinyMeet"));
                        ui.label(Text::muted("Local-first meeting notes"));
                    },
                    |ui| {
                        if Button::primary("Start Recording")
                            .icon(icons::MIC)
                            .show(ui)
                            .clicked()
                        {
                            self.toasts.success("Recording started");
                        }
                    },
                );
            });
        });

        let commands = [
            CommandItem {
                id: "rec",
                label: "Start Recording",
                shortcut: Some("Cmd+R"),
            },
        ];
        if let Some(action) = self.palette.show(&ctx, &commands) {
            self.toasts.info(format!("Action: {action}"));
        }

        self.toasts.show(&ctx);
    }
}
```

## Showcase

Run the bundled demo to see everything together:

```sh
cargo run --example showcase
```

It demonstrates the theme, typography, icons, button variants and sizes, badges, interactive session cards, live search, toasts, the command palette, the floating HUD viewport, a 600-row virtualized transcript list, presence animation, and the live Theme Inspector.

## Modules

| Module | Purpose |
| --- | --- |
| `tokens` | `Tokens`, `Density`, dark/light palettes. |
| `theme` | Font installation, `Visuals`/`Style` application, active token storage. |
| `typography` | `Text` scale helpers and icon rendering. |
| `icons` | Verified Lucide codepoint constants (from Lucide 1.98.0 `codepoints.json`). |
| `motion` | Easing, color lerp, presence, pulse dot, skeleton block. |
| `layout` | Card, row, stack, between, divider, spacer, grid, virtual list. |
| `inspector` | `ThemeInspector` (debug-only). |
| `vibrancy` | Feature-gated native OS backdrop effects. |
| `widgets` | `badge`, `button`, `card`, `command_palette`, `hud`, `input`, `toast`. |

## Native vibrancy (optional)

Enable the `vibrancy` feature to expose `egui_next::vibrancy` wrappers around Windows Mica/Acrylic/blur and macOS `NSVisualEffectView`:

```toml
egui-next = { version = "0.1", features = ["vibrancy"] }
```

```rust
use egui_next::prelude::*;

// Inside eframe::CreationContext setup, once per window:
let _ = vibrancy::apply(&cc, VibrancyEffect::Mica, Some(true));
```

## License

Dual-licensed under `MIT OR Apache-2.0`. See `LICENSE-MIT` and `LICENSE-APACHE`.

Bundled third-party assets (Inter, JetBrains Mono, Lucide) are listed in `NOTICE` with their licenses in `licenses/`.
