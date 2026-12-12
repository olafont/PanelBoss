//! What each [`Action`] is called and looks like, and how the ribbon
//! arranges them.
//!
//! The ribbon, the command search, the window bar and the macOS menu bar all
//! describe a command through these and run it through [`crate::app::App::run`].

use eframe::egui;
use panelboss_core::MountingStyle;

use crate::app::{shortcuts, Action, Guide, Tool};
use crate::files::ExportFormat;
use crate::icons::Icon;

impl Action {
    /// Name under the tool in the ribbon, in menus and in the command search.
    pub fn name(self) -> &'static str {
        match self {
            Action::New => "New",
            Action::Open => "Open",
            Action::Save => "Save",
            Action::SaveAs => "Save As",
            Action::Export(ExportFormat::Svg) => "SVG",
            Action::Export(ExportFormat::Dxf) => "DXF",
            Action::Export(ExportFormat::Stp) => "STEP",
            Action::Undo => "Undo",
            Action::Redo => "Redo",
            Action::DeleteSelected => "Delete",
            Action::Nudge { .. } => "Nudge",
            Action::SetTool(tool) => tool.label(),
            Action::AutoMounting(MountingStyle::Holes) => "Auto Holes",
            Action::AutoMounting(MountingStyle::Slots) => "Auto Slots",
            Action::CheckMounting => "Check Mounting",
            Action::EditSelectedGauge => "Edit Gauge",
            Action::SelectIssue(_) => "Select",
            Action::ZoomIn => "Zoom In",
            Action::ZoomOut => "Zoom Out",
            Action::ResetView => "Actual Size",
            Action::Fit => "Fit",
            Action::SetTheme(Some(egui::Theme::Light)) => "Light",
            Action::SetTheme(Some(egui::Theme::Dark)) => "Dark",
            Action::SetTheme(None) => "System",
            Action::ToggleBrowser => "Browser",
            Action::ToggleProperties => "Properties",
            Action::ResetPanels => "Reset Panels",
            Action::ToggleGuide(Guide::Grid) => "Grid",
            Action::ToggleGuide(Guide::Rails) => "Rails",
            Action::ToggleGuide(Guide::HpTicks) => "HP Ticks",
            Action::ToggleGuide(Guide::Markers) => "Check Marks",
            Action::SearchCommands => "Search Commands",
            Action::About => "About",
            Action::Quit => "Quit",
        }
    }

    /// One line for the tooltip.
    pub fn hint(self) -> &'static str {
        match self {
            Action::New => "Start a new, blank panel",
            Action::Open => "Open a project",
            Action::Save => "Save the project",
            Action::SaveAs => "Save the project under a new name",
            Action::Export(ExportFormat::Svg) => {
                "Export an SVG drawing, for Inkscape, Illustrator and laser cutters"
            }
            Action::Export(ExportFormat::Dxf) => "Export a DXF drawing, for KiCad, CAD and CNC",
            Action::Export(ExportFormat::Stp) => "Export a 1 mm thick STEP solid, for 3D CAD",
            Action::Undo => "Undo the last change",
            Action::Redo => "Redo the change that was undone",
            Action::DeleteSelected => "Delete the selected feature",
            Action::Nudge { .. } => "Move the selected feature",
            Action::SetTool(Tool::Select) => "Select, move and resize features",
            Action::SetTool(Tool::RoundHole) => "Click on the panel to place a round hole",
            Action::SetTool(Tool::RectCutout) => "Drag on the panel to draw a rectangular cutout",
            Action::SetTool(Tool::MountingHole) => {
                "Click to place a mounting hole of the format's diameter"
            }
            Action::SetTool(Tool::MountingSlot) => {
                "Click to place an oblong mounting hole, for sideways play"
            }
            Action::SetTool(Tool::TextLabel) => "Click on the panel to place a label",
            Action::SetTool(Tool::Gauge) => "Set up a round or linear gauge scale",
            Action::AutoMounting(MountingStyle::Holes) => {
                "Replace the mounting holes with round holes where the standard puts them"
            }
            Action::AutoMounting(MountingStyle::Slots) => {
                "Replace the mounting holes with oblong slots at the standard positions"
            }
            Action::CheckMounting => {
                "Check the mounting holes against the standard, and fix what is wrong"
            }
            Action::EditSelectedGauge => "Change the selected gauge scale",
            Action::SelectIssue(_) => "Select the feature this check is about",
            Action::ZoomIn => "Zoom in",
            Action::ZoomOut => "Zoom out",
            Action::ResetView => "Show the panel at its starting size",
            Action::Fit => "Fit the whole panel in the view",
            Action::SetTheme(Some(egui::Theme::Light)) => "Use the light theme",
            Action::SetTheme(Some(egui::Theme::Dark)) => "Use the dark theme",
            Action::SetTheme(None) => "Follow the system theme",
            Action::ToggleBrowser => "Show or hide the browser panel",
            Action::ToggleProperties => "Show or hide the properties panel",
            Action::ResetPanels => "Put the panels back in their places",
            Action::ToggleGuide(Guide::Grid) => "Show or hide the 1 mm grid",
            Action::ToggleGuide(Guide::Rails) => {
                "Show or hide the strips that sit over the rails or rack posts"
            }
            Action::ToggleGuide(Guide::HpTicks) => "Show or hide the HP ticks along the edges",
            Action::ToggleGuide(Guide::Markers) => {
                "Show or hide the marks on features that fail a check"
            }
            Action::SearchCommands => "Find a command by name",
            Action::About => "About PanelBoss",
            Action::Quit => "Quit PanelBoss",
        }
    }

    pub fn icon(self) -> Icon {
        match self {
            Action::New => Icon::New,
            Action::Open => Icon::Folder,
            Action::Save => Icon::Save,
            Action::SaveAs => Icon::SaveAs,
            Action::Export(ExportFormat::Svg) => Icon::Svg,
            Action::Export(ExportFormat::Dxf) => Icon::Dxf,
            Action::Export(ExportFormat::Stp) => Icon::Step,
            Action::Undo => Icon::Undo,
            Action::Redo => Icon::Redo,
            Action::DeleteSelected => Icon::Trash,
            Action::Nudge { .. } | Action::SelectIssue(_) => Icon::Pointer,
            Action::SetTool(Tool::Select) => Icon::Pointer,
            Action::SetTool(Tool::RoundHole) => Icon::RoundHole,
            Action::SetTool(Tool::RectCutout) => Icon::RectCutout,
            Action::SetTool(Tool::MountingHole) => Icon::MountingHole,
            Action::SetTool(Tool::MountingSlot) => Icon::MountingSlot,
            Action::SetTool(Tool::TextLabel) => Icon::Text,
            Action::SetTool(Tool::Gauge) => Icon::Gauge,
            Action::AutoMounting(MountingStyle::Holes) => Icon::AutoHoles,
            Action::AutoMounting(MountingStyle::Slots) => Icon::AutoSlots,
            Action::CheckMounting => Icon::Check,
            Action::EditSelectedGauge => Icon::Pencil,
            Action::ZoomIn => Icon::ZoomIn,
            Action::ZoomOut => Icon::ZoomOut,
            Action::ResetView => Icon::OneToOne,
            Action::Fit => Icon::Fit,
            Action::SetTheme(Some(egui::Theme::Light)) => Icon::Sun,
            Action::SetTheme(Some(egui::Theme::Dark)) => Icon::Moon,
            Action::SetTheme(None) => Icon::Monitor,
            Action::ToggleBrowser => Icon::Sidebar,
            Action::ToggleProperties => Icon::SidebarRight,
            Action::ResetPanels => Icon::Reset,
            Action::ToggleGuide(Guide::Grid) => Icon::Grid,
            Action::ToggleGuide(Guide::Rails) => Icon::Rails,
            Action::ToggleGuide(Guide::HpTicks) => Icon::Ruler,
            Action::ToggleGuide(Guide::Markers) => Icon::Warning,
            Action::SearchCommands => Icon::Search,
            Action::About => Icon::Help,
            Action::Quit => Icon::Close,
        }
    }

    /// The command's key or shortcut, as text, if it has one.
    pub fn key(self, ctx: &egui::Context) -> Option<String> {
        let shortcut = match self {
            Action::SetTool(tool) => return Some(tool.key().name().to_owned()),
            Action::New => &shortcuts::NEW,
            Action::Open => &shortcuts::OPEN,
            Action::Save => &shortcuts::SAVE,
            Action::SaveAs => &shortcuts::SAVE_AS,
            Action::Undo => &shortcuts::UNDO,
            Action::Redo => &shortcuts::REDO,
            Action::SearchCommands => &shortcuts::SEARCH,
            Action::Quit => &shortcuts::QUIT,
            _ => return None,
        };
        Some(ctx.format_shortcut(shortcut))
    }

    /// The tooltip: the hint, with the key when there is one.
    pub fn tip(self, ctx: &egui::Context) -> String {
        match self.key(ctx) {
            Some(key) => format!("{} ({key})", self.hint()),
            None => self.hint().to_owned(),
        }
    }
}

