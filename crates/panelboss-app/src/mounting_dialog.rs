//! The "Check mounting" dialog: the panel's mounting holes and slots checked
//! against the standard, finding by finding, with a verdict and a button
//! that fixes what is wrong.

use eframe::egui::{self, vec2, Sense};
use panelboss_core::checks::{mounting_report, Severity};

use crate::app::{App, Tool};
use crate::theme;
use crate::ui::{dialog_button, dialog_heading, note, severity_ink, tip};

impl App {
    pub(crate) fn mounting_dialog_ui(&mut self, ctx: &egui::Context) {
        if !self.mounting_check_open {
            return;
        }
        // Recomputed every frame, so it is never stale.
        let report = mounting_report(&self.doc.panel);

        let mut select: Option<String> = None;
        let mut fix = false;
        let modal = egui::Modal::new(egui::Id::unique("mounting_dialog")).show(ctx, |ui| {
            ui.set_width(440.0);
            // Green for what follows the standard, amber for what does not.
            let ok_color = theme::of(ui).ok;
            let problem_color = severity_ink(ui, Severity::Warning);
            let Some(standard) = report.standard else {
                dialog_heading(ui, "Mounting check");
                ui.separator();
                ui.label(
                    "Custom panels follow no standard, so there is nothing to check the \
                     mounting holes against. Pick a Eurorack or 19\" rack format to check.",
                );
                ui.add_space(10.0);
                return ui
                    .vertical_centered(|ui| dialog_button(ui, "Close").clicked())
                    .inner;
            };

            dialog_heading(ui, &format!("Mounting check — {standard}"));
            ui.separator();

            let problems = report.problems().count();
            if report.passes() {
                ui.colored_label(ok_color, "Pass: the mounting holes follow the standard.");
            } else {
                ui.colored_label(
                    problem_color,
                    format!(
                        "{problems} {} to fix.",
                        if problems == 1 { "problem" } else { "problems" }
                    ),
                );
            }
            ui.add_space(6.0);

            egui::ScrollArea::vertical()
                .max_height(320.0)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    // Problems first.
                    let ordered = report
                        .problems()
                        .chain(report.findings.iter().filter(|f| f.ok));
                    for finding in ordered {
                        ui.horizontal_top(|ui| {
                            let (dot, _) = ui.allocate_exact_size(vec2(10.0, 16.0), Sense::hover());
                            let color = if finding.ok { ok_color } else { problem_color };
                            ui.painter().circle_filled(dot.center(), 3.5, color);

                            let text = egui::RichText::new(&finding.message);
                            let text = if finding.ok { text.weak() } else { text };
                            match finding.features.first() {
                                Some(id) => {
                                    let label =
                                        ui.add(egui::Label::new(text).wrap().sense(Sense::click()));
                                    if tip(label, "Click to select").clicked() {
                                        select = Some(id.clone());
                                    }
                                }
                                None => {
                                    ui.add(egui::Label::new(text).wrap());
                                }
                            }
                        });
                        ui.add_space(2.0);
                    }
                });

            if !self.mounting_fixes.is_empty() {
                ui.add_space(6.0);
                ui.separator();
                ui.label(egui::RichText::new("Fixed").font(theme::medium(theme::MEDIUM)));
                for change in &self.mounting_fixes {
                    ui.add(egui::Label::new(change).wrap());
                }
                let undo = ui.ctx().format_shortcut(&crate::app::shortcuts::UNDO);
                note(ui, &format!("Undo with {undo} to take all of it back."));
            }

            ui.add_space(6.0);
            note(
                ui,
                "Checked: each hole or slot is where the rail or rack post has a thread, \
                 the screw fits through it, and each rail or post has enough of them.",
            );
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if problems > 0 {
                    let label = if problems == 1 {
                        "Fix 1 problem".to_string()
                    } else {
                        format!("Fix {problems} problems")
                    };
                    let hint = "Move misplaced holes to the nearest standard position, widen \
                                holes too small for the screw, and add the missing ones";
                    if tip(ui.button(label), hint).clicked() {
                        fix = true;
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    dialog_button(ui, "Close").clicked()
                })
                .inner
            })
            .inner
        });

        if fix {
            self.mounting_fixes = self.doc.fix_mounting();
            ctx.request_repaint();
        } else if let Some(id) = select {
            self.doc.selected_id = Some(id);
            self.tool = Tool::Select;
            self.mounting_check_open = false;
        } else if modal.inner || modal.should_close() {
            self.mounting_check_open = false;
        }
    }
}
