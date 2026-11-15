//! Header bar, tool sidebar and properties sidebar.

use eframe::egui::{
    self, pos2, vec2, Align, Color32, DragValue, Layout, Pos2, Rect, Sense, Shape, Stroke,
    StrokeKind, Ui,
};
use panelboss_core::checks::Severity;
use panelboss_core::specs::HOLE_PRESETS;
use panelboss_core::standards::{eurorack_hp, eurorack_width};
use panelboss_core::{Feature, GaugeShape, MountingStyle, PanelSpec};

use crate::canvas::severity_color;

use crate::app::{shortcuts, Action, App, Tool};
use crate::files::ExportFormat;

fn section_label(ui: &mut Ui, text: &str) {
    ui.add_space(6.0);
    ui.label(egui::RichText::new(text.to_uppercase()).small().weak());
    ui.add_space(2.0);
}

fn mm_value(value: &mut f64, speed: f64, min: f64) -> DragValue<'_> {
    DragValue::new(value)
        .speed(speed)
        .range(min..=10_000.0)
        .fixed_decimals(2)
        .suffix(" mm")
}

impl App {
    // -----------------------------------------------------------------------
    // Header
    // -----------------------------------------------------------------------

    pub(crate) fn header(&mut self, ui: &mut Ui, actions: &mut Vec<Action>) {
        let ctx = ui.ctx().clone();
        let hint = |name: &str, shortcut| format!("{name} ({})", ctx.format_shortcut(shortcut));

        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.strong("PanelBoss");
            ui.add_space(8.0);

            if ui
                .button("Open")
                .on_hover_text(hint("Open project", &shortcuts::OPEN))
                .clicked()
            {
                actions.push(Action::Open);
            }
            if ui
                .button("Save")
                .on_hover_text(hint("Save project", &shortcuts::SAVE))
                .clicked()
            {
                actions.push(Action::Save);
            }
            if ui
                .button("Save As…")
                .on_hover_text(hint("Save project as…", &shortcuts::SAVE_AS))
                .clicked()
            {
                actions.push(Action::SaveAs);
            }

            ui.add_space(8.0);
            ui.label(self.display_name());
            let panel = &self.doc.panel;
            ui.weak(format!(
                "{} — {:.1} × {:.1} mm",
                panel.spec.label(),
                panel.width,
                panel.height
            ));

            // Right-aligned group; added right to left.
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.menu_button("Export", |ui| {
                    for format in ExportFormat::ALL {
                        if ui.button(format.menu_label()).clicked() {
                            actions.push(Action::Export(format));
                            ui.close();
                        }
                    }
                });
                ui.separator();

                if ui.button("1:1").on_hover_text("Reset view").clicked() {
                    actions.push(Action::ResetView);
                }
                if ui.button("+").on_hover_text("Zoom in").clicked() {
                    actions.push(Action::ZoomIn);
                }
                ui.label(format!("{:.0}%", self.view.zoom * 100.0));
                if ui.button("−").on_hover_text("Zoom out").clicked() {
                    actions.push(Action::ZoomOut);
                }
                ui.separator();

                let dark = ui.visuals().dark_mode;
                if ui
                    .button(if dark { "Light" } else { "Dark" })
                    .on_hover_text("Toggle light/dark theme")
                    .clicked()
                {
                    let theme = if dark {
                        egui::Theme::Light
                    } else {
                        egui::Theme::Dark
                    };
                    ctx.set_theme(theme);
                    self.theme_choice = Some(theme);
                }
                ui.separator();

                let redo = ui
                    .add_enabled(self.doc.can_redo(), egui::Button::new("Redo"))
                    .on_hover_text(hint("Redo", &shortcuts::REDO));
                if redo.clicked() {
                    actions.push(Action::Redo);
                }
                let undo = ui
                    .add_enabled(self.doc.can_undo(), egui::Button::new("Undo"))
                    .on_hover_text(hint("Undo", &shortcuts::UNDO));
                if undo.clicked() {
                    actions.push(Action::Undo);
                }
            });
        });
        ui.add_space(4.0);
    }

    // -----------------------------------------------------------------------
    // Tool sidebar
    // -----------------------------------------------------------------------

    pub(crate) fn toolbar(&mut self, ui: &mut Ui, actions: &mut Vec<Action>) {
        section_label(ui, "Tools");
        for tool in Tool::ALL {
            if tool_button(ui, tool, self.tool == tool).clicked() {
                actions.push(Action::SetTool(tool));
            }
        }

        if self.tool == Tool::RoundHole {
            section_label(ui, "Diameter");
            let current = HOLE_PRESETS
                .iter()
                .find(|p| p.diameter == self.hole_diameter)
                .map_or("Custom", |p| p.label);
            egui::ComboBox::from_id_salt("hole_preset")
                .selected_text(current)
                .width(ui.available_width())
                .show_ui(ui, |ui| {
                    for preset in &HOLE_PRESETS {
                        ui.selectable_value(&mut self.hole_diameter, preset.diameter, preset.label);
                    }
                });
            ui.add(
                DragValue::new(&mut self.hole_diameter)
                    .speed(0.05)
                    .range(0.5..=50.0)
                    .fixed_decimals(2)
                    .suffix(" mm"),
            );
        }
    }

    // -----------------------------------------------------------------------
    // Properties sidebar
    // -----------------------------------------------------------------------

    pub(crate) fn properties(&mut self, ui: &mut Ui, actions: &mut Vec<Action>) {
        // Widgets below edit the panel in place. Comparing against this copy
        // afterwards tells us whether anything changed, so a whole drag or
        // bout of typing becomes one undo step.
        let before = self.doc.panel.clone();

        section_label(ui, "Panel");
        egui::Grid::new("panel_props")
            .num_columns(2)
            .spacing([12.0, 6.0])
            .show(ui, |ui| {
                ui.label("Spec");
                let spec = self.doc.panel.spec;
                egui::ComboBox::from_id_salt("panel_spec")
                    .selected_text(spec.label())
                    .show_ui(ui, |ui| {
                        for option in PanelSpec::ALL {
                            if ui
                                .selectable_label(spec == option, option.label())
                                .clicked()
                                && spec != option
                            {
                                self.doc.set_panel(option);
                            }
                        }
                    });
                ui.end_row();

                let panel = &mut self.doc.panel;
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
                        ui.weak(format!("({:.2} mm)", panel.width));
                    });
                } else {
                    ui.add(mm_value(&mut panel.width, 0.1, 1.0));
                }
                ui.end_row();

                ui.label("Height");
                ui.add(mm_value(&mut panel.height, 0.1, 1.0));
                ui.end_row();

                ui.label("Features");
                ui.label(panel.features.len().to_string());
                ui.end_row();
            });
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label("Auto mounting");
            if ui
                .button("Holes")
                .on_hover_text(
                    "Replace the mounting holes with round holes where the standard puts them",
                )
                .clicked()
            {
                actions.push(Action::AutoMounting(MountingStyle::Holes));
            }
            if ui
                .button("Slots")
                .on_hover_text(
                    "Replace the mounting holes with oblong slots at the same positions, \
                     for sideways play",
                )
                .clicked()
            {
                actions.push(Action::AutoMounting(MountingStyle::Slots));
            }
        });
        let check =
            ui.button("Check mounting")
                .on_hover_text(match self.doc.panel.spec.standard() {
                    Some(standard) => format!(
                        "Check that the mounting holes and slots follow {standard}: \
                     position, size and number"
                    ),
                    None => "Custom panels follow no standard to check against".to_string(),
                });
        if check.clicked() {
            actions.push(Action::CheckMounting);
        }

        ui.add_space(6.0);
        ui.separator();

        match self.doc.selected_feature_mut() {
            Some(feature) => {
                section_label(ui, "Feature");
                feature_props(ui, feature, actions);
                ui.add_space(8.0);
                if ui.button("Delete Feature").clicked() {
                    actions.push(Action::DeleteSelected);
                }
            }
            None => {
                ui.add_space(6.0);
                ui.weak("Select a feature to edit its properties.");
            }
        }

        if self.doc.panel != before && !self.props_edit_open {
            self.doc.push_undo_snapshot(before);
            self.props_edit_open = true;
        }
        // The run of edits ends once the mouse is up and no field is being typed in.
        let editing = ui.input(|i| i.pointer.any_down()) || ui.ctx().text_edit_focused();
        if !editing {
            self.props_edit_open = false;
        }

        ui.add_space(6.0);
        ui.separator();
        self.checks(ui, actions);
    }

    /// The design-rule check results. Clicking one selects the feature involved.
    fn checks(&self, ui: &mut Ui, actions: &mut Vec<Action>) {
        section_label(ui, "Checks");
        if self.issues.is_empty() {
            ui.weak("No issues found.");
            return;
        }
        egui::ScrollArea::vertical()
            .auto_shrink([false, true])
            .show(ui, |ui| {
                for (index, issue) in self.issues.iter().enumerate() {
                    ui.horizontal_top(|ui| {
                        let (dot, _) = ui.allocate_exact_size(vec2(10.0, 16.0), Sense::hover());
                        ui.painter().circle_filled(
                            dot.center(),
                            3.5,
                            severity_color(issue.severity),
                        );

                        let selectable = !issue.features.is_empty();
                        let text = egui::RichText::new(&issue.message);
                        let text = if issue.severity == Severity::Info {
                            text.weak()
                        } else {
                            text
                        };
                        let sense = if selectable {
                            Sense::click()
                        } else {
                            Sense::hover()
                        };
                        let label = ui.add(egui::Label::new(text).wrap().sense(sense));
                        if selectable && label.on_hover_text("Click to select").clicked() {
                            actions.push(Action::SelectIssue(index));
                        }
                    });
                    ui.add_space(2.0);
                }
            });
    }
}