/// A named group of tools in a ribbon tab. `more` holds its less used
/// commands, listed when the group's name is clicked.
pub struct Group {
    pub name: &'static str,
    pub tools: &'static [Action],
    pub more: &'static [Action],
}

pub struct Tab {
    pub name: &'static str,
    pub groups: &'static [Group],
}

const SVG: Action = Action::Export(ExportFormat::Svg);
const DXF: Action = Action::Export(ExportFormat::Dxf);
const STEP: Action = Action::Export(ExportFormat::Stp);
const LIGHT: Action = Action::SetTheme(Some(egui::Theme::Light));
const DARK: Action = Action::SetTheme(Some(egui::Theme::Dark));
const SYSTEM: Action = Action::SetTheme(None);
const GUIDES: [Action; 4] = [
    Action::ToggleGuide(Guide::Grid),
    Action::ToggleGuide(Guide::Rails),
    Action::ToggleGuide(Guide::HpTicks),
    Action::ToggleGuide(Guide::Markers),
];

pub const RIBBON: &[Tab] = &[
    Tab {
        name: "Panel",
        groups: &[
            Group {
                name: "Select",
                tools: &[Action::SetTool(Tool::Select)],
                more: &[Action::Undo, Action::Redo],
            },
            Group {
                name: "Create",
                tools: &[
                    Action::SetTool(Tool::RoundHole),
                    Action::SetTool(Tool::RectCutout),
                    Action::SetTool(Tool::TextLabel),
                    Action::SetTool(Tool::Gauge),
                ],
                more: &[
                    Action::SetTool(Tool::MountingHole),
                    Action::SetTool(Tool::MountingSlot),
                ],
            },
            Group {
                name: "Mounting",
                tools: &[
                    Action::SetTool(Tool::MountingHole),
                    Action::SetTool(Tool::MountingSlot),
                    Action::AutoMounting(MountingStyle::Holes),
                    Action::AutoMounting(MountingStyle::Slots),
                    Action::CheckMounting,
                ],
                more: &[Action::CheckMounting],
            },
            Group {
                name: "Modify",
                tools: &[Action::EditSelectedGauge, Action::DeleteSelected],
                more: &[Action::Undo, Action::Redo],
            },
        ],
    },
    Tab {
        name: "Inspect",
        groups: &[
            Group {
                name: "Check",
                tools: &[Action::CheckMounting],
                more: &[Action::ToggleGuide(Guide::Markers)],
            },
            Group {
                name: "Guides",
                tools: &GUIDES,
                more: &GUIDES,
            },
        ],
    },
    Tab {
        name: "Export",
        groups: &[
            Group {
                name: "Fabrication",
                tools: &[SVG, DXF, STEP],
                more: &[SVG, DXF, STEP],
            },
            Group {
                name: "Project",
                tools: &[Action::New, Action::Open, Action::Save, Action::SaveAs],
                more: &[Action::New, Action::Open, Action::Save, Action::SaveAs],
            },
        ],
    },
    Tab {
        name: "View",
        groups: &[
            Group {
                name: "Zoom",
                tools: &[
                    Action::ZoomOut,
                    Action::ZoomIn,
                    Action::Fit,
                    Action::ResetView,
                ],
                more: &[Action::Fit, Action::ResetView],
            },
            Group {
                name: "Panels",
                tools: &[Action::ToggleBrowser, Action::ToggleProperties],
                more: &[Action::ResetPanels],
            },
            Group {
                name: "Theme",
                tools: &[LIGHT, DARK, SYSTEM],
                more: &[LIGHT, DARK, SYSTEM],
            },
        ],
    },
];

