<p align="center">
  <img src="crates/panelboss-app/assets/icon.png" width="160" alt="PanelBoss icon">
</p>

# PanelBoss

A desktop app for designing front panels for Eurorack modules and 19" rack equipment. Built in Rust.

You lay out holes, mounting slots, cutouts, labels and gauge scales on a canvas that shows the panel at real-world scale, in millimetres. PanelBoss knows the mechanical standards the panel has to fit, warns you when a design will not mount or cannot be made, and exports SVG, DXF and STEP files for laser cutting, CNC milling or 3D printing.

**[Read the manual](docs/MANUAL.md)** for everything the app does.

## Install and run

**[Download PanelBoss](https://github.com/olafont/PanelBoss/releases/latest)** for macOS, Windows or Linux from the releases page. The notes there explain how to get past the first-launch warning, since the downloads are not signed by Apple or Microsoft.

To build it yourself you need [Rust](https://rustup.rs). Then, from this folder:

```bash
cargo run --release -p panelboss-app                 # start with a blank panel
cargo run --release -p panelboss-app -- panel.json   # open a project
```

On macOS you can build a double-clickable app instead:

```bash
scripts/bundle-macos.sh    # -> target/bundle/PanelBoss.app
```

Drag `PanelBoss.app` to `/Applications` to install it. It is signed ad hoc and not notarised: it runs on the Mac that built it, and another Mac will ask for approval in System Settings › Privacy & Security.

PanelBoss is developed and tested on macOS. The Windows and Linux builds pass the automated tests but have not been tried by hand.

### In a browser

PanelBoss also builds to WebAssembly. With [Trunk](https://trunkrs.dev) and the `wasm32-unknown-unknown` target installed:

```bash
cd crates/panelboss-app
trunk serve --release    # or `trunk build --release` -> dist/
```

File handling differs by browser; see [The browser version](docs/MANUAL.md#the-browser-version) in the manual.

## A first panel

1. In **Properties** on the right, pick a format and, for Eurorack, a width in HP.
2. In the ribbon, click **Auto Holes** (or **Auto Slots**) to place the mounting holes where the standard puts them.
3. Press `H`, choose a diameter in Properties, and click on the panel to place holes for jacks, pots and LEDs.
4. Press `R` and drag to draw a rectangular cutout; press `T` to add a label; press `G` to add a gauge scale.
5. Watch **Checks** at the bottom. Click it to list the problems, and click one to select the feature it is about.
6. Save with `⌘S`, then pick a format in the ribbon's **Export** tab to write the fabrication file.

## What it does

- **Panel formats.** Eurorack 3U (Doepfer A-100), Eurorack 1U (Intellijel), 19" rack 1U, 2U and 3U (EIA-310), and custom sizes. Sizes and hole positions follow the published standards, not nominal figures.
- **Features.** Round holes with presets for common jacks, pots and LEDs; rectangular cutouts; mounting holes and slots; text labels; round and linear gauge scales.
- **Mounting.** Auto mounting places the holes or slots the standard calls for. Check mounting reports on the ones you have and can fix what is wrong.
- **Checks.** A live list of cuts that overlap, sit too close together, cross the panel edge or land on a rail, and of mounting holes that will not line up.
- **Snapping.** A 0.5 mm grid, plus guides to panel edges and to the centres of other features.
- **Export.** SVG, DXF (usable as a KiCad board outline) and a STEP solid.

Details, keyboard shortcuts, the project file format and known limits are in the [manual](docs/MANUAL.md).

## Development

The code is a Cargo workspace:

| Crate | Contents |
|---|---|
| `crates/panelboss-core` | panel model, mechanical standards, checks, undo/redo, snapping and the SVG/DXF/STEP exporters. No UI. |
| `crates/panelboss-app` | the app, built with [egui](https://github.com/emilk/egui) and eframe, for desktop and WebAssembly |

```bash
cargo test --workspace
cargo clippy --workspace --all-targets
```

To export all three formats without opening the app, and print the check results:

```bash
cargo run -p panelboss-core --example export -- panel.json [out-dir]
```

How the exporters are tested:

- **Reference files.** `crates/panelboss-core/tests/fixtures` holds a set of panels with their expected SVG, DXF and STEP output, compared byte for byte. PanelBoss began as a browser app, and these files pin the output so exports stay consistent with the ones it made. `tests/slots` does the same for mounting slots.
- **STEP orientation.** `tests/step_orientation.rs` reads each exported solid back and checks that its faces and loops are oriented as ISO 10303-42 requires. Byte comparison cannot show that, and most CAD programs repair bad orientation silently.

After an intended change to exporter output, regenerate the reference files and review the diff:

```bash
UPDATE_SNAPSHOTS=1 cargo test -p panelboss-core --test golden --test slots
```

The interface is set in IBM Plex Sans and IBM Plex Mono, bundled in `crates/panelboss-app/assets/fonts/ibm-plex` under the SIL Open Font License 1.1 (see `OFL.txt` there).

The app icon is drawn in `crates/panelboss-app/assets/icon.svg`. After editing it, render `icon.png` at 1024 × 1024 with a transparent background, using a renderer that supports SVG gradients and patterns (a browser does; ImageMagick's built-in one does not).

## License

Copyright © 2026 Olivier Lafont.

PanelBoss is free software, released under the [GNU General Public License](LICENSE), version 3 or (at your option) any later version. It comes with no warranty.
