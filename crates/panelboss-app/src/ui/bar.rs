//! The window bar: a dark strip across the top that stands in for the title
//! bar. Logo and name, Home, the menus, Save / Undo / Redo, the document's
//! tab, then the buttons that are about the app rather than the panel.

use eframe::egui::{self, vec2, Rect, Sense, Ui, Vec2};

use super::{
    command_button, divider, elided, icon_button, menu_command, paint_text, tip, IconColors, BAR_H,
};
use crate::app::{Action, App, APP_NAME};
use crate::files::ExportFormat;
use crate::icons::{self, Icon};
use crate::theme;

/// Room left for the macOS traffic lights.
const TRAFFIC_LIGHTS: f32 = 76.0;
/// Space kept for the buttons at the right end.
const RIGHT_END: f32 = 120.0;

pub fn window_bar(app: &mut App, ui: &mut Ui) {
    let p = theme::of(ui);
    egui::Panel::top("window_bar")
        .exact_size(BAR_H)
        .show_separator_line(false)
        .frame(egui::Frame::new().fill(p.bar))
        .show(ui, |ui| {
            move_window(ui);
            ui.horizontal_centered(|ui| {
                ui.spacing_mut().item_spacing = vec2(3.0, 0.0);
                contents(app, ui);
            });
        });
}

/// The bar is the title bar: drag it to move the window, double-click it to
/// zoom. Only where the OS title bar is hidden (macOS).
fn move_window(ui: &mut Ui) {
    if !cfg!(target_os = "macos") {
        return;
    }
    let response = ui.interact(
        ui.max_rect(),
        ui.scope_id().with("move_window"),
        Sense::click_and_drag(),
    );
    if response.double_clicked() {
        let maximized = ui.input(|i| i.viewport().maximized.unwrap_or(false));
        ui.ctx()
            .send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));
    } else if response.drag_started_by(egui::PointerButton::Primary) {
        ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
    }
}

fn contents(app: &mut App, ui: &mut Ui) {
    let p = theme::of(ui);
    let colors = IconColors::bar(ui);

    let fullscreen = ui.input(|i| i.viewport().fullscreen.unwrap_or(false));
    ui.add_space(if cfg!(target_os = "macos") && !fullscreen {
        TRAFFIC_LIGHTS
    } else {
        10.0
    });

    let (logo, _) = ui.allocate_exact_size(Vec2::splat(18.0), Sense::hover());
    super::logo(app, ui, logo);
    ui.add_space(4.0);
    super::text(ui, APP_NAME, theme::semibold(theme::LARGE), p.bar_text);
    ui.add_space(6.0);
    let home = icon_button(ui, Icon::Home, 24.0, 15.0, colors, false);
    if tip(home, "Home: fit the whole panel in the view").clicked() {
        app.queued.push(Action::Fit);
    }
    divider(ui, 16.0, p.bar_pill);

    bar_menu(ui, "File", |ui| {
        menu_command(app, ui, Action::New, "New");
        menu_command(app, ui, Action::Open, "Open…");
        ui.separator();
        menu_command(app, ui, Action::Save, "Save");
        menu_command(app, ui, Action::SaveAs, "Save As…");
        ui.separator();
        for (format, label) in [
            (ExportFormat::Svg, "Export SVG…"),
            (ExportFormat::Dxf, "Export DXF…"),
            (ExportFormat::Stp, "Export STEP…"),
        ] {
            menu_command(app, ui, Action::Export(format), label);
        }
        if !cfg!(any(target_os = "macos", target_arch = "wasm32")) {
            ui.separator();
            menu_command(app, ui, Action::Quit, "Quit");
        }
    });
    bar_menu(ui, "Help", |ui| {
        menu_command(app, ui, Action::SearchCommands, "Search Commands");
        ui.separator();
        menu_command(app, ui, Action::About, &format!("About {APP_NAME}"));
    });
    for action in [Action::Save, Action::Undo, Action::Redo] {
        command_button(app, ui, action, 24.0, 15.0, colors);
    }
    divider(ui, 16.0, p.bar_pill);

    document_tab(app, ui);
    let add = icon_button(ui, Icon::Plus, 22.0, 13.0, colors, false);
    if tip(add, &Action::New.tip(ui.ctx())).clicked() {
        app.queued.push(Action::New);
    }

    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        ui.add_space(10.0);
        super::text(
            ui,
            concat!("v", env!("CARGO_PKG_VERSION")),
            theme::regular(theme::VERY_SMALL),
            p.bar_dim,
        );
        ui.add_space(4.0);
        let about = icon_button(ui, Icon::Help, 24.0, 15.0, colors, false);
        if tip(about, Action::About.hint()).clicked() {
            app.queued.push(Action::About);
        }
        let dark = ui.visuals().dark_mode;
        let (icon, theme, hint) = if dark {
            (Icon::Sun, egui::Theme::Light, "Switch to the light theme")
        } else {
            (Icon::Moon, egui::Theme::Dark, "Switch to the dark theme")
        };
        let switch = icon_button(ui, icon, 24.0, 15.0, colors, false);
        if tip(switch, hint).clicked() {
            app.queued.push(Action::SetTheme(Some(theme)));
        }
    });
}

/// A text menu of the bar.
fn bar_menu(ui: &mut Ui, title: &str, add: impl FnOnce(&mut Ui)) {
    let p = theme::of(ui);
    let galley =
        ui.painter()
            .layout_no_wrap(title.to_owned(), theme::regular(theme::TAB), p.bar_text);
    let (rect, response) =
        ui.allocate_exact_size(vec2(galley.size().x + 16.0, 24.0), Sense::click());
    let open = egui::Popup::is_id_open(ui.ctx(), egui::Popup::default_response_id(&response));
    if open || response.hovered() {
        ui.painter().rect_filled(rect, 6.0, p.bar_hover);
    }
    ui.painter()
        .galley(rect.center() - galley.size() / 2.0, galley, p.bar_text);
    egui::Popup::menu(&response).gap(4.0).show(|ui| {
        ui.set_min_width(200.0);
        add(ui);
    });
}

/// The document's tab: its name in bold on a lighter pill, starred while it
/// has unsaved changes, with a × that closes it and starts a new panel.
fn document_tab(app: &mut App, ui: &mut Ui) {
    let p = theme::of(ui);
    let room = (ui.available_width() - RIGHT_END - 26.0).clamp(54.0, 260.0);
    let name = app.display_name();
    let galley = elided(
        ui,
        &name,
        theme::semibold(theme::MEDIUM),
        p.bar_text,
        room - 40.0,
    );
    let size = vec2(galley.size().x + 40.0, 24.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    ui.painter().rect_filled(rect, 6.0, p.bar_pill);
    paint_text(ui, rect.shrink2(vec2(10.0, 0.0)), galley);

    let x = Rect::from_center_size(
        egui::pos2(rect.right() - 13.0, rect.center().y),
        Vec2::splat(16.0),
    );
    let x_response = ui.interact(x, response.id.with("close"), Sense::click());
    if x_response.hovered() {
        ui.painter().rect_filled(x, 4.0, p.bar_hover);
    }
    icons::paint(ui.painter(), x.shrink(3.0), Icon::Close, p.bar_text, None);
    if tip(x_response, "Close this panel and start a new one").clicked() {
        app.queued.push(Action::New);
    }

    let panel = &app.doc.panel;
    let mut hint = format!(
        "{} — {:.1} × {:.1} mm",
        panel.spec.label(),
        panel.width,
        panel.height
    );
    if let Some(path) = &app.file_path {
        hint = format!("{}\n{hint}", path.display());
    }
    tip(response, &hint);
}
