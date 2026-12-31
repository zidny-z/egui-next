# egui-next

A modern UI framework layer built on top of [`egui`](https://crates.io/crates/egui) and [`eframe`](https://crates.io/crates/eframe) 0.38.

`egui-next` keeps egui's lightweight immediate-mode model and GPU rendering while replacing its default "debug tool" look with a border-driven Zinc design system, smooth micro-interactions, declarative layout primitives, and ready-to-use widgets.

> Built against egui/eframe 0.38, which uses the root-`Ui` model: implement `eframe::App::ui`, show panels with `CentralPanel::default().show(ui, ...)`, and obtain the context with `ui.ctx().clone()`.

## Highlights

- **Design Token Engine** — centralized Zinc/Slate palette (dark + light), spacing scale, radii, typography scale, and density presets.
- **Modern Typography & Icons** — bundled Inter (Regular/Medium/SemiBold), JetBrains Mono, and the Lucide icon font, loaded as named font families.
- **Motion primitives** — easing helpers, hover animation wrapper, mount/unmount presence transitions, pulsing status dots, and skeleton loaders.
- **Declarative layout** — `card`, `row`, `stack`, `between`, `divider`, `spacer`, `grid_cards`, and `virtual_list`.
- **Ready widgets** — `Button` (Primary/Secondary/Ghost/Destructive), `Badge`, `InteractiveCard`, `Input` (text + search), `ToastManager`, `CommandPalette` (Cmd/Ctrl+K), and `WindowPreset::floating_hud` for always-on-top frameless overlays.
- **Live Theme Inspector** — debug-only window for tweaking theme tokens at runtime; compiled to a no-op in release builds.
- **Optional native vibrancy** — feature-gated Windows/macOS backdrop effects via `window-vibrancy`.

## Installation

```toml
[dependencies]
egui-next = "0.1"
```

While developing locally:

```toml
[dependencies]
egui-next = { path = "../egui-next" }
# Enable native OS vibrancy (Windows Mica/Acrylic, macOS NSVisualEffectView):
# egui-next = { path = "../egui-next", features = ["vibrancy"] }
```

## Quick start

```rust
use eframe::egui;
use egui_next::prelude::*;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions::default();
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
            CommandItem { id: "rec", label: "Start Recording", shortcut: Some("Cmd+R") },
        ];
        if let Some(action) = self.palette.show(&ctx, &commands) {
            self.toasts.info(format!("Action: {action}"));
        }

        self.toasts.show(&ctx);
    }
}
```

## Modules

| Module | Purpose |
| --- | --- |
| `tokens` | `Tokens` struct, `Density` presets, `Tokens::dark()` / `Tokens::light()`. |
| `theme` | `apply_theme`, `apply_tokens`, `install_fonts`, `tokens(ctx)` accessor. |
| `typography` | `Text` helpers (`h1`, `h2`, `body`, `label`, `muted`, `mono`, `caption`) and `icon`. |
| `icons` | Verified Lucide codepoint constants. |
| `motion` | Easing functions, `lerp_color`, `presence`, `pulse_dot`, `skeleton_block`. |
| `layout` | `card`, `row`, `stack`, `between`, `divider`, `spacer`, `grid_cards`, `virtual_list`. |
| `inspector` | `ThemeInspector` (debug-only live token editor). |
| `vibrancy` | Optional native backdrop helper (feature `vibrancy`). |
| `widgets::button` | `Button`, `ButtonSize`, `ButtonVariant`. |
| `widgets::badge` | `Badge`, `BadgeTone`. |
| `widgets::card` | `InteractiveCard`, `CardState`. |
| `widgets::input` | `Input` text field and search bar. |
| `widgets::toast` | `ToastManager`, `ToastKind`. |
| `widgets::command_palette` | `CommandPalette`, `CommandItem`. |
| `widgets::hud` | `WindowPreset::floating_hud`, `WindowPreset::show_hud_surface`. |

## Showcase

Run the bundled showcase application:

```sh
cargo run --example showcase
```

It demonstrates the theme, typography, icons, buttons, badges, interactive cards, search input, toasts, command palette (Ctrl/Cmd+K), floating HUD viewport, virtualized transcript list, and the live theme inspector.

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

Bundled third-party assets (fonts and icons) are listed in `NOTICE` with their licenses in `licenses/`.
