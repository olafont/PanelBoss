//! Opening, saving and exporting through native file dialogs.

#[cfg(not(target_arch = "wasm32"))]
use std::fs;
use std::path::Path;
#[cfg(not(target_arch = "wasm32"))]
use std::path::PathBuf;

use eframe::egui;
#[cfg(not(target_arch = "wasm32"))]
use panelboss_core::export::iso8601_utc_now;
use panelboss_core::{export_dxf, export_stp, export_svg};

use crate::app::{App, Pending, DEFAULT_DOC_NAME};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportFormat {
    Svg,
    Dxf,
    Stp,
}

impl ExportFormat {
    pub fn extension(self) -> &'static str {
        match self {
            ExportFormat::Svg => "svg",
            ExportFormat::Dxf => "dxf",
            ExportFormat::Stp => "stp",
        }
    }

    /// The file contents for this format. `timestamp` goes into STEP headers.
    pub fn render(self, panel: &panelboss_core::Panel, timestamp: &str) -> String {
        match self {
            ExportFormat::Svg => export_svg(panel),
            ExportFormat::Dxf => export_dxf(panel),
            ExportFormat::Stp => export_stp(panel, timestamp),
        }
    }

    /// The media type browsers file this format under.
    #[cfg(target_arch = "wasm32")]
    fn mime(self) -> &'static str {
        match self {
            ExportFormat::Svg => "image/svg+xml",
            ExportFormat::Dxf => "application/dxf",
            ExportFormat::Stp => "model/step",
        }
    }

    fn filter_name(self) -> &'static str {
        match self {
            ExportFormat::Svg => "SVG drawing",
            ExportFormat::Dxf => "DXF drawing",
            ExportFormat::Stp => "STEP solid",
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
const PROJECT_FILTER: &str = "PanelBoss Project";

fn doc_name_from(path: &Path) -> String {
    path.file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| DEFAULT_DOC_NAME.to_string())
}

#[cfg(not(target_arch = "wasm32"))]
impl App {
    /// A file dialog starting in the current project's folder, if it has one.
    fn dialog(&self) -> rfd::FileDialog {
        let dialog = rfd::FileDialog::new();
        match self.file_path.as_deref().and_then(Path::parent) {
            Some(dir) if dir.is_dir() => dialog.set_directory(dir),
            _ => dialog,
        }
    }

    pub fn open(&mut self) {
        if let Some(path) = self
            .dialog()
            .add_filter(PROJECT_FILTER, &["json"])
            .pick_file()
        {
            self.open_path(path);
        }
    }

    pub fn open_path(&mut self, path: PathBuf) {
        let loaded = fs::read_to_string(&path)
            .map_err(|e| e.to_string())
            .and_then(|json| self.doc.load_project(&json).map_err(|e| e.to_string()));
        match loaded {
            Ok(()) => {
                self.doc_name = doc_name_from(&path);
                self.file_path = Some(path);
                self.mark_saved();
            }
            Err(e) => self.error = Some(format!("Could not open {}:\n{e}", path.display())),
        }
    }

    /// Save to the project's file, asking for one if it has none. Returns
    /// whether the panel is now on disk (false if cancelled or failed).
    pub fn save(&mut self) -> bool {
        match self.file_path.clone() {
            Some(path) => {
                let saved = self.write(&path, &self.doc.to_json(), "save");
                if saved {
                    self.mark_saved();
                }
                saved
            }
            None => self.save_as(),
        }
    }

    /// Returns whether the panel is now on disk (false if cancelled or failed).
    pub fn save_as(&mut self) -> bool {
        let picked = self
            .dialog()
            .add_filter(PROJECT_FILTER, &["json"])
            .set_file_name(format!("{}.json", self.doc_name))
            .save_file();
        if let Some(path) = picked {
            if self.write(&path, &self.doc.to_json(), "save") {
                self.doc_name = doc_name_from(&path);
                self.file_path = Some(path);
                self.mark_saved();
                return true;
            }
        }
        false
    }

