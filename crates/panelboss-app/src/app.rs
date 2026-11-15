//! Application state, top-level layout and keyboard shortcuts.

use std::path::PathBuf;

use eframe::egui::{self, Key, KeyboardShortcut, Modifiers, Vec2};
use panelboss_core::checks::{self, Issue};
use panelboss_core::{Document, GaugeConfig, MountingStyle, Panel};

use crate::canvas::CanvasState;
use crate::files::ExportFormat;
use crate::gauge_dialog::GaugeDialog;

pub const APP_NAME: &str = "PanelBoss";
pub const DEFAULT_DOC_NAME: &str = "untitledPanel";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    Select,
    RoundHole,
    RectCutout,
    MountingHole,
    MountingSlot,
    TextLabel,
    Gauge,
}

impl Tool {
    pub const ALL: [Tool; 7] = [
        Tool::Select,
        Tool::RoundHole,
        Tool::RectCutout,
        Tool::MountingHole,
        Tool::MountingSlot,
        Tool::TextLabel,
        Tool::Gauge,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Tool::Select => "Select",
            Tool::RoundHole => "Round Hole",
            Tool::RectCutout => "Rect Cutout",
            Tool::MountingHole => "Mounting Hole",
            Tool::MountingSlot => "Mounting Slot",
            Tool::TextLabel => "Text Label",
            Tool::Gauge => "Gauge Scale",
        }
    }

    pub fn key(self) -> Key {
        match self {
            Tool::Select => Key::V,
            Tool::RoundHole => Key::H,
            Tool::RectCutout => Key::R,
            Tool::MountingHole => Key::M,
            Tool::MountingSlot => Key::S,
            Tool::TextLabel => Key::T,
            Tool::Gauge => Key::G,
        }
    }
}

/// Canvas zoom and pan. `zoom` multiplies the base pixels-per-mm scale;
/// `pan` is in screen points.
#[derive(Debug, Clone, Copy)]
pub struct View {
    pub zoom: f32,
    pub pan: Vec2,
}

impl Default for View {
    fn default() -> Self {
        Self {
            zoom: 1.0,
            pan: Vec2::ZERO,
        }
    }
}

/// Something the user asked for through a button, menu or shortcut. Collected
/// during the frame and run afterwards, so that blocking file dialogs never
/// open while egui's input or layout state is borrowed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Action {
    Open,
    Save,
    SaveAs,
    Export(ExportFormat),
    Undo,
    Redo,
    DeleteSelected,
    Nudge {
        dx: f64,
        dy: f64,
    },
    SetTool(Tool),
    AutoMounting(MountingStyle),
    /// Open the dialog that checks the mounting holes against the standard.
    CheckMounting,
    EditSelectedGauge,
    /// Select the first feature involved in the check issue with this index.
    SelectIssue(usize),
    ZoomIn,
    ZoomOut,
    ResetView,
    Quit,
}

/// Something that would discard the current panel, held back while the
/// "save changes?" dialog is showing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pending {
    Open,
    Quit,
}

pub mod shortcuts {
    use super::*;

    pub const OPEN: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::O);
    pub const SAVE: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::S);
    pub const SAVE_AS: KeyboardShortcut =
        KeyboardShortcut::new(Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::S);
    pub const UNDO: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::Z);
    pub const REDO: KeyboardShortcut =
        KeyboardShortcut::new(Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::Z);
    pub const REDO_ALT: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::Y);
    pub const QUIT: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::Q);
}