fn feature_props(ui: &mut Ui, feature: &mut Feature, actions: &mut Vec<Action>) {
    let type_name = match feature {
        Feature::RoundHole(_) => "round hole",
        Feature::RectCutout(_) => "rect cutout",
        Feature::MountingHole(_) => "mounting hole",
        Feature::MountingSlot(_) => "mounting slot",
        Feature::TextLabel(_) => "text label",
        Feature::Gauge(_) => "gauge",
    };

    egui::Grid::new("feature_props")
        .num_columns(2)
        .spacing([12.0, 6.0])
        .show(ui, |ui| {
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
                    ui.text_edit_singleline(&mut t.text);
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
                    ui.label(if round { "round" } else { "linear" });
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

    if matches!(feature, Feature::Gauge(_)) {
        ui.add_space(4.0);
        if ui.button("Edit Gauge…").clicked() {
            actions.push(Action::EditSelectedGauge);
        }
    }
}

// ---------------------------------------------------------------------------
// Tool buttons
// ---------------------------------------------------------------------------

/// A full-width row: icon, tool name, and its shortcut key on the right.
fn tool_button(ui: &mut Ui, tool: Tool, active: bool) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 28.0), Sense::click());
    let response = response.on_hover_text(format!("{} ({})", tool.label(), tool.key().name()));

    if ui.is_rect_visible(rect) {
        let visuals = ui.visuals();
        let (fill, color) = if active {
            (visuals.selection.bg_fill, visuals.selection.stroke.color)
        } else if response.hovered() {
            (
                visuals.widgets.hovered.weak_bg_fill,
                visuals.widgets.hovered.text_color(),
            )
        } else {
            (Color32::TRANSPARENT, visuals.widgets.inactive.text_color())
        };
        let weak = visuals.weak_text_color();
        let painter = ui.painter();
        painter.rect_filled(rect, 4.0, fill);

        let icon = Rect::from_min_size(
            pos2(rect.min.x + 8.0, rect.center().y - 8.0),
            vec2(16.0, 16.0),
        );
        tool_icon(painter, icon, tool, color);

        let font = egui::TextStyle::Body.resolve(ui.style());
        painter.text(
            pos2(icon.max.x + 8.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            tool.label(),
            font,
            color,
        );
        painter.text(
            pos2(rect.max.x - 8.0, rect.center().y),
            egui::Align2::RIGHT_CENTER,
            tool.key().name(),
            egui::FontId::monospace(11.0),
            if active { color } else { weak },
        );
    }
    response
}

