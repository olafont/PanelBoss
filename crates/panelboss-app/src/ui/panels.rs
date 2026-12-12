//! The cards around the view: the browser at the left, the bar along the
//! bottom, the view toolbar above it and the orientation widget.

use eframe::egui::{
    self, pos2, vec2, Align, Color32, Id, Layout, Order, Rect, Sense, Stroke, Ui, Vec2,
};
use panelboss_core::checks::{worst_by_feature, Severity};
use panelboss_core::{Feature, GaugeShape};

use super::{
    card, command_button, divider, elided, icon_button, menu_command, paint_text, severity_ink,
    tip, IconColors, BOTTOM_H, GAP, PANEL_W, TOOLBAR_H, VIEW_INSET_TOP,
};
use crate::app::{Action, App, Guide, Tool};
use crate::icons::{self, Icon};
use crate::theme;

pub const HEADER_H: f32 = 32.0;
const ROW_H: f32 = 26.0;

/// The header of a panel: a grip, the title in bold, then the panel's own
/// buttons at the right. Returns the grip's response.
pub fn panel_header(
    ui: &mut Ui,
    title: &str,
    height: f32,
    movable: bool,
    buttons: impl FnOnce(&mut Ui),
) -> egui::Response {
    let p = theme::of(ui);
    let mut grip = None;
    ui.allocate_ui_with_layout(
        vec2(ui.available_width(), height),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.set_height(height);
            ui.add_space(5.0);
            let sense = if movable {
                Sense::drag()
            } else {
                Sense::hover()
            };
            let (rect, response) = ui.allocate_exact_size(vec2(18.0, 22.0), sense);
            let color = if movable && (response.hovered() || response.dragged()) {
                p.text
            } else {
                p.weak
            };
            icons::paint(
                ui.painter(),
                rect.shrink2(vec2(2.0, 4.0)),
                Icon::Grip,
                color,
                None,
            );
            grip = Some(response);
            ui.add_space(3.0);
            super::text(ui, title, theme::semibold(theme::LARGE), p.text);
            buttons(ui);
        },
    );
    grip.expect("the header was laid out")
}

/// Move a panel by its grip, and show the hand cursor over it.
pub fn drag_by(grip: &egui::Response, offset: &mut Vec2, ui: &Ui) {
    if grip.dragged() {
        *offset += grip.drag_delta();
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
    } else if grip.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
    }
}

/// The `…` and fold buttons at the right of a movable panel's header.
/// `options` fills the `…` menu; returns true when fold was clicked.
pub fn header_buttons(
    ui: &mut Ui,
    what: &str,
    collapsed: bool,
    options: impl FnOnce(&mut Ui),
) -> bool {
    let colors = IconColors::card(ui);
    let mut folded = false;
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        ui.add_space(5.0);
        let icon = if collapsed {
            Icon::ChevronDown
        } else {
            Icon::ChevronUp
        };
        let fold = icon_button(ui, icon, 22.0, 14.0, colors, false);
        let hint = if collapsed {
            format!("Expand the {what}")
        } else {
            format!("Collapse the {what} to its header")
        };
        folded = tip(fold, &hint).clicked();
        let more = icon_button(ui, Icon::Dots, 22.0, 14.0, colors, false);
        egui::Popup::menu(&more).show(|ui| {
            ui.set_min_width(160.0);
            options(ui);
        });
        tip(more, "Options");
    });
    folded
}

