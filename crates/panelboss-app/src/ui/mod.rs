//! The window's chrome.
//!
//! One window: a dark bar across the top, and under it the panel being
//! designed, edge to edge. Everything else (ribbon, browser, properties,
//! bottom bar, small toolbars) floats over it as cards.

mod bar;
mod panels;
mod properties;
mod ribbon;

pub use bar::window_bar;

use std::sync::Arc;

use eframe::egui::{
    self, vec2, Color32, Galley, Id, Margin, Order, Rect, Response, Sense, Stroke, Ui, Vec2,
};

use crate::app::{Action, App, APP_NAME};
use crate::icons::{self, Icon};
use crate::theme;

/// Height of the window bar.
pub const BAR_H: f32 = 34.0;
/// Space between cards, and between a card and the window's edge.
pub const GAP: f32 = 6.0;
pub const RIBBON_H: f32 = 118.0;
pub const PANEL_W: f32 = 250.0;
pub const BOTTOM_H: f32 = 42.0;
pub const TOOLBAR_H: f32 = 34.0;
/// What the cards cover at the top and bottom of the view.
pub const VIEW_INSET_TOP: f32 = GAP + RIBBON_H + GAP;
pub const VIEW_INSET_BOTTOM: f32 = GAP + BOTTOM_H + GAP + TOOLBAR_H + GAP;

/// State of the chrome: which panels are open, and where.
pub struct Chrome {
    pub logo: Option<egui::TextureHandle>,
    pub show_browser: bool,
    pub browser_collapsed: bool,
    /// Where the browser was dragged to, from its home under the ribbon.
    pub browser_offset: Vec2,
    pub show_properties: bool,
    pub properties_collapsed: bool,
    pub properties_offset: Vec2,
    /// Height of the properties panel's content, as of the last frame.
    pub properties_height: f32,
    pub tree_root_open: bool,
    pub tree_guides_open: bool,
    pub tree_features_open: bool,
    pub ribbon_tab: usize,
    pub search: String,
    pub search_open: bool,
    pub search_selected: usize,
    pub focus_search: bool,
    /// Field and result list of the command search, as of the last frame.
    pub search_rects: [Rect; 2],
    pub show_about: bool,
}

impl Default for Chrome {
    fn default() -> Self {
        Chrome {
            logo: None,
            show_browser: true,
            browser_collapsed: false,
            browser_offset: Vec2::ZERO,
            show_properties: true,
            properties_collapsed: false,
            properties_offset: Vec2::ZERO,
            properties_height: 0.0,
            tree_root_open: true,
            tree_guides_open: false,
            tree_features_open: true,
            ribbon_tab: 0,
            search: String::new(),
            search_open: false,
            search_selected: 0,
            focus_search: false,
            search_rects: [Rect::NOTHING; 2],
            show_about: false,
        }
    }
}

impl Chrome {
    /// The browser build has no PNG decoder; it draws a line icon instead.
    #[cfg(target_arch = "wasm32")]
    pub fn load_logo(&mut self, _ctx: &egui::Context) {}

    /// Decode the app icon for the window bar and the About dialog.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn load_logo(&mut self, ctx: &egui::Context) {
        let Ok(image) = eframe::icon_data::from_png_bytes(crate::ICON_PNG) else {
            return;
        };
        let image = egui::ColorImage::from_rgba_unmultiplied(
            [image.width as usize, image.height as usize],
            &image.rgba,
        );
        let options = egui::TextureOptions {
            mipmap_mode: Some(egui::TextureFilter::Linear),
            ..egui::TextureOptions::LINEAR
        };
        self.logo = Some(ctx.load_texture("logo", image, options));
    }

    /// Show both panels, unfolded, where they start.
    pub fn reset_panels(&mut self) {
        self.show_browser = true;
        self.browser_collapsed = false;
        self.browser_offset = Vec2::ZERO;
        self.show_properties = true;
        self.properties_collapsed = false;
        self.properties_offset = Vec2::ZERO;
    }
}

/// The part of the view the cards leave free, with the panels at home.
pub fn free_band(view: Rect, chrome: &Chrome) -> Rect {
    let side = |shown: bool| {
        if shown {
            GAP + PANEL_W + GAP
        } else {
            GAP
        }
    };
    Rect::from_min_max(
        view.min + vec2(side(chrome.show_browser), VIEW_INSET_TOP),
        view.max - vec2(side(chrome.show_properties), VIEW_INSET_BOTTOM),
    )
}

fn dark(ctx: &egui::Context) -> bool {
    ctx.global_style().visuals.dark_mode
}

