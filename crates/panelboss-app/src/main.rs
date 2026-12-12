// Don't open a console window alongside the app on Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod canvas;
mod commands;
mod files;
mod gauge_dialog;
mod icons;
#[cfg(target_os = "macos")]
mod menu;
mod mounting_dialog;
mod theme;
mod ui;

/// The app icon, drawn in `assets/icon.svg` and rendered to `assets/icon.png`.
#[cfg(not(target_arch = "wasm32"))]
pub const ICON_PNG: &[u8] = include_bytes!("../assets/icon.png");

#[cfg(not(target_arch = "wasm32"))]
use eframe::egui;

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("PanelBoss")
        .with_inner_size([1280.0, 860.0])
        .with_min_inner_size([900.0, 560.0])
        .with_icon(app_icon());
    // The app draws its own bar in place of the title bar. On macOS the
    // content runs under a transparent title bar, which keeps the traffic
    // lights; elsewhere the OS frame stays.
    if cfg!(target_os = "macos") {
        viewport = viewport
            .with_fullsize_content_view(true)
            .with_title_shown(false)
            .with_titlebar_shown(false);
    }
    let options = eframe::NativeOptions {
        viewport,
        event_loop_builder: Some(Box::new(configure_event_loop)),
        ..Default::default()
    };
    eframe::run_native(
        "PanelBoss",
        options,
        Box::new(|cc| Ok(Box::new(app::App::new(cc)))),
    )
}

/// In a browser: draw into the page's `<canvas id="panelboss">`.
#[cfg(target_arch = "wasm32")]
fn main() {
    use eframe::wasm_bindgen::JsCast as _;

    wasm_bindgen_futures::spawn_local(async {
        let canvas = eframe::web_sys::window()
            .and_then(|window| window.document())
            .and_then(|document| document.get_element_by_id("panelboss"))
            .and_then(|element| {
                element
                    .dyn_into::<eframe::web_sys::HtmlCanvasElement>()
                    .ok()
            })
            .expect("the page has a <canvas id=\"panelboss\">");
        eframe::WebRunner::new()
            .start(
                canvas,
                eframe::WebOptions::default(),
                Box::new(|cc| Ok(Box::new(app::App::new(cc)))),
            )
            .await
            .expect("PanelBoss starts");
    });
}

/// The app icon, drawn in `assets/icon.svg` and rendered to `assets/icon.png`.
/// Shown in the Dock on macOS and on the window and taskbar elsewhere.
#[cfg(not(target_arch = "wasm32"))]
fn app_icon() -> egui::IconData {
    eframe::icon_data::from_png_bytes(ICON_PNG).expect("the bundled icon is a valid PNG")
}

/// On macOS, winit's default menu bar has a Quit item that terminates the
/// process on the spot, so ⌘Q would never reach the app and unsaved changes
/// would be lost without a prompt. Without that menu, ⌘Q arrives as an
/// ordinary key press and the app handles it (see `shortcuts::QUIT`).
#[cfg(target_os = "macos")]
fn configure_event_loop(builder: &mut eframe::EventLoopBuilder<eframe::UserEvent>) {
    use winit::platform::macos::EventLoopBuilderExtMacOS;
    builder.with_default_menu(false);
}

#[cfg(not(any(target_os = "macos", target_arch = "wasm32")))]
fn configure_event_loop(_builder: &mut eframe::EventLoopBuilder<eframe::UserEvent>) {}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    #[test]
    fn bundled_icon_decodes() {
        let icon = super::app_icon();
        assert_eq!((icon.width, icon.height), (1024, 1024));
        // Transparent outside the rounded tile, opaque inside it.
        let alpha = |x: u32, y: u32| icon.rgba[((y * icon.width + x) * 4 + 3) as usize];
        assert_eq!(alpha(2, 2), 0);
        assert_eq!(alpha(512, 512), 255);
    }
}