/// The browser: a tree of the panel's guides and features.
pub fn browser(app: &mut App, ctx: &egui::Context, view: Rect) {
    if !app.chrome.show_browser {
        return;
    }
    let home = pos2(view.left() + GAP, view.top() + VIEW_INSET_TOP);
    let floor = view.bottom() - (GAP + BOTTOM_H + GAP);
    // Keep the panel inside the view, under the ribbon.
    let reach = vec2(
        (view.right() - GAP - PANEL_W - home.x).max(0.0),
        (floor - HEADER_H - 2.0 - home.y).max(0.0),
    );
    app.chrome.browser_offset = app.chrome.browser_offset.clamp(Vec2::ZERO, reach);
    let pos = home + app.chrome.browser_offset;
    let tree_room = (floor - pos.y - HEADER_H - 10.0).max(ROW_H);

    card(ctx, "browser", pos, PANEL_W, None, |ui| {
        let collapsed = app.chrome.browser_collapsed;
        let mut folded = false;
        let grip = panel_header(ui, "Browser", HEADER_H, true, |ui| {
            folded = header_buttons(ui, "browser", collapsed, |ui| {
                for guide in Guide::ALL {
                    let action = Action::ToggleGuide(guide);
                    menu_command(app, ui, action, action.name());
                }
                ui.separator();
                menu_command(app, ui, Action::ResetPanels, "Reset Position");
                menu_command(app, ui, Action::ToggleBrowser, "Hide Browser");
            });
        });
        if folded {
            app.chrome.browser_collapsed = !collapsed;
        }
        drag_by(&grip, &mut app.chrome.browser_offset, ui);
        if !app.chrome.browser_collapsed {
            tree(app, ui, tree_room);
            ui.add_space(5.0);
        }
    });
}

#[derive(Clone, Copy)]
enum Row {
    Root,
    GuidesFolder,
    Guide(Guide),
    FeaturesFolder,
    Feature(usize),
    /// "No features yet", under an empty Features folder.
    Empty,
}

