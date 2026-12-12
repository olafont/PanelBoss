//! The properties panel: a card at the right holding the panel's format and
//! size, the active tool's options, and the selected feature.

use eframe::egui::{self, pos2, vec2, DragValue, Rect, Ui};
use panelboss_core::specs::HOLE_PRESETS;
use panelboss_core::standards::{eurorack_hp, eurorack_width};
use panelboss_core::{Feature, GaugeShape, PanelSpec};

use super::panels::{drag_by, header_buttons, panel_header, HEADER_H};
use super::{card, menu_command, BOTTOM_H, GAP, PANEL_W, VIEW_INSET_TOP};
use crate::app::{Action, App, Tool};
use crate::theme;

const MARGIN: f32 = 12.0;

pub fn show(app: &mut App, ctx: &egui::Context, view: Rect) {
    if !app.chrome.show_properties {
        return;
    }
    let home = pos2(view.right() - GAP - PANEL_W, view.top() + VIEW_INSET_TOP);
    let floor = view.bottom() - (GAP + BOTTOM_H + GAP);
    // Keep the panel inside the view, under the ribbon.
    let reach = vec2(
        (home.x - view.left() - GAP).max(0.0),
        (floor - HEADER_H - 2.0 - home.y).max(0.0),
    );
    app.chrome.properties_offset = app
        .chrome
        .properties_offset
        .clamp(vec2(-reach.x, 0.0), vec2(0.0, reach.y));
    let pos = home + app.chrome.properties_offset;
    let room = (floor - pos.y - HEADER_H - 10.0).max(40.0);

    card(ctx, "properties", pos, PANEL_W, None, |ui| {
        let collapsed = app.chrome.properties_collapsed;
        let mut folded = false;
        let grip = panel_header(ui, "Properties", HEADER_H, true, |ui| {
            folded = header_buttons(ui, "properties", collapsed, |ui| {
                menu_command(app, ui, Action::ResetPanels, "Reset Position");
                menu_command(app, ui, Action::ToggleProperties, "Hide Properties");
            });
        });
        if folded {
            app.chrome.properties_collapsed = !collapsed;
        }
        drag_by(&grip, &mut app.chrome.properties_offset, ui);
        if app.chrome.properties_collapsed {
            return;
        }
        // The card is as tall as its content, up to the room there is. The
        // height comes from the last frame: left to shrink-to-fit, the card
        // would not grow when a feature is selected.
        let height = app.chrome.properties_height.min(room);
        let shown = egui::ScrollArea::vertical()
            .max_height(room)
            .min_scrolled_height(height)
            .show(ui, |ui| {
                egui::Frame::new()
                    .inner_margin(egui::Margin {
                        left: MARGIN as i8,
                        right: MARGIN as i8,
                        top: 0,
                        bottom: 10,
                    })
                    .show(ui, |ui| {
                        ui.set_width(PANEL_W - 2.0 - 2.0 * MARGIN);
                        ui.spacing_mut().item_spacing = vec2(6.0, 5.0);
                        contents(app, ui);
                    });
            });
        let content = shown.content_size.y;
        if (content - app.chrome.properties_height).abs() > 0.5 {
            app.chrome.properties_height = content;
            ui.ctx().request_repaint();
        }
    });
}

fn section(ui: &mut Ui, name: &str) {
    let p = theme::of(ui);
    ui.add_space(4.0);
    super::text(ui, name, theme::regular(theme::SMALL), p.weak);
    ui.add_space(1.0);
}

fn rule(ui: &mut Ui) {
    let p = theme::of(ui);
    ui.add_space(5.0);
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), egui::Sense::hover());
    ui.painter()
        .hline(rect.x_range(), rect.center().y, (1.0, p.border));
    ui.add_space(1.0);
}

fn mm_value(value: &mut f64, speed: f64, min: f64) -> DragValue<'_> {
    DragValue::new(value)
        .speed(speed)
        .range(min..=10_000.0)
        .fixed_decimals(2)
        .suffix(" mm")
}

fn grid(id: &str) -> egui::Grid {
    egui::Grid::new(id)
        .num_columns(2)
        .min_col_width(62.0)
        .spacing([10.0, 6.0])
}

