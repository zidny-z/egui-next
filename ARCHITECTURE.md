# Architecture

`egui-next` is a framework layer over `egui` / `eframe` 0.38. It does not re-implement rendering or layout; it provides a consistent design system, motion vocabulary, layout wrappers, and ready-made widgets.

## egui 0.38 model notes

- `eframe::App` implements `ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame)`.
- Panels take the root `Ui`: `CentralPanel::default().show(ui, |ui| { ... })`.
- Overlays (`Area`, `Window`, `CommandPalette`, `ToastManager`) still operate on `&egui::Context`; clone it from the root `Ui` with `ui.ctx().clone()`.
- Secondary viewports use `ctx.show_viewport_immediate(id, builder, |viewport_ui, class| { ... })` where the closure receives a `&mut Ui`.
- Widget IDs use `egui::Id::unique(...)` (or `Id::with(...)` for child IDs).

## Design principles

1. **Single source of truth for styling.** All visual decisions live in `tokens::Tokens`. Widgets read the active tokens from `egui::Context` data, so the `Live Theme Inspector` and future theme switchers update the whole UI without plumbing parameters through every call site.
2. **Border-driven elevation.** Depth is expressed with surface hierarchy (`bg_base` → `bg_surface` → `bg_elevated`), a 1px stroke, and soft corner radii instead of heavy drop shadows.
3. **View / state separation.** Apps own plain state and a small action handler; widgets return `egui::Response` or an action id (e.g. `CommandPalette::show` returns the chosen command). Rendering stays declarative.
4. **Event-driven repaint.** Animations request repaint only while active (`animate_bool_with_time`, `request_repaint_after` inside active pulse/skeleton/toast code). Static UI does not spin the render loop.
5. **Scoped IDs.** Dynamic content is wrapped with `ui.push_id` / `Id::with` so animation state, scroll offsets, and inputs never collide.

## Module map

```text
src/
├── lib.rs          # Public API + prelude
├── tokens.rs       # Color/spacing/radius/typography tokens + Density
├── theme.rs        # Font installation, Visuals/Style application, ctx token store
├── typography.rs   # Text scale helpers + icon helper
├── icons.rs        # Lucide codepoint constants (verified against lucide codepoints.json)
├── motion.rs       # Easing, color lerp, presence, PulseDot, SkeletonBlock
├── layout.rs       # card, row, stack, between, divider, spacer, grid_cards, virtual_list
├── inspector.rs    # Debug-only live token editor
├── vibrancy.rs     # Feature-gated OS vibrancy helper
└── widgets/
    ├── button.rs
    ├── badge.rs
    ├── card.rs
    ├── input.rs
    ├── toast.rs
    ├── command_palette.rs
    └── hud.rs
```

## Theme lifecycle

- `theme::apply_theme(ctx, &Tokens::dark())` installs fonts, applies `Visuals`/`Style`, and stores the tokens in `ctx.data`.
- `theme::apply_tokens(ctx, &tokens)` applies only `Visuals`/`Style` and updates the stored tokens (fonts are not reinstalled). The inspector uses this path for live edits.
- `theme::tokens(ctx)` returns the active tokens (falling back to `Tokens::dark()`).

## Assets

Fonts and the Lucide icon font are embedded with `include_bytes!` from `assets/fonts/`.

- `Inter-Regular.ttf`, `Inter-Medium.ttf`, `Inter-SemiBold.ttf` → proportional UI text and named families `"medium"` / `"semibold"`.
- `JetBrainsMono-Regular.ttf`, `JetBrainsMono-Medium.ttf` → monospace text.
- `lucide.ttf` → named family `"icons"`; `icons.rs` constants come from Lucide's official `codepoints.json`.

Licenses for all bundled assets live in `licenses/` and are attributed in `NOTICE`.

## Motion model

- `animate_bool_with_time` drives hover/focus transitions.
- `presence` returns `Option<f32>`: `Some(t)` while opening, open, or closing, and `None` once the close transition finishes.
- `pulse_dot` and `skeleton_block` compute their phase from `ctx.input(|i| i.time)` and request repaint at ~60 FPS only while visible.

## Widget conventions

- Fluent builder APIs: construct with a variant constructor, chain options, finish with `.show(ui)`.
- Widgets interact with `ui.allocate_exact_size` + custom painter for precise visuals (buttons, pulse dot), or with `Frame`/`TextEdit` for container and input widgets.
- `InteractiveCard` reports hover/pressed state to its content closure via `CardState { hovered, pressed, hover_t }`, smoothing border and fill colors.
- `WindowPreset::floating_hud` returns a frameless, transparent, always-on-top, non-resizable, taskbar-less `ViewportBuilder`; `show_hud_surface` draws the dark glass surface and starts a viewport drag when the surface is dragged.