fn mm(value: f64) -> String {
    let text = format!("{value:.2}");
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

/// What a feature is called in the browser, and its icon.
fn describe(feature: &Feature) -> (Icon, String) {
    match feature {
        Feature::RoundHole(h) => (Icon::RoundHole, format!("Hole Ø{}", mm(h.diameter))),
        Feature::MountingHole(h) => (
            Icon::MountingHole,
            format!("Mounting hole Ø{}", mm(h.diameter)),
        ),
        Feature::MountingSlot(s) => (
            Icon::MountingSlot,
            format!("Mounting slot {} × {}", mm(s.width), mm(s.height)),
        ),
        Feature::RectCutout(r) => (
            Icon::RectCutout,
            format!("Cutout {} × {}", mm(r.width), mm(r.height)),
        ),
        Feature::TextLabel(t) => (Icon::Text, format!("“{}”", t.text)),
        Feature::Gauge(g) => (
            Icon::Gauge,
            if g.config.shape == GaugeShape::Round {
                "Round gauge".to_owned()
            } else {
                "Linear gauge".to_owned()
            },
        ),
    }
}

fn tree(app: &mut App, ui: &mut Ui, room: f32) {
    let chrome = &app.chrome;
    let mut rows = vec![Row::Root];
    if chrome.tree_root_open {
        rows.push(Row::GuidesFolder);
        if chrome.tree_guides_open {
            rows.extend(Guide::ALL.map(Row::Guide));
        }
        rows.push(Row::FeaturesFolder);
        if chrome.tree_features_open {
            let count = app.doc.panel.features.len();
            if count == 0 {
                rows.push(Row::Empty);
            } else {
                rows.extend((0..count).map(Row::Feature));
            }
        }
    }
    // Owned, so the rows below are free to change the app.
    let flagged: std::collections::HashMap<String, Severity> = worst_by_feature(&app.issues)
        .into_iter()
        .map(|(id, severity)| (id.to_owned(), severity))
        .collect();
    let p = theme::of(ui);

    // The panel is as tall as its rows, up to the room there is. The height
    // is set outright: left to shrink-to-fit, it would grow a frame at a time.
    let height = (rows.len() as f32 * ROW_H).min(room);
    egui::ScrollArea::vertical()
        .max_height(height)
        .min_scrolled_height(height)
        .auto_shrink([false, false])
        .show_rows(ui, ROW_H, rows.len(), |ui, range| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            for row in &rows[range] {
                match *row {
                    Row::Root => {
                        let open = app.chrome.tree_root_open;
                        let name = app.display_name();
                        let out = tree_row(
                            ui,
                            TreeRow {
                                open: Some(open),
                                icon: Icon::Document,
                                label: &name,
                                bold: true,
                                active: true,
                                ..TreeRow::default()
                            },
                        );
                        if out.row {
                            app.chrome.tree_root_open = !open;
                        }
                    }
                    Row::GuidesFolder => {
                        let open = app.chrome.tree_guides_open;
                        let any = Guide::ALL.iter().any(|g| app.guides.shown(*g));
                        let out = tree_row(
                            ui,
                            TreeRow {
                                depth: 1,
                                open: Some(open),
                                icon: Icon::Folder,
                                label: "Guides",
                                eye: Some(any),
                                ..TreeRow::default()
                            },
                        );
                        if out.eye {
                            // Hide them all, or show them all.
                            for guide in Guide::ALL {
                                if app.guides.shown(guide) == any {
                                    app.guides.toggle(guide);
                                }
                            }
                        } else if out.row {
                            app.chrome.tree_guides_open = !open;
                        }
                    }
                    Row::Guide(guide) => {
                        let action = Action::ToggleGuide(guide);
                        let out = tree_row(
                            ui,
                            TreeRow {
                                depth: 2,
                                icon: action.icon(),
                                label: action.name(),
                                eye: Some(app.guides.shown(guide)),
                                ..TreeRow::default()
                            },
                        );
                        if out.eye || out.row {
                            app.guides.toggle(guide);
                        }
                    }
                    Row::FeaturesFolder => {
                        let open = app.chrome.tree_features_open;
                        let out = tree_row(
                            ui,
                            TreeRow {
                                depth: 1,
                                open: Some(open),
                                icon: Icon::Folder,
                                label: "Features",
                                count: Some(app.doc.panel.features.len()),
                                ..TreeRow::default()
                            },
                        );
                        if out.row {
                            app.chrome.tree_features_open = !open;
                        }
                    }
                    Row::Empty => {
                        let (rect, _) = ui
                            .allocate_exact_size(vec2(ui.available_width(), ROW_H), Sense::hover());
                        ui.painter().text(
                            pos2(rect.left() + 52.0, rect.center().y),
                            egui::Align2::LEFT_CENTER,
                            "Nothing placed yet",
                            theme::regular(theme::MEDIUM),
                            p.weak,
                        );
                    }
                    Row::Feature(index) => {
                        let Some(feature) = app.doc.panel.features.get(index) else {
                            continue;
                        };
                        let id = feature.id().to_owned();
                        let (icon, label) = describe(feature);
                        let (x, y) = feature.position();
                        let badge = flagged
                            .get(id.as_str())
                            .filter(|s| **s != Severity::Info)
                            .map(|s| severity_ink(ui, *s));
                        let out = tree_row(
                            ui,
                            TreeRow {
                                depth: 2,
                                icon,
                                label: &label,
                                selected: app.doc.selected_id.as_deref() == Some(id.as_str()),
                                badge,
                                ..TreeRow::default()
                            },
                        );
                        if out.row {
                            app.doc.selected_id = Some(id);
                            app.tool = Tool::Select;
                        }
                        tip(out.response, &format!("At X {} mm, Y {} mm", mm(x), mm(y)));
                    }
                }
            }
        });
}

struct TreeRow<'a> {
    depth: usize,
    /// Whether the row is unfolded; `None` when it has no children.
    open: Option<bool>,
    icon: Icon,
    label: &'a str,
    bold: bool,
    /// Marks the active document.
    active: bool,
    selected: bool,
    count: Option<usize>,
    /// Whether what the row stands for is shown; `None` for rows that
    /// cannot be hidden.
    eye: Option<bool>,
    /// A dot at the right: the feature fails a check.
    badge: Option<Color32>,
}

impl Default for TreeRow<'_> {
    fn default() -> Self {
        TreeRow {
            depth: 0,
            open: None,
            icon: Icon::Document,
            label: "",
            bold: false,
            active: false,
            selected: false,
            count: None,
            eye: None,
            badge: None,
        }
    }
}

struct RowOutcome {
    row: bool,
    eye: bool,
    response: egui::Response,
}