/// A small dark pill with white text.
pub fn tip(response: Response, text: &str) -> Response {
    if text.is_empty() {
        return response;
    }
    let mut tooltip = egui::Tooltip::for_enabled(&response);
    tooltip.popup = tooltip
        .popup
        .frame(theme::pill_frame(dark(&response.ctx)))
        .gap(6.0);
    tooltip.show(|ui| {
        ui.add(
            egui::Label::new(
                egui::RichText::new(text)
                    .font(theme::regular(theme::MEDIUM))
                    .color(Color32::WHITE),
            )
            .wrap_mode(egui::TextWrapMode::Extend),
        );
    });
    response
}

/// One line of text, cut with an ellipsis when wider than `max_width`.
pub fn elided(
    ui: &Ui,
    text: &str,
    font: egui::FontId,
    color: Color32,
    max_width: f32,
) -> Arc<Galley> {
    let mut job = egui::text::LayoutJob::simple_singleline(text.to_owned(), font, color);
    job.wrap = egui::text::TextWrapping::truncate_at_width(max_width.max(8.0));
    ui.painter().layout_job(job)
}

/// Paint text on one line, left-aligned and vertically centred in `rect`.
pub fn paint_text(ui: &Ui, rect: Rect, galley: Arc<Galley>) {
    let pos = egui::pos2(rect.left(), rect.center().y - galley.size().y / 2.0);
    ui.painter().galley(pos, galley, Color32::PLACEHOLDER);
}

/// A piece of text as a widget of its own.
pub fn text(ui: &mut Ui, text: &str, font: egui::FontId, color: Color32) -> Response {
    let galley = ui.painter().layout_no_wrap(text.to_owned(), font, color);
    let (rect, response) = ui.allocate_exact_size(galley.size(), Sense::hover());
    ui.painter().galley(rect.min, galley, color);
    response
}

/// Colours of an icon button.
#[derive(Clone, Copy)]
pub struct IconColors {
    pub icon: Color32,
    pub hover: Color32,
    /// Fill when the button is a switch that is on.
    pub on: Color32,
}

impl IconColors {
    /// For buttons on a card.
    pub fn card(ui: &Ui) -> IconColors {
        let p = theme::of(ui);
        IconColors {
            icon: p.text,
            hover: p.hover,
            on: p.accent_soft,
        }
    }

    /// For buttons on the window bar.
    pub fn bar(ui: &Ui) -> IconColors {
        let p = theme::of(ui);
        IconColors {
            icon: p.bar_text,
            hover: p.bar_hover,
            on: p.bar_pill,
        }
    }
}

/// A square button showing a line icon, framed only when hovered.
pub fn icon_button(
    ui: &mut Ui,
    icon: Icon,
    side: f32,
    glyph: f32,
    colors: IconColors,
    on: bool,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(side), Sense::click());
    if ui.is_rect_visible(rect) {
        let enabled = ui.is_enabled();
        if on {
            ui.painter().rect_filled(rect, 6.0, colors.on);
        } else if enabled && response.hovered() {
            ui.painter().rect_filled(rect, 6.0, colors.hover);
        }
        let color = if enabled {
            colors.icon
        } else {
            colors.icon.gamma_multiply(0.4)
        };
        icons::paint(
            ui.painter(),
            Rect::from_center_size(rect.center(), Vec2::splat(glyph)),
            icon,
            color,
            None,
        );
    }
    response
}

/// An icon button that runs a command: greyed out when it cannot run, lit
/// when it is a switch that is on, with the command's hint as its tooltip.
pub fn command_button(
    app: &mut App,
    ui: &mut Ui,
    action: Action,
    side: f32,
    glyph: f32,
    colors: IconColors,
) {
    let enabled = app.enabled(action);
    let on = app.checked(action);
    let response = ui
        .add_enabled_ui(enabled, |ui| {
            icon_button(ui, action.icon(), side, glyph, colors, on)
        })
        .inner;
    if tip(response, &action.tip(ui.ctx())).clicked() && enabled {
        app.queued.push(action);
    }
}

/// The heading of a dialog: bold, at the size of a title.
pub fn dialog_heading(ui: &mut Ui, text: &str) {
    let p = theme::of(ui);
    ui.add(
        egui::Label::new(
            egui::RichText::new(text)
                .font(theme::bold(theme::LARGE))
                .color(p.text),
        )
        .wrap(),
    );
    ui.add_space(2.0);
}

/// Secondary text in a dialog or a panel: small and dimmed.
pub fn note(ui: &mut Ui, text: &str) {
    let p = theme::of(ui);
    ui.add(
        egui::Label::new(
            egui::RichText::new(text)
                .font(theme::regular(theme::SMALL))
                .color(p.weak),
        )
        .wrap(),
    );
}