pub struct App {
    pub doc: Document,
    pub tool: Tool,
    /// Diameter used by the round hole tool, mm.
    pub hole_diameter: f64,
    pub view: View,
    /// Base name for the window title and for saved and exported files.
    pub doc_name: String,
    /// Where the project was opened from or last saved to. Always `None` in
    /// a browser, which has no paths.
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    pub file_path: Option<PathBuf>,
    /// Settings the next new gauge starts from.
    pub gauge_defaults: GaugeConfig,
    pub gauge_dialog: Option<GaugeDialog>,
    pub canvas: CanvasState,
    /// Message for the error dialog, if one is showing.
    pub error: Option<String>,
    /// Design-rule check results for the panel as it stood at the start of the frame.
    pub issues: Vec<Issue>,
    /// True while a run of edits in the properties panel (one drag, one bout
    /// of typing) is being folded into a single undo step.
    pub(crate) props_edit_open: bool,
    /// The theme the user picked with the header toggle, remembered between
    /// runs. `None` until they pick one: the app then follows the system.
    pub(crate) theme_choice: Option<egui::Theme>,
    /// The panel as it was last saved, opened or created. The document has
    /// unsaved changes whenever it differs from this.
    pub(crate) saved_panel: Panel,
    /// True while the "Check mounting" dialog is showing.
    pub(crate) mounting_check_open: bool,
    /// What the dialog's Fix button changed, shown until the dialog closes.
    pub(crate) mounting_fixes: Vec<String>,
    /// Set while the "save changes?" dialog is showing.
    pub(crate) pending: Option<Pending>,
    /// Set once the user has agreed to quit, so the close goes through.
    quit_confirmed: bool,
    /// The macOS menu bar; `None` if it could not be built.
    #[cfg(target_os = "macos")]
    menu: Option<crate::menu::AppMenu>,
    /// File operations the browser has finished, waiting to be acted on.
    #[cfg(target_arch = "wasm32")]
    pub(crate) web_files: (
        std::sync::mpsc::Sender<crate::files::WebFileEvent>,
        std::sync::mpsc::Receiver<crate::files::WebFileEvent>,
    ),
    /// The panel being written by a save that has not finished yet.
    #[cfg(target_arch = "wasm32")]
    pub(crate) web_saving: Option<Panel>,
    /// What to carry on with once that save finishes.
    #[cfg(target_arch = "wasm32")]
    pub(crate) after_save: Option<Pending>,
    /// For waking the app from browser callbacks.
    #[cfg(target_arch = "wasm32")]
    pub(crate) egui_ctx: egui::Context,
    shown_title: String,
}