fn tree_row(ui: &mut Ui, row: TreeRow<'_>) -> RowOutcome {
    let p = theme::of(ui);
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), ROW_H), Sense::click());
    let eye_rect = Rect::from_center_size(
        pos2(rect.right() - 18.0, rect.center().y),
        Vec2::splat(20.0),
    );
    let eye = row
        .eye
        .map(|_| ui.interact(eye_rect, response.id.with("eye"), Sense::click()));
    let eye_hovered = eye.as_ref().is_some_and(|e| e.hovered());
    let highlight = rect.shrink2(vec2(4.0, 1.0));
    if row.selected {
        ui.painter().rect_filled(highlight, 5.0, p.accent_soft);
    } else if response.hovered() || eye_hovered {
        ui.painter().rect_filled(highlight, 5.0, p.hover);
    }

    let mut x = rect.left() + 8.0 + row.depth as f32 * 14.0;
    let y = rect.center().y;
    if let Some(open) = row.open {
        let chevron = if open {
            Icon::ChevronDown
        } else {
            Icon::ChevronRight
        };
        icons::paint(
            ui.painter(),
            Rect::from_center_size(pos2(x + 6.0, y), Vec2::splat(12.0)),
            chevron,
            p.weak,
            None,
        );
    }
    x += 16.0;
    icons::paint(
        ui.painter(),
        Rect::from_center_size(pos2(x + 8.0, y), Vec2::splat(15.0)),
        row.icon,
        // Chrome icons are one colour; two tones are for the ribbon's tools.
        if row.eye == Some(false) {
            p.weak
        } else {
            p.text
        },
        None,
    );
    x += 22.0;

    let shown = row.eye.unwrap_or(true);
    let ink = if shown { p.text } else { p.weak };
    let font = if row.bold {
        theme::semibold(theme::MEDIUM)
    } else {
        theme::regular(theme::MEDIUM)
    };
    let label = elided(ui, row.label, font, ink, eye_rect.left() - 22.0 - x);
    let label_w = label.size().x;
    paint_text(ui, Rect::from_min_max(pos2(x, rect.top()), rect.max), label);
    x += label_w + 7.0;
    if row.active {
        // The active document's marker.
        ui.painter().circle_filled(pos2(x + 3.0, y), 3.0, p.accent);
        ui.painter()
            .circle_stroke(pos2(x + 3.0, y), 5.5, Stroke::new(1.0, p.accent_tone));
    }
    if let Some(count) = row.count {
        ui.painter().text(
            pos2(x, y),
            egui::Align2::LEFT_CENTER,
            count.to_string(),
            theme::regular(theme::SMALL),
            p.weak,
        );
    }
    if let Some(color) = row.badge {
        ui.painter().circle_filled(eye_rect.center(), 3.5, color);
    }

    let mut eye_clicked = false;
    if let (Some(shown), Some(eye)) = (row.eye, eye) {
        let (icon, color) = if shown {
            (Icon::Eye, if eye.hovered() { p.text } else { p.weak })
        } else {
            (Icon::EyeOff, p.weak.gamma_multiply(0.7))
        };
        icons::paint(ui.painter(), eye_rect.shrink(2.5), icon, color, None);
        eye_clicked = tip(eye, if shown { "Hide" } else { "Show" }).clicked();
    }
    RowOutcome {
        row: response.clicked(),
        eye: eye_clicked,
        response,
    }
}