fn contents(app: &mut App, ui: &mut Ui) {
    // Widgets below edit the panel in place. Comparing against this copy
    // afterwards tells us whether anything changed, so a whole drag or
    // bout of typing becomes one undo step.
    let before = app.doc.panel.clone();

    section(ui, "Panel");
    grid("panel_props").show(ui, |ui| {
        ui.label("Format");
        let spec = app.doc.panel.spec;
        egui::ComboBox::from_id_salt("panel_spec")
            .selected_text(spec.label())
            .width(140.0)
            .show_ui(ui, |ui| {
                for option in PanelSpec::ALL {
                    if ui
                        .selectable_label(spec == option, option.label())
                        .clicked()
                        && spec != option
                    {
                        app.doc.set_panel(option);
                    }
                }
            });
        ui.end_row();

        let panel = &mut app.doc.panel;
        if let Some(standard) = panel.spec.standard() {
            ui.label("Standard");
            ui.label(standard);
            ui.end_row();
        }

        ui.label("Width");
        if panel.spec.is_eurorack() {
            ui.horizontal(|ui| {
                // Set in HP; the width follows the standard's table.
                let mut hp = eurorack_hp(panel.width);
                if ui
                    .add(
                        DragValue::new(&mut hp)
                            .range(1..=84)
                            .speed(0.1)
                            .suffix(" HP"),
                    )
                    .changed()
                {
                    panel.width = eurorack_width(hp as f64);
                }
                ui.weak(format!("{:.2} mm", panel.width));
            });
        } else {
            ui.add(mm_value(&mut panel.width, 0.1, 1.0));
        }
        ui.end_row();

        ui.label("Height");
        ui.add(mm_value(&mut panel.height, 0.1, 1.0));
        ui.end_row();
    });

    if app.tool == Tool::RoundHole {
        rule(ui);
        section(ui, "Round hole tool");
        grid("hole_tool").show(ui, |ui| {
            ui.label("Preset");
            let current = HOLE_PRESETS
                .iter()
                .find(|p| p.diameter == app.hole_diameter)
                .map_or("Custom", |p| p.label);
            egui::ComboBox::from_id_salt("hole_preset")
                .selected_text(current)
                .width(140.0)
                .show_ui(ui, |ui| {
                    for preset in &HOLE_PRESETS {
                        ui.selectable_value(&mut app.hole_diameter, preset.diameter, preset.label);
                    }
                });
            ui.end_row();
            ui.label("Diameter");
            ui.add(
                DragValue::new(&mut app.hole_diameter)
                    .speed(0.05)
                    .range(0.5..=50.0)
                    .fixed_decimals(2)
                    .suffix(" mm"),
            );
            ui.end_row();
        });
    }

    rule(ui);
    let mut edit_gauge = false;
    let mut delete = false;
    match app.doc.selected_feature_mut() {
        Some(feature) => {
            section(ui, "Selected feature");
            edit_gauge = feature_props(ui, feature);
            ui.add_space(4.0);
            delete = ui.button("Delete").clicked();
        }
        None => {
            let p = theme::of(ui);
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new("Select a feature to edit its position and size.")
                    .color(p.weak),
            );
        }
    }
    if edit_gauge {
        app.queued.push(Action::EditSelectedGauge);
    }
    if delete {
        app.queued.push(Action::DeleteSelected);
    }

    if app.doc.panel != before && !app.props_edit_open {
        app.doc.push_undo_snapshot(before);
        app.props_edit_open = true;
    }
    // The run of edits ends once the mouse is up and no field is being typed in.
    let editing = ui.input(|i| i.pointer.any_down()) || ui.ctx().text_edit_focused();
    if !editing {
        app.props_edit_open = false;
    }
}

/// The selected feature's fields. Returns true when "Edit Gauge…" was clicked.
fn feature_props(ui: &mut Ui, feature: &mut Feature) -> bool {
    let type_name = match feature {
        Feature::RoundHole(_) => "Round hole",
        Feature::RectCutout(_) => "Rect cutout",
        Feature::MountingHole(_) => "Mounting hole",
        Feature::MountingSlot(_) => "Mounting slot",
        Feature::TextLabel(_) => "Text label",
        Feature::Gauge(_) => "Gauge scale",
    };

    grid("feature_props").show(ui, |ui| {
        ui.label("Type");
        ui.label(type_name);
        ui.end_row();

        let (mut x, mut y) = feature.position();
        ui.label("X");
        let x_changed = ui.add(mm_value(&mut x, 0.1, -10_000.0)).changed();
        ui.end_row();
        ui.label("Y");
        let y_changed = ui.add(mm_value(&mut y, 0.1, -10_000.0)).changed();
        ui.end_row();
        if x_changed || y_changed {
            feature.set_position(x, y);
        }

        match feature {
            Feature::RoundHole(h) => {
                ui.label("Diameter");
                ui.add(mm_value(&mut h.diameter, 0.05, 0.1));
                ui.end_row();
            }
            Feature::MountingHole(h) => {
                ui.label("Diameter");
                ui.add(mm_value(&mut h.diameter, 0.05, 0.1));
                ui.end_row();
            }
            Feature::MountingSlot(m) => {
                ui.label("Width");
                ui.add(mm_value(&mut m.width, 0.05, 0.1));
                ui.end_row();
                ui.label("Height");
                ui.add(mm_value(&mut m.height, 0.05, 0.1));
                ui.end_row();
            }
            Feature::RectCutout(r) => {
                ui.label("Width");
                ui.add(mm_value(&mut r.width, 0.1, 0.1));
                ui.end_row();
                ui.label("Height");
                ui.add(mm_value(&mut r.height, 0.1, 0.1));
                ui.end_row();
            }
            Feature::TextLabel(t) => {
                ui.label("Text");
                ui.add(egui::TextEdit::singleline(&mut t.text).desired_width(140.0));
                ui.end_row();
                ui.label("Font size");
                ui.add(
                    DragValue::new(&mut t.font_size)
                        .speed(0.05)
                        .range(0.5..=200.0)
                        .fixed_decimals(1)
                        .suffix(" mm"),
                );
                ui.end_row();
            }
            Feature::Gauge(g) => {
                let round = g.config.shape == GaugeShape::Round;
                ui.label("Shape");
                ui.label(if round { "Round" } else { "Linear" });
                ui.end_row();
                ui.label(if round { "Radius" } else { "Length" });
                ui.label(format!("{:.1} mm", g.config.radius));
                ui.end_row();
                ui.label("Ticks");
                ui.label(format!(
                    "{} major · {} sub",
                    g.config.tick_count, g.config.sub_tick_count
                ));
                ui.end_row();
            }
        }
    });

    let mut edit = false;
    if matches!(feature, Feature::Gauge(_)) {
        ui.add_space(4.0);
        edit = ui.button("Edit Gauge…").clicked();
    }
    edit
}
