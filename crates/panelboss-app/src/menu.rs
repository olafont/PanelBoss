//! The macOS menu bar.
//!
//! winit's default menu is turned off (see `main.rs`), because its Quit item
//! terminates the process without giving the app a chance to ask about
//! unsaved changes. This builds the app's own menu instead. Every item that
//! does something in the app is sent back to it as an [`Action`]; Quit is an
//! ordinary item, so it goes through the unsaved-changes prompt.
//!
//! There is no Cut/Copy/Paste and no shortcut on Undo/Redo on purpose: a menu
//! shortcut swallows the key press before the window sees it, which would
//! take those keys away from text fields. egui handles them itself.

use std::sync::mpsc::{channel, Receiver};

use eframe::egui;
use muda::accelerator::{Accelerator, Code, Modifiers};
use muda::{AboutMetadata, Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};
use panelboss_core::MountingStyle;

use crate::app::{Action, APP_NAME};
use crate::files::ExportFormat;

/// `(menu, title, shortcut, action)`.
type Item = (
    &'static str,
    &'static str,
    Option<(Modifiers, Code)>,
    Action,
);

/// The menu items that map to an app action, in menu order. A title of `-`
/// is a separator; its action is ignored.
const ITEMS: &[Item] = &[
    (
        "File",
        "New",
        Some((Modifiers::SUPER, Code::KeyN)),
        Action::New,
    ),
    (
        "File",
        "Open…",
        Some((Modifiers::SUPER, Code::KeyO)),
        Action::Open,
    ),
    ("File", "-", None, Action::Open),
    (
        "File",
        "Save",
        Some((Modifiers::SUPER, Code::KeyS)),
        Action::Save,
    ),
    (
        "File",
        "Save As…",
        Some((Modifiers::SUPER.union(Modifiers::SHIFT), Code::KeyS)),
        Action::SaveAs,
    ),
    ("File", "-", None, Action::Open),
    (
        "File",
        "Export SVG…",
        None,
        Action::Export(ExportFormat::Svg),
    ),
    (
        "File",
        "Export DXF…",
        None,
        Action::Export(ExportFormat::Dxf),
    ),
    (
        "File",
        "Export STEP…",
        None,
        Action::Export(ExportFormat::Stp),
    ),
    ("Edit", "Undo", None, Action::Undo),
    ("Edit", "Redo", None, Action::Redo),
    ("Edit", "-", None, Action::Open),
    ("Edit", "Delete Selected", None, Action::DeleteSelected),
    (
        "Panel",
        "Auto Mounting Holes",
        None,
        Action::AutoMounting(MountingStyle::Holes),
    ),
    (
        "Panel",
        "Auto Mounting Slots",
        None,
        Action::AutoMounting(MountingStyle::Slots),
    ),
    ("Panel", "-", None, Action::Open),
    ("Panel", "Check Mounting…", None, Action::CheckMounting),
    ("View", "Zoom In", None, Action::ZoomIn),
    ("View", "Zoom Out", None, Action::ZoomOut),
    ("View", "Fit Panel", None, Action::Fit),
    ("View", "Actual Size", None, Action::ResetView),
    ("View", "-", None, Action::Open),
    ("View", "Browser", None, Action::ToggleBrowser),
    ("View", "Properties", None, Action::ToggleProperties),
];

const QUIT_ID: &str = "quit";

pub struct AppMenu {
    /// Kept alive for as long as the app runs; dropping it removes the menu.
    _menu: Menu,
    events: Receiver<Action>,
}