/// Draw a tool's icon in a 16×16 box. Coordinates below are in that box.
fn tool_icon(painter: &egui::Painter, rect: Rect, tool: Tool, color: Color32) {
    let at = |x: f32, y: f32| -> Pos2 { rect.min + vec2(x, y) };
    let stroke = Stroke::new(1.5, color);
    let thin = Stroke::new(1.0, color);

    match tool {
        Tool::Select => {
            // Arrow pointer, as two triangles (the outline is not convex).
            let (tip, wing, notch, tail) =
                (at(3.0, 2.0), at(13.0, 8.0), at(9.0, 9.0), at(7.0, 14.0));
            painter.add(Shape::convex_polygon(
                vec![tip, wing, notch],
                color,
                Stroke::NONE,
            ));
            painter.add(Shape::convex_polygon(
                vec![tip, notch, tail],
                color,
                Stroke::NONE,
            ));
        }
        Tool::RoundHole => {
            painter.circle_stroke(at(8.0, 8.0), 5.0, stroke);
        }
        Tool::RectCutout => {
            painter.rect_stroke(
                Rect::from_min_max(at(3.0, 4.0), at(13.0, 12.0)),
                0.0,
                stroke,
                StrokeKind::Middle,
            );
        }
        Tool::MountingHole => {
            painter.circle_stroke(at(8.0, 8.0), 4.5, stroke);
            painter.line_segment([at(8.0, 4.5), at(8.0, 11.5)], thin);
            painter.line_segment([at(4.5, 8.0), at(11.5, 8.0)], thin);
        }
        Tool::MountingSlot => {
            let outline = crate::canvas::stadium(Rect::from_min_max(at(1.5, 4.5), at(14.5, 11.5)));
            painter.add(Shape::closed_line(outline, stroke));
            painter.line_segment([at(8.0, 6.0), at(8.0, 10.0)], thin);
            painter.line_segment([at(6.0, 8.0), at(10.0, 8.0)], thin);
        }
        Tool::TextLabel => {
            painter.rect_filled(Rect::from_min_max(at(2.0, 3.0), at(14.0, 5.0)), 0.0, color);
            painter.rect_filled(Rect::from_min_max(at(7.0, 5.0), at(9.0, 13.0)), 0.0, color);
        }
        Tool::Gauge => {
            // An open-bottomed dial with three tick marks.
            let (centre, radius) = (at(8.0, 8.8), 6.5);
            let arc: Vec<Pos2> = (0..=24)
                .map(|i| {
                    let a = (140.0 + 260.0 * i as f32 / 24.0).to_radians();
                    centre + radius * vec2(a.cos(), a.sin())
                })
                .collect();
            painter.line(arc, stroke);
            let tick = Stroke::new(1.2, color);
            painter.line_segment([at(8.0, 2.3), at(8.0, 4.8)], tick);
            painter.line_segment([at(1.5, 8.8), at(4.0, 8.8)], tick);
            painter.line_segment([at(14.5, 8.8), at(12.0, 8.8)], tick);
        }
    }
}