impl Default for App {
    fn default() -> Self {
        let doc = Document::new();
        Self {
            saved_panel: doc.panel.clone(),
            pending: None,
            mounting_check_open: false,
            mounting_fixes: Vec::new(),
            quit_confirmed: false,
            #[cfg(target_os = "macos")]
            menu: None,
            #[cfg(target_arch = "wasm32")]
            web_files: std::sync::mpsc::channel(),
            #[cfg(target_arch = "wasm32")]
            web_saving: None,
            #[cfg(target_arch = "wasm32")]
            after_save: None,
            #[cfg(target_arch = "wasm32")]
            egui_ctx: egui::Context::default(),
            doc,
            tool: Tool::Select,
            hole_diameter: 6.35,
            view: View::default(),
            doc_name: DEFAULT_DOC_NAME.to_string(),
            file_path: None,
            gauge_defaults: GaugeConfig::default(),
            gauge_dialog: None,
            canvas: CanvasState::default(),
            error: None,
            issues: Vec::new(),
            props_edit_open: false,
            theme_choice: None,
            shown_title: String::new(),
        }
    }
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut app = Self::default();
        let saved = cc.storage.and_then(|s| s.get_string(THEME_KEY));
        if let Some(theme) = saved.as_deref().and_then(theme_from_str) {
            cc.egui_ctx.set_theme(theme);
            app.theme_choice = Some(theme);
        }
        #[cfg(target_os = "macos")]
        {
            // Without it the app still works from its buttons and shortcuts.
            app.menu = crate::menu::AppMenu::install(&cc.egui_ctx)
                .inspect_err(|e| eprintln!("could not build the menu bar: {e}"))
                .ok();
        }
        #[cfg(target_arch = "wasm32")]
        {
            app.egui_ctx = cc.egui_ctx.clone();
        }
        // `panelboss some-panel.json` opens that project.
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(path) = std::env::args_os().nth(1) {
            app.open_path(PathBuf::from(path));
        }
        app
    }

    pub fn set_tool(&mut self, tool: Tool) {
        self.tool = tool;
        if tool == Tool::Gauge {
            self.open_gauge_dialog();
        }
    }

    fn modal_open(&self) -> bool {
        self.gauge_dialog.is_some()
            || self.error.is_some()
            || self.pending.is_some()
            || self.mounting_check_open
    }

    /// True when the panel differs from what is on disk (or, for a new
    /// document, from the blank panel it started as). Undoing back to the
    /// saved state makes it false again.
    pub fn has_unsaved_changes(&self) -> bool {
        self.doc.panel != self.saved_panel
    }

    /// Record the current panel as the saved one.
    pub(crate) fn mark_saved(&mut self) {
        self.saved_panel = self.doc.panel.clone();
    }

    /// Run something that discards the current panel, asking first if that
    /// would lose changes.
    pub(crate) fn request(&mut self, what: Pending, ctx: &egui::Context) {
        if self.has_unsaved_changes() {
            self.pending = Some(what);
        } else {
            self.proceed(what, ctx);
        }
    }

    /// Carry out a held-back action; the user has dealt with their changes.
    pub(crate) fn proceed(&mut self, what: Pending, ctx: &egui::Context) {
        match what {
            Pending::Open => self.open(),
            Pending::Quit => {
                self.quit_confirmed = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }

    /// The document name as shown to the user: starred while it has unsaved
    /// changes.
    pub fn display_name(&self) -> String {
        if self.has_unsaved_changes() {
            format!("{}*", self.doc_name)
        } else {
            self.doc_name.clone()
        }
    }

    pub fn run(&mut self, action: Action, ctx: &egui::Context) {
        match action {
            Action::Open => self.request(Pending::Open, ctx),
            Action::Quit => self.request(Pending::Quit, ctx),
            Action::Save => {
                self.save();
            }
            Action::SaveAs => {
                self.save_as();
            }
            Action::Export(format) => self.export(format),
            Action::Undo => self.doc.undo(),
            Action::Redo => self.doc.redo(),
            Action::DeleteSelected => {
                if let Some(id) = self.doc.selected_id.clone() {
                    self.doc.push_undo();
                    self.doc.remove_feature(&id);
                }
            }
            Action::Nudge { dx, dy } => {
                if self.doc.selected_feature().is_some() {
                    self.doc.push_undo();
                    if let Some(f) = self.doc.selected_feature_mut() {
                        let (x, y) = f.position();
                        f.set_position(x + dx, y + dy);
                    }
                }
            }
            Action::SetTool(tool) => self.set_tool(tool),
            Action::AutoMounting(style) => self.doc.auto_mounting(style),
            Action::CheckMounting => {
                self.mounting_fixes.clear();
                self.mounting_check_open = true;
            }
            Action::EditSelectedGauge => self.open_gauge_dialog(),
            Action::SelectIssue(issue) => {
                if let Some(id) = self.issues.get(issue).and_then(|i| i.features.first()) {
                    self.doc.selected_id = Some(id.clone());
                    self.tool = Tool::Select;
                }
            }
            Action::ZoomOut => self.view.zoom = (self.view.zoom - 0.25).max(0.25),
            Action::ZoomIn => self.view.zoom = (self.view.zoom + 0.25).min(10.0),
            Action::ResetView => self.view = View::default(),
        }
    }

    /// Keyboard shortcuts. File shortcuts always work; the rest stand down
    /// while a text field has focus so typing "v" in a label doesn't switch tool.
    fn shortcut_actions(&self, ctx: &egui::Context) -> Vec<Action> {
        let typing = ctx.text_edit_focused();
        let has_selection = self.doc.selected_id.is_some();
        let mut actions = Vec::new();

        ctx.input_mut(|i| {
            // More specific shortcuts first: ⌘⇧S must not be taken as ⌘S.
            if i.consume_shortcut(&shortcuts::SAVE_AS) {
                actions.push(Action::SaveAs);
            }
            if i.consume_shortcut(&shortcuts::SAVE) {
                actions.push(Action::Save);
            }
            if i.consume_shortcut(&shortcuts::OPEN) {
                actions.push(Action::Open);
            }
            if i.consume_shortcut(&shortcuts::QUIT) {
                actions.push(Action::Quit);
            }
            if typing {
                return;
            }

            if i.consume_shortcut(&shortcuts::REDO) || i.consume_shortcut(&shortcuts::REDO_ALT) {
                actions.push(Action::Redo);
            }
            if i.consume_shortcut(&shortcuts::UNDO) {
                actions.push(Action::Undo);
            }

            if i.modifiers.is_none() {
                for tool in Tool::ALL {
                    if i.key_pressed(tool.key()) {
                        actions.push(Action::SetTool(tool));
                    }
                }
            }

            if has_selection {
                if i.key_pressed(Key::Delete) || i.key_pressed(Key::Backspace) {
                    actions.push(Action::DeleteSelected);
                }
                let step = if i.modifiers.command {
                    5.0
                } else if i.modifiers.shift {
                    0.1
                } else {
                    0.5
                };
                for (key, dx, dy) in [
                    (Key::ArrowLeft, -step, 0.0),
                    (Key::ArrowRight, step, 0.0),
                    (Key::ArrowUp, 0.0, -step),
                    (Key::ArrowDown, 0.0, step),
                ] {
                    if i.key_pressed(key) {
                        actions.push(Action::Nudge { dx, dy });
                    }
                }
            }
        });
        actions
    }

    fn sync_title(&mut self, ctx: &egui::Context) {
        let title = format!("{} — {APP_NAME}", self.display_name());
        if title != self.shown_title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.shown_title = title;
        }
    }
}

/// Storage key for the remembered theme.
const THEME_KEY: &str = "theme";

fn theme_to_str(theme: egui::Theme) -> &'static str {
    match theme {
        egui::Theme::Dark => "dark",
        egui::Theme::Light => "light",
    }
}

fn theme_from_str(s: &str) -> Option<egui::Theme> {
    match s {
        "dark" => Some(egui::Theme::Dark),
        "light" => Some(egui::Theme::Light),
        _ => None,
    }
}