    pub fn export(&mut self, format: ExportFormat) {
        let ext = format.extension();
        let picked = self
            .dialog()
            .add_filter(format.filter_name(), &[ext])
            .set_file_name(format!("{}.{ext}", self.doc_name))
            .save_file();
        if let Some(path) = picked {
            let contents = format.render(&self.doc.panel, &iso8601_utc_now());
            self.write(&path, &contents, "export");
        }
    }

    /// Write a file, reporting failure in the error dialog. Returns success.
    fn write(&mut self, path: &Path, contents: &str, verb: &str) -> bool {
        match fs::write(path, contents) {
            Ok(()) => true,
            Err(e) => {
                self.error = Some(format!("Could not {verb} {}:\n{e}", path.display()));
                false
            }
        }
    }
}

/// Something the browser finished doing with a file. These arrive some
/// time after the user asked, once they have dealt with the file dialog.
#[cfg(target_arch = "wasm32")]
pub enum WebFileEvent {
    Opened {
        name: String,
        json: String,
    },
    /// The project was written; `None` if the user cancelled.
    Saved {
        name: Option<String>,
    },
}

#[cfg(target_arch = "wasm32")]
mod web {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(module = "/src/web_files.js")]
    extern "C" {
        /// Resolves to `[name, contents]`, or null if cancelled.
        #[wasm_bindgen(js_name = openProject)]
        pub async fn open_project() -> JsValue;
        /// Resolves to the saved file's name, or null if cancelled.
        #[wasm_bindgen(js_name = saveProject)]
        pub async fn save_project(name: &str, text: &str, as_new: bool) -> JsValue;
        /// Forget which file Save writes back to.
        #[wasm_bindgen(js_name = forgetProject)]
        pub fn forget_project();
        #[wasm_bindgen(js_name = exportFile)]
        pub async fn export_file(
            name: &str,
            text: &str,
            description: &str,
            mime: &str,
            extension: &str,
        ) -> JsValue;
    }
}

/// A new document has no file: the next Save must ask where to write.
#[cfg(target_arch = "wasm32")]
pub(crate) fn forget_web_project() {
    web::forget_project();
}

/// In a browser the file dialogs are asynchronous: each of these starts the
/// operation and returns, and the outcome arrives later as a
/// [`WebFileEvent`] (see `web_files.js` for what the browser side does).
#[cfg(target_arch = "wasm32")]
impl App {
    pub fn open(&mut self) {
        let sender = self.web_files.0.clone();
        let ctx = self.egui_ctx.clone();
        wasm_bindgen_futures::spawn_local(async move {
            let picked = web::open_project().await;
            if picked.is_null() || picked.is_undefined() {
                return; // cancelled
            }
            let picked = js_sys::Array::from(&picked);
            if let (Some(name), Some(json)) = (picked.get(0).as_string(), picked.get(1).as_string())
            {
                let _ = sender.send(WebFileEvent::Opened { name, json });
                ctx.request_repaint();
            }
        });
    }

    /// Starts a save. Returns false: the panel is not on disk yet, and may
    /// never be if the user cancels.
    pub fn save(&mut self) -> bool {
        self.start_save(false)
    }

    pub fn save_as(&mut self) -> bool {
        self.start_save(true)
    }

    fn start_save(&mut self, as_new: bool) -> bool {
        let name = format!("{}.json", self.doc_name);
        let json = self.doc.to_json();
        // What is being written, so edits made while the dialog is up are
        // not mistaken for saved.
        self.web_saving = Some(self.doc.panel.clone());
        let sender = self.web_files.0.clone();
        let ctx = self.egui_ctx.clone();
        wasm_bindgen_futures::spawn_local(async move {
            let name = web::save_project(&name, &json, as_new).await.as_string();
            let _ = sender.send(WebFileEvent::Saved { name });
            ctx.request_repaint();
        });
        false
    }

    pub fn export(&mut self, format: ExportFormat) {
        let name = format!("{}.{}", self.doc_name, format.extension());
        let timestamp = String::from(js_sys::Date::new_0().to_iso_string());
        let contents = format.render(&self.doc.panel, &timestamp);
        wasm_bindgen_futures::spawn_local(async move {
            web::export_file(
                &name,
                &contents,
                format.filter_name(),
                format.mime(),
                format.extension(),
            )
            .await;
        });
    }