/// A dialog's main button, wide enough to hit whatever its label.
pub fn dialog_button(ui: &mut Ui, label: &str) -> Response {
    ui.add(egui::Button::new(label).min_size(vec2(68.0, 0.0)))
}

/// Colour of a check result on a card, in the theme `ui` is drawn in.
pub fn severity_ink(ui: &Ui, severity: panelboss_core::checks::Severity) -> Color32 {
    use panelboss_core::checks::Severity;
    let p = theme::of(ui);
    match severity {
        Severity::Error => p.error,
        Severity::Warning => p.warn,
        Severity::Info => p.weak,
    }
}

/// A thin vertical line between groups of controls.
pub fn divider(ui: &mut Ui, height: f32, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(vec2(9.0, height), Sense::hover());
    ui.painter().line_segment(
        [rect.center_top(), rect.center_bottom()],
        Stroke::new(1.0, color),
    );
}

/// A command as a row of a menu, with its shortcut when it has one.
pub fn menu_command(app: &mut App, ui: &mut Ui, action: Action, label: &str) {
    let mut button =
        egui::Button::new(egui::RichText::new(label).font(theme::regular(theme::MEDIUM)))
            .selected(app.checked(action));
    if let Some(key) = action.key(ui.ctx()) {
        button = button.shortcut_text(key);
    }
    if ui.add_enabled(app.enabled(action), button).clicked() {
        ui.close();
        app.queued.push(action);
    }
}

/// A floating card at a fixed place. With `height` unset the card is as
/// tall as what it holds.
pub fn card(
    ctx: &egui::Context,
    id: &str,
    pos: egui::Pos2,
    width: f32,
    height: Option<f32>,
    add: impl FnOnce(&mut Ui),
) -> Rect {
    egui::Area::new(Id::unique(id))
        .order(Order::Middle)
        .fixed_pos(pos)
        .constrain(false)
        .show(ctx, |ui| {
            theme::card_frame(dark(ctx))
                .inner_margin(Margin::ZERO)
                .show(ui, |ui| {
                    // The frame's hairline is outside its content.
                    ui.set_width(width - 2.0);
                    if let Some(height) = height {
                        ui.set_height(height - 2.0);
                    }
                    ui.spacing_mut().item_spacing = Vec2::ZERO;
                    add(ui);
                });
        })
        .response
        .rect
}

/// The floating cards over the view.
pub fn cards(app: &mut App, ctx: &egui::Context) {
    let view = app.view_rect;
    if !view.is_positive() {
        return;
    }
    ribbon::show(app, ctx, view);
    panels::browser(app, ctx, view);
    properties::show(app, ctx, view);
    panels::bottom_bar(app, ctx, view);
    panels::view_toolbar(app, ctx, view);
    panels::orientation(app, ctx, view);
}

/// Paint the logo in `rect`.
pub fn logo(app: &App, ui: &Ui, rect: Rect) {
    if let Some(texture) = &app.chrome.logo {
        let uv = Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
        ui.painter().image(texture.id(), rect, uv, Color32::WHITE);
    } else {
        let p = theme::of(ui);
        icons::paint(
            ui.painter(),
            rect,
            Icon::Panel,
            p.accent,
            Some(p.accent_tone),
        );
    }
}

/// The About dialog: what this is, its version and its licence.
pub fn about_dialog(app: &mut App, ctx: &egui::Context) {
    if !app.chrome.show_about {
        return;
    }
    let modal = egui::Modal::new(Id::unique("about_dialog")).show(ctx, |ui| {
        let p = theme::of(ui);
        ui.set_width(300.0);
        ui.vertical_centered(|ui| {
            ui.add_space(4.0);
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(64.0), Sense::hover());
            logo(app, ui, rect);
            ui.add_space(6.0);
            dialog_heading(ui, APP_NAME);
            ui.label(
                egui::RichText::new(concat!("Version ", env!("CARGO_PKG_VERSION")))
                    .font(theme::regular(theme::SMALL))
                    .color(p.weak),
            );
            ui.add_space(8.0);
            ui.label("Front panels for Eurorack modules and 19\" rack equipment.");
            ui.add_space(8.0);
            ui.label(
                egui::RichText::new(
                    "Copyright © 2026 Olivier Lafont.\nReleased under the GNU GPL, version 3 or later.",
                )
                .font(theme::regular(theme::SMALL))
                .color(p.weak),
            );
            ui.add_space(10.0);
            dialog_button(ui, "Close").clicked()
        })
        .inner
    });
    if modal.inner || modal.should_close() {
        app.chrome.show_about = false;
    }
}