/// The bar along the bottom: the design-rule checks, and where the pointer is.
pub fn bottom_bar(app: &mut App, ctx: &egui::Context, view: Rect) {
    let pos = pos2(view.left() + GAP, view.bottom() - GAP - BOTTOM_H);
    let width = (view.width() - 2.0 * GAP).max(120.0);
    card(ctx, "bottom_bar", pos, width, Some(BOTTOM_H), |ui| {
        let p = theme::of(ui);
        let colors = IconColors::card(ui);
        panel_header(ui, "Checks", BOTTOM_H - 2.0, false, |ui| {
            ui.spacing_mut().item_spacing = vec2(8.0, 0.0);
            ui.add_space(4.0);
            divider(ui, 18.0, p.border);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_space(6.0);
                let more = icon_button(ui, Icon::Dots, 22.0, 14.0, colors, false);
                egui::Popup::menu(&more).show(|ui| {
                    ui.set_min_width(170.0);
                    menu_command(app, ui, Action::CheckMounting, "Check Mounting…");
                    let marks = Action::ToggleGuide(Guide::Markers);
                    menu_command(app, ui, marks, "Show Check Marks");
                });
                tip(more, "Check options");
                divider(ui, 18.0, p.border);
                let coordinates = match app.canvas.cursor_mm.filter(|_| app.canvas.hovered) {
                    Some((x, y)) => format!("X {x:7.2}   Y {y:7.2} mm"),
                    None => "X      —   Y      — mm".to_owned(),
                };
                super::text(ui, &coordinates, theme::mono(theme::MEDIUM), p.text);
                divider(ui, 18.0, p.border);
                let panel = &app.doc.panel;
                let size = format!(
                    "{} · {} × {} mm",
                    panel.spec.label(),
                    mm(panel.width),
                    mm(panel.height)
                );
                super::text(ui, &size, theme::regular(theme::SMALL), p.weak);
                ui.add_space(4.0);
                // What is left, between the title and the panel's size.
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    ui.set_clip_rect(ui.max_rect().intersect(ui.clip_rect()));
                    checks(app, ui);
                });
            });
        });
    });
}

/// Counts by severity, then the most serious message. Clicking opens the
/// whole list; clicking a line there selects the feature it is about.
fn checks(app: &mut App, ui: &mut Ui) {
    let p = theme::of(ui);
    let count = |severity: Severity| app.issues.iter().filter(|i| i.severity == severity).count();
    let (errors, warnings) = (count(Severity::Error), count(Severity::Warning));
    if app.issues.is_empty() {
        let (dot, _) = ui.allocate_exact_size(vec2(10.0, 16.0), Sense::hover());
        ui.painter().circle_filled(dot.center(), 3.5, p.ok);
        super::text(ui, "No issues found", theme::regular(theme::MEDIUM), p.text);
        return;
    }

    // The most serious issue first.
    let rank = |s: Severity| match s {
        Severity::Error => 0,
        Severity::Warning => 1,
        Severity::Info => 2,
    };
    let Some(top) = app.issues.iter().min_by_key(|i| rank(i.severity)) else {
        return;
    };
    let mut summary = Vec::new();
    if errors > 0 {
        summary.push(format!(
            "{errors} error{}",
            if errors == 1 { "" } else { "s" }
        ));
    }
    if warnings > 0 {
        summary.push(format!(
            "{warnings} warning{}",
            if warnings == 1 { "" } else { "s" }
        ));
    }
    let summary = summary.join(", ");
    let ink = if top.severity == Severity::Info {
        p.weak
    } else {
        p.text
    };

    let room = ui.available_width() - 8.0;
    let lead = if summary.is_empty() {
        None
    } else {
        Some(
            ui.painter()
                .layout_no_wrap(summary, theme::medium(theme::MEDIUM), p.text),
        )
    };
    let lead_w = lead.as_ref().map_or(0.0, |g| g.size().x + 10.0);
    let message = elided(
        ui,
        &top.message,
        theme::regular(theme::MEDIUM),
        ink,
        room - 34.0 - lead_w,
    );
    let width = (14.0 + lead_w + message.size().x + 20.0).min(room.max(40.0));
    let (rect, response) = ui.allocate_exact_size(vec2(width, 24.0), Sense::click());
    let open = egui::Popup::is_id_open(ui.ctx(), egui::Popup::default_response_id(&response));
    if open || response.hovered() {
        ui.painter().rect_filled(rect, 6.0, p.hover);
    }
    let y = rect.center().y;
    let mut x = rect.left() + 7.0;
    ui.painter()
        .circle_filled(pos2(x, y), 3.5, severity_ink(ui, top.severity));
    x += 9.0;
    if let Some(lead) = lead {
        let w = lead.size().x;
        paint_text(ui, Rect::from_min_max(pos2(x, rect.top()), rect.max), lead);
        x += w + 10.0;
    }
    let message_w = message.size().x;
    paint_text(
        ui,
        Rect::from_min_max(pos2(x, rect.top()), rect.max),
        message,
    );
    icons::paint(
        ui.painter(),
        Rect::from_center_size(pos2(x + message_w + 9.0, y), Vec2::splat(10.0)),
        Icon::ChevronUp,
        p.weak,
        None,
    );

    let mut select = None;
    egui::Popup::menu(&response).gap(8.0).show(|ui| {
        ui.set_width(380.0);
        egui::ScrollArea::vertical()
            .max_height(300.0)
            .show(ui, |ui| {
                for (index, issue) in app.issues.iter().enumerate() {
                    let selectable = !issue.features.is_empty();
                    let row = ui
                        .horizontal_top(|ui| {
                            let (dot, _) = ui.allocate_exact_size(vec2(10.0, 16.0), Sense::hover());
                            ui.painter().circle_filled(
                                dot.center(),
                                3.5,
                                severity_ink(ui, issue.severity),
                            );
                            let text = egui::RichText::new(&issue.message)
                                .font(theme::regular(theme::MEDIUM))
                                .color(if issue.severity == Severity::Info {
                                    p.weak
                                } else {
                                    p.text
                                });
                            let sense = if selectable {
                                Sense::click()
                            } else {
                                Sense::hover()
                            };
                            ui.add(egui::Label::new(text).wrap().sense(sense))
                        })
                        .inner;
                    if selectable
                        && row
                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                            .clicked()
                    {
                        select = Some(index);
                    }
                }
            });
    });
    tip(response, "Show every check");
    if let Some(index) = select {
        app.queued.push(Action::SelectIssue(index));
    }
}