    /// Act on what the browser has finished since the last frame.
    pub(crate) fn receive_web_file_events(&mut self, ctx: &egui::Context) {
        while let Ok(event) = self.web_files.1.try_recv() {
            match event {
                WebFileEvent::Opened { name, json } => match self.doc.load_project(&json) {
                    Ok(()) => {
                        self.doc_name = doc_name_from(Path::new(&name));
                        self.mark_saved();
                    }
                    Err(e) => self.error = Some(format!("Could not open {name}:\n{e}")),
                },
                WebFileEvent::Saved { name } => {
                    let written = self.web_saving.take();
                    let after = self.after_save.take();
                    if let (Some(name), Some(panel)) = (name, written) {
                        self.doc_name = doc_name_from(Path::new(&name));
                        self.saved_panel = panel;
                        // "Save" in the unsaved-changes dialog: now carry on.
                        if let Some(pending) = after {
                            self.proceed(pending, ctx);
                        }
                    }
                }
            }
        }
    }
}

impl App {
    /// The "save changes?" dialog shown before opening another project or
    /// quitting with unsaved changes.
    pub(crate) fn unsaved_dialog_ui(&mut self, ctx: &egui::Context) {
        let Some(pending) = self.pending else { return };

        #[derive(Clone, Copy, PartialEq)]
        enum Choice {
            Save,
            Discard,
            Cancel,
        }

        let question = match pending {
            Pending::New => "before starting a new panel",
            Pending::Open => "before opening another project",
            Pending::Quit => "before quitting",
        };
        let modal = egui::Modal::new(egui::Id::unique("unsaved_dialog")).show(ctx, |ui| {
            ui.set_max_width(420.0);
            crate::ui::dialog_heading(
                ui,
                &format!(
                    "Save changes to \u{201c}{}\u{201d} {question}?",
                    self.doc_name
                ),
            );
            ui.add_space(4.0);
            ui.label("Your changes will be lost if you don't save them.");
            ui.add_space(12.0);
            let mut choice = None;
            ui.horizontal(|ui| {
                if crate::ui::dialog_button(ui, "Don't Save").clicked() {
                    choice = Some(Choice::Discard);
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if crate::ui::dialog_button(ui, "Save").clicked() {
                        choice = Some(Choice::Save);
                    }
                    if crate::ui::dialog_button(ui, "Cancel").clicked() {
                        choice = Some(Choice::Cancel);
                    }
                });
            });
            choice
        });
        let choice = match modal.inner {
            Some(choice) => choice,
            // Escape or a click outside the dialog.
            None if modal.should_close() => Choice::Cancel,
            None => return,
        };

        // The dialog is closed before anything else runs, so a file dialog
        // or an error message opened below is not hidden behind it.
        self.pending = None;
        match choice {
            Choice::Cancel => {}
            Choice::Discard => self.proceed(pending, ctx),
            // If saving is cancelled or fails, the changes are still unsaved:
            // stay put rather than lose them.
            Choice::Save => {
                // In a browser the save finishes later; carry on then.
                #[cfg(target_arch = "wasm32")]
                {
                    self.after_save = Some(pending);
                }
                if self.save() {
                    self.proceed(pending, ctx);
                }
            }
        }
        ctx.request_repaint();
    }

    pub(crate) fn error_dialog_ui(&mut self, ctx: &egui::Context) {
        let Some(message) = &self.error else { return };
        let modal = egui::Modal::new(egui::Id::unique("error_dialog")).show(ctx, |ui| {
            ui.set_max_width(460.0);
            crate::ui::dialog_heading(ui, "Something went wrong");
            ui.label(message);
            ui.add_space(10.0);
            ui.vertical_centered(|ui| crate::ui::dialog_button(ui, "OK").clicked())
                .inner
        });
        if modal.inner || modal.should_close() {
            self.error = None;
        }
    }
}