impl AppMenu {
    /// Build the menu bar and install it. Must run on the main thread, once
    /// the application exists (eframe's app creator is such a place).
    pub fn install(ctx: &egui::Context) -> Result<Self, muda::Error> {
        // PanelBoss has one window. Without this, macOS adds "Show Tab Bar"
        // and "Show All Tabs" to the View menu.
        if let Some(main_thread) = objc2::MainThreadMarker::new() {
            objc2_app_kit::NSWindow::setAllowsAutomaticWindowTabbing(false, main_thread);
        }

        let menu = Menu::new();

        // The application menu. macOS shows the app's name as its title.
        let about = AboutMetadata {
            name: Some(APP_NAME.to_string()),
            version: Some(env!("CARGO_PKG_VERSION").to_string()),
            ..Default::default()
        };
        let quit = MenuItem::with_id(
            QUIT_ID,
            format!("Quit {APP_NAME}"),
            true,
            Some(Accelerator::new(Some(Modifiers::SUPER), Code::KeyQ)),
        );
        let app_menu = Submenu::with_items(
            APP_NAME,
            true,
            &[
                &PredefinedMenuItem::about(None, Some(about)),
                &PredefinedMenuItem::separator(),
                &PredefinedMenuItem::hide(None),
                &PredefinedMenuItem::hide_others(None),
                &PredefinedMenuItem::show_all(None),
                &PredefinedMenuItem::separator(),
                &quit,
            ],
        )?;
        menu.append(&app_menu)?;

        // The app's own menus, from the table.
        let mut current: Option<(&str, Submenu)> = None;
        for (index, &(menu_name, title, shortcut, _)) in ITEMS.iter().enumerate() {
            if current.as_ref().map(|(name, _)| *name) != Some(menu_name) {
                let submenu = Submenu::new(menu_name, true);
                menu.append(&submenu)?;
                current = Some((menu_name, submenu));
            }
            let Some((_, submenu)) = &current else {
                continue;
            };
            if title == "-" {
                submenu.append(&PredefinedMenuItem::separator())?;
            } else {
                let accelerator = shortcut.map(|(mods, key)| Accelerator::new(Some(mods), key));
                submenu.append(&MenuItem::with_id(
                    index.to_string(),
                    title,
                    true,
                    accelerator,
                ))?;
            }
        }

        let window = Submenu::with_items(
            "Window",
            true,
            &[
                &PredefinedMenuItem::minimize(None),
                &PredefinedMenuItem::maximize(None),
                &PredefinedMenuItem::separator(),
                &PredefinedMenuItem::bring_all_to_front(None),
            ],
        )?;
        menu.append(&window)?;

        menu.init_for_nsapp();
        window.set_as_windows_menu_for_nsapp();

        // Menu clicks arrive outside egui's frame loop: queue the action and
        // wake the app so it runs.
        let (sender, events) = channel();
        let ctx = ctx.clone();
        MenuEvent::set_event_handler(Some(move |event: MenuEvent| {
            if let Some(action) = action_for(event.id.as_ref()) {
                let _ = sender.send(action);
                ctx.request_repaint();
            }
        }));

        Ok(Self {
            _menu: menu,
            events,
        })
    }

    /// The actions chosen from the menu since the last call.
    pub fn take_actions(&self) -> Vec<Action> {
        self.events.try_iter().collect()
    }
}

fn action_for(id: &str) -> Option<Action> {
    if id == QUIT_ID {
        return Some(Action::Quit);
    }
    let (_, title, _, action) = ITEMS.get(id.parse::<usize>().ok()?)?;
    (*title != "-").then_some(*action)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_ids_map_to_their_actions() {
        assert_eq!(action_for(QUIT_ID), Some(Action::Quit));
        for (index, &(_, title, _, action)) in ITEMS.iter().enumerate() {
            let expected = (title != "-").then_some(action);
            assert_eq!(action_for(&index.to_string()), expected, "{title}");
        }
        assert_eq!(action_for("999"), None);
        assert_eq!(action_for("about"), None);
    }

    #[test]
    fn every_menu_starts_with_a_real_item_and_shortcuts_are_unique() {
        let mut seen_menus: Vec<&str> = Vec::new();
        let mut shortcuts = Vec::new();
        for &(menu, title, shortcut, _) in ITEMS {
            if !seen_menus.contains(&menu) {
                assert_ne!(title, "-", "{menu} starts with a separator");
                seen_menus.push(menu);
            }
            if let Some(shortcut) = shortcut {
                assert!(!shortcuts.contains(&shortcut), "{title} reuses a shortcut");
                shortcuts.push(shortcut);
            }
        }
        assert_eq!(seen_menus, ["File", "Edit", "Panel", "View"]);
    }
}