/// The small toolbar for the view, centred above the bottom bar.
pub fn view_toolbar(app: &mut App, ctx: &egui::Context, view: Rect) {
    let anchor = pos2(view.center().x, view.bottom() - (GAP + BOTTOM_H + GAP));
    let dark = ctx.global_style().visuals.dark_mode;
    egui::Area::new(Id::unique("view_toolbar"))
        .order(Order::Middle)
        .pivot(egui::Align2::CENTER_BOTTOM)
        .fixed_pos(anchor)
        .constrain(false)
        .show(ctx, |ui| {
            theme::card_frame(dark)
                .corner_radius((TOOLBAR_H / 2.0) as u8)
                .inner_margin(egui::Margin::symmetric(8, 3))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.set_height(TOOLBAR_H - 8.0);
                        ui.spacing_mut().item_spacing = vec2(2.0, 0.0);
                        let p = theme::of(ui);
                        let colors = IconColors::card(ui);
                        command_button(app, ui, Action::ZoomOut, 26.0, 16.0, colors);
                        let zoom = format!("{:.0}%", app.view.zoom * 100.0);
                        let (rect, _) = ui.allocate_exact_size(vec2(42.0, 26.0), Sense::hover());
                        ui.painter().text(
                            rect.center(),
                            egui::Align2::CENTER_CENTER,
                            zoom,
                            theme::mono(theme::MEDIUM),
                            p.text,
                        );
                        for action in [Action::ZoomIn, Action::Fit, Action::ResetView] {
                            command_button(app, ui, action, 26.0, 16.0, colors);
                        }
                        divider(ui, 16.0, p.border);
                        display_options(app, ui);
                        divider(ui, 16.0, p.border);
                        for action in [Action::ToggleBrowser, Action::ToggleProperties] {
                            command_button(app, ui, action, 26.0, 16.0, colors);
                        }
                    });
                });
        });
}