/// A command found by the search, and where it lives in the ribbon.
pub struct SearchHit {
    pub action: Action,
    pub place: String,
}

/// Commands of the app that are not in the ribbon but can be searched.
const OTHER: &[Action] = &[Action::ResetPanels, Action::About];

/// The commands whose name contains `query`, in ribbon order. An empty
/// query lists them all.
pub fn search(query: &str) -> Vec<SearchHit> {
    let query = query.trim().to_lowercase();
    let mut hits: Vec<SearchHit> = Vec::new();
    let mut add = |action: Action, place: String| {
        let name = action.name().to_lowercase();
        let hint = action.hint().to_lowercase();
        let matches = query.is_empty() || name.contains(&query) || hint.contains(&query);
        if matches && !hits.iter().any(|h| h.action == action) {
            hits.push(SearchHit { action, place });
        }
    };
    for tab in RIBBON {
        for group in tab.groups {
            for &action in group.tools.iter().chain(group.more) {
                add(action, format!("{} › {}", tab.name, group.name));
            }
        }
    }
    for &action in OTHER {
        add(action, "App".to_owned());
    }
    // Names that match come before hints that match.
    hits.sort_by_key(|h| !h.action.name().to_lowercase().contains(&query));
    hits
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_finds_commands_by_name_then_by_hint() {
        let all = search("");
        assert!(all.len() > 20);

        let found = search("slot");
        assert_eq!(found[0].action, Action::SetTool(Tool::MountingSlot));
        assert_eq!(found[0].place, "Panel › Create");
        // "Auto Slots" matches by name too; hint-only matches come after.
        assert!(found
            .iter()
            .any(|h| h.action == Action::AutoMounting(MountingStyle::Slots)));

        assert!(search("no such command").is_empty());
    }

    #[test]
    fn every_ribbon_command_is_listed_once_in_search() {
        let all = search("");
        for (i, a) in all.iter().enumerate() {
            assert!(all[i + 1..].iter().all(|b| b.action != a.action));
        }
    }

    #[test]
    fn tool_commands_show_their_key() {
        let ctx = egui::Context::default();
        assert_eq!(
            Action::SetTool(Tool::RoundHole).key(&ctx).as_deref(),
            Some("H")
        );
        assert!(Action::Fit.key(&ctx).is_none());
        assert_eq!(
            Action::SetTool(Tool::Select).tip(&ctx),
            "Select, move and resize features (V)"
        );
    }
}