impl eframe::App for App {
    /// Called by eframe every 30 seconds and on exit.
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        if let Some(theme) = self.theme_choice {
            storage.set_string(THEME_KEY, theme_to_str(theme).to_string());
        }
    }

    /// Only the theme and the window placement are remembered; panel layout
    /// and widget state start fresh each run.
    fn persist_egui_memory(&self) -> bool {
        false
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.sync_title(&ctx);
        #[cfg(target_arch = "wasm32")]
        self.receive_web_file_events(&ctx);
        self.issues = checks::check(&self.doc.panel);

        // Closing the window with unsaved changes: hold the close and ask.
        if ctx.input(|i| i.viewport().close_requested())
            && !self.quit_confirmed
            && self.has_unsaved_changes()
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.pending = Some(Pending::Quit);
        }

        let mut actions = if self.modal_open() {
            Vec::new()
        } else {
            self.shortcut_actions(&ctx)
        };
        #[cfg(target_os = "macos")]
        if let Some(menu) = &self.menu {
            // Always drained, so choices made while a dialog is up are
            // dropped rather than run when it closes.
            let chosen = menu.take_actions();
            if !self.modal_open() {
                actions.extend(chosen);
            }
        }

        egui::Panel::top("header").show(ui, |ui| self.header(ui, &mut actions));
        egui::Panel::left("toolbar")
            .exact_size(176.0)
            .resizable(false)
            .show(ui, |ui| self.toolbar(ui, &mut actions));
        egui::Panel::right("properties")
            .exact_size(250.0)
            .resizable(false)
            .show(ui, |ui| self.properties(ui, &mut actions));
        egui::CentralPanel::no_frame().show(ui, |ui| self.canvas(ui));

        self.gauge_dialog_ui(&ctx);
        self.mounting_dialog_ui(&ctx);
        self.unsaved_dialog_ui(&ctx);
        self.error_dialog_ui(&ctx);

        // Actions change the document after this frame was drawn; draw another.
        if !actions.is_empty() {
            ctx.request_repaint();
        }
        for action in actions {
            self.run(action, &ctx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use panelboss_core::Feature;

    fn edit(app: &mut App) {
        app.doc.push_undo();
        app.doc.add_feature(Feature::round_hole(10.0, 10.0, 6.35));
    }

    #[test]
    fn unsaved_changes_follow_the_panel() {
        let mut app = App::default();
        assert!(!app.has_unsaved_changes());
        assert_eq!(app.display_name(), "untitledPanel");

        edit(&mut app);
        assert!(app.has_unsaved_changes());
        assert_eq!(app.display_name(), "untitledPanel*");

        // Undoing back to the saved state is not a change.
        app.doc.undo();
        assert!(!app.has_unsaved_changes());
        app.doc.redo();
        assert!(app.has_unsaved_changes());

        app.mark_saved();
        assert!(!app.has_unsaved_changes());
        // Selecting something is not a change either.
        app.doc.selected_id = app.doc.panel.features.first().map(|f| f.id().to_string());
        assert!(!app.has_unsaved_changes());
    }

    #[test]
    fn discarding_actions_wait_for_an_answer_only_when_dirty() {
        let ctx = egui::Context::default();

        let mut app = App::default();
        app.request(Pending::Quit, &ctx);
        assert_eq!(app.pending, None);
        assert!(app.quit_confirmed);

        let mut app = App::default();
        edit(&mut app);
        app.request(Pending::Quit, &ctx);
        assert_eq!(app.pending, Some(Pending::Quit));
        assert!(!app.quit_confirmed);
        // While the question is up, shortcuts and tools are blocked.
        assert!(app.modal_open());
    }

    #[test]
    fn saving_clears_unsaved_changes() {
        let dir = std::env::temp_dir().join(format!("panelboss-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("panel.json");

        let mut app = App::default();
        edit(&mut app);
        app.file_path = Some(path.clone());
        assert!(app.save());
        assert!(!app.has_unsaved_changes());

        // Reopening the file gives a clean document with the same panel.
        let mut reopened = App::default();
        reopened.open_path(path);
        assert_eq!(reopened.doc.panel, app.doc.panel);
        assert!(!reopened.has_unsaved_changes());

        // A save that fails leaves the changes unsaved.
        edit(&mut app);
        app.file_path = Some(dir.join("no-such-folder").join("panel.json"));
        assert!(!app.save());
        assert!(app.has_unsaved_changes());
        assert!(app.error.is_some());

        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn theme_names_round_trip() {
        for theme in [egui::Theme::Dark, egui::Theme::Light] {
            assert_eq!(theme_from_str(theme_to_str(theme)), Some(theme));
        }
        assert_eq!(theme_from_str("sepia"), None);
    }
}
