//! The modal dialog that creates a gauge scale or edits an existing one.

use eframe::egui::{self, DragValue};
use panelboss_core::{Feature, GaugeConfig, GaugeShape};

use crate::app::{App, Tool};

pub struct GaugeDialog {
    /// Id of the gauge being edited; `None` when creating a new one.
    pub editing: Option<String>,
    pub form: GaugeConfig,
}

enum Outcome {
    Commit,
    Cancel,
}

impl App {
    /// Open the dialog: editing the selected gauge if there is one, otherwise
    /// creating a new gauge from the last-used settings.
    pub fn open_gauge_dialog(&mut self) {
        let selected = match self.doc.selected_feature() {
            Some(Feature::Gauge(g)) => Some((g.id.clone(), g.config.clone())),
            _ => None,
        };
        self.gauge_dialog = Some(match selected {
            Some((id, form)) => GaugeDialog {
                editing: Some(id),
                form,
            },
            None => GaugeDialog {
                editing: None,
                form: self.gauge_defaults.clone(),
            },
        });
    }

    pub(crate) fn gauge_dialog_ui(&mut self, ctx: &egui::Context) {
        let Some(dialog) = &mut self.gauge_dialog else {
            return;
        };

        let modal = egui::Modal::new(egui::Id::unique("gauge_dialog")).show(ctx, |ui| {
            ui.set_width(400.0);
            crate::ui::dialog_heading(
                ui,
                if dialog.editing.is_some() {
                    "Edit scale"
                } else {
                    "Create new scale"
                },
            );
            ui.separator();
            form_ui(ui, &mut dialog.form);
            ui.add_space(6.0);
            crate::ui::note(
                ui,
                "To change the scale properties afterwards, select the scale and \
                 choose the Gauge tool again (G).",
            );
            ui.add_space(8.0);

            let mut outcome = None;
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if crate::ui::dialog_button(ui, "OK").clicked() {
                    outcome = Some(Outcome::Commit);
                }
                if crate::ui::dialog_button(ui, "Cancel").clicked() {
                    outcome = Some(Outcome::Cancel);
                }
            });
            outcome
        });

        let outcome = match modal.inner {
            Some(outcome) => Some(outcome),
            None if modal.should_close() => Some(Outcome::Cancel),
            None => None,
        };
        let Some(outcome) = outcome else { return };

        let dialog = self.gauge_dialog.take().expect("dialog is open");
        if let Outcome::Commit = outcome {
            self.commit_gauge(dialog);
        }
        self.tool = Tool::Select;
    }

    pub(crate) fn commit_gauge(&mut self, dialog: GaugeDialog) {
        match dialog.editing {
            Some(id) => {
                self.doc.push_undo();
                if let Some(Feature::Gauge(g)) = self.doc.feature_mut(&id) {
                    g.config = dialog.form;
                }
            }
            None => {
                // Only a new gauge updates the sticky defaults, not an edit.
                self.gauge_defaults = dialog.form.clone();
                self.doc.push_undo();
                let (x, y) = (self.doc.panel.width / 2.0, self.doc.panel.height / 2.0);
                let id = self.doc.add_feature(Feature::gauge(x, y, dialog.form));
                self.doc.selected_id = Some(id);
            }
        }
    }
}

fn mm(value: &mut f64, min: f64, max: f64) -> DragValue<'_> {
    DragValue::new(value)
        .range(min..=max)
        .speed(0.1)
        .max_decimals(2)
        .suffix(" mm")
}

fn form_ui(ui: &mut egui::Ui, form: &mut GaugeConfig) {
    let round = form.shape == GaugeShape::Round;

    egui::Grid::new("gauge_shape")
        .num_columns(2)
        .spacing([12.0, 6.0])
        .show(ui, |ui| {
            ui.label("Shape of scale:");
            ui.horizontal(|ui| {
                ui.radio_value(&mut form.shape, GaugeShape::Round, "Round");
                ui.radio_value(&mut form.shape, GaugeShape::Linear, "Linear");
            });
            ui.end_row();

            ui.label(if round { "Radius:" } else { "Length:" });
            ui.add(mm(&mut form.radius, 1.0, 500.0));
            ui.end_row();

            if round {
                ui.label("Starting angle:");
                ui.add(
                    DragValue::new(&mut form.start_angle)
                        .range(-360.0..=360.0)
                        .suffix("°"),
                );
                ui.end_row();

                ui.label("End angle:");
                ui.add(
                    DragValue::new(&mut form.end_angle)
                        .range(-360.0..=360.0)
                        .suffix("°"),
                );
                ui.end_row();
            }
        });

    ui.separator();

    egui::Grid::new("gauge_ticks")
        .num_columns(4)
        .spacing([12.0, 6.0])
        .show(ui, |ui| {
            ui.label("Number of tick marks:");
            ui.add(
                DragValue::new(&mut form.tick_count)
                    .range(1..=200)
                    .speed(0.1),
            );
            ui.label("Length:");
            ui.add(mm(&mut form.tick_length, 0.5, 30.0));
            ui.end_row();

            ui.label("Number of sub tick marks:");
            ui.add(
                DragValue::new(&mut form.sub_tick_count)
                    .range(0..=20)
                    .speed(0.1),
            );
            ui.label("Length:");
            ui.add(mm(&mut form.sub_tick_length, 0.5, 30.0));
            ui.end_row();
        });
    ui.checkbox(&mut form.baseline, "Plot baseline");

    ui.separator();

    ui.checkbox(&mut form.labeling, "Add labeling:");
    if form.labeling {
        ui.indent("gauge_labels", |ui| {
            egui::Grid::new("gauge_label_grid")
                .num_columns(4)
                .spacing([12.0, 6.0])
                .show(ui, |ui| {
                    ui.label("Initial value:");
                    ui.add(DragValue::new(&mut form.label_initial).speed(0.1));
                    ui.label("Increment:");
                    ui.add(DragValue::new(&mut form.label_increment).speed(0.1));
                    ui.end_row();

                    ui.label("Label spacing:");
                    ui.add(mm(&mut form.label_spacing, 0.5, 20.0));
                    ui.end_row();

                    ui.label("Text size:");
                    ui.add(mm(&mut form.label_font_size, 0.5, 20.0));
                    ui.end_row();
                });
            if round {
                ui.checkbox(&mut form.label_rotate, "Rotate text (with round scales)");
            }
        });
    }
}