/// The theme button of the view toolbar, with a ⌃ that opens its menu.
fn display_options(app: &mut App, ui: &mut Ui) {
    let p = theme::of(ui);
    let (rect, response) = ui.allocate_exact_size(vec2(38.0, 26.0), Sense::click());
    let open = egui::Popup::is_id_open(ui.ctx(), egui::Popup::default_response_id(&response));
    if open || response.hovered() {
        ui.painter().rect_filled(rect, 6.0, p.hover);
    }
    let icon = if ui.visuals().dark_mode {
        Icon::Moon
    } else {
        Icon::Sun
    };
    icons::paint(
        ui.painter(),
        Rect::from_center_size(pos2(rect.left() + 13.0, rect.center().y), Vec2::splat(16.0)),
        icon,
        p.text,
        None,
    );
    icons::paint(
        ui.painter(),
        Rect::from_center_size(pos2(rect.right() - 9.0, rect.center().y), Vec2::splat(10.0)),
        Icon::ChevronUp,
        p.weak,
        None,
    );
    egui::Popup::menu(&response).show(|ui| {
        ui.set_min_width(150.0);
        for theme in [Some(egui::Theme::Light), Some(egui::Theme::Dark), None] {
            let action = Action::SetTheme(theme);
            menu_command(app, ui, action, action.name());
        }
        ui.separator();
        for guide in Guide::ALL {
            let action = Action::ToggleGuide(guide);
            menu_command(app, ui, action, action.name());
        }
    });
    tip(response, "Display options");
}

/// The round orientation widget at the top right of the view, with its Home
/// button. A panel is flat: X goes right and Y goes down, from its top-left
/// corner.
pub fn orientation(app: &mut App, ctx: &egui::Context, view: Rect) {
    const SIDE: f32 = 58.0;
    let dark = ctx.global_style().visuals.dark_mode;
    // To the left of the properties panel while it is at home.
    let at_home = app.chrome.show_properties && app.chrome.properties_offset == Vec2::ZERO;
    let right = view.right() - GAP - 2.0 - if at_home { PANEL_W + GAP } else { 0.0 };
    egui::Area::new(Id::unique("orientation"))
        .order(Order::Middle)
        .pivot(egui::Align2::RIGHT_TOP)
        .fixed_pos(pos2(right, view.top() + VIEW_INSET_TOP + 2.0))
        .constrain(false)
        .show(ctx, |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 4.0);
            ui.with_layout(Layout::top_down(Align::Max), |ui| {
                theme::card_frame(dark)
                    .corner_radius((SIDE / 2.0) as u8)
                    .show(ui, |ui| {
                        let p = theme::of(ui);
                        let (rect, response) =
                            ui.allocate_exact_size(Vec2::splat(SIDE - 2.0), Sense::hover());
                        let origin = rect.center() + vec2(-9.0, -9.0);
                        let painter = ui.painter();
                        let x_color = Color32::from_rgb(0xD6, 0x45, 0x45);
                        let y_color = Color32::from_rgb(0x2E, 0x9E, 0x5B);
                        let reach = 20.0;
                        painter.arrow(origin, vec2(reach, 0.0), Stroke::new(1.6, x_color));
                        painter.arrow(origin, vec2(0.0, reach), Stroke::new(1.6, y_color));
                        painter.circle_filled(origin, 2.5, p.text);
                        painter.text(
                            origin + vec2(reach + 2.0, -8.0),
                            egui::Align2::RIGHT_BOTTOM,
                            "X",
                            theme::medium(theme::VERY_SMALL),
                            x_color,
                        );
                        painter.text(
                            origin + vec2(-5.0, reach - 1.0),
                            egui::Align2::RIGHT_CENTER,
                            "Y",
                            theme::medium(theme::VERY_SMALL),
                            y_color,
                        );
                        tip(
                            response,
                            "Measured from the panel's top-left corner: X to the right, Y down",
                        );
                    });
                theme::card_frame(dark).corner_radius(13).show(ui, |ui| {
                    let home = icon_button(ui, Icon::Home, 24.0, 14.0, IconColors::card(ui), false);
                    if tip(home, Action::Fit.hint()).clicked() {
                        app.queued.push(Action::Fit);
                    }
                });
            });
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn millimetres_drop_trailing_zeros() {
        assert_eq!(mm(6.35), "6.35");
        assert_eq!(mm(3.2), "3.2");
        assert_eq!(mm(12.0), "12");
        assert_eq!(mm(0.0), "0");
    }

    #[test]
    fn features_are_named_by_kind_and_size() {
        let (icon, label) = describe(&Feature::round_hole(10.0, 10.0, 6.35));
        assert_eq!(icon, Icon::RoundHole);
        assert_eq!(label, "Hole Ø6.35");
    }
}
