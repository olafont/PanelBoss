# PanelBoss manual

PanelBoss is a tool for designing front panels for Eurorack modules and 19" rack equipment. This manual covers everything the app does. For installing and building it, see the [README](../README.md).

## Contents

1. [The window](#the-window)
2. [A first panel](#a-first-panel)
3. [Panel formats](#panel-formats)
4. [Tools](#tools)
5. [Selecting, moving and editing](#selecting-moving-and-editing)
6. [Gauge scales](#gauge-scales)
7. [Mounting holes](#mounting-holes)
8. [Checks](#checks)
9. [Snapping](#snapping)
10. [Moving around the canvas](#moving-around-the-canvas)
11. [Files](#files)
12. [Export](#export)
13. [The browser version](#the-browser-version)
14. [Keyboard shortcuts](#keyboard-shortcuts)
15. [Project file format](#project-file-format)
16. [Known limits](#known-limits)

## The window

- **Header** (top): Open, Save and Save As…, the document name and panel size, Undo and Redo, the Light / Dark switch, zoom controls and Export.
- **Tools** (left): the seven tools, each with its key. The active tool's options, such as hole diameter presets, appear below the list.
- **Canvas** (centre): the panel, drawn at real-world scale in millimetres. The shaded strips show where the panel sits over the rails or rack posts, where nothing with a body behind the panel can go.
- **Panel** (right, top): the panel format, width and height, the feature count, and the Auto mounting and Check mounting buttons.
- **Properties** (right, middle): the position and size of the selected feature.
- **Checks** (right, bottom): the list of problems found in the current design.

A feature is anything you place on the panel: a hole, a mounting slot, a cutout, a label or a gauge scale.

## A first panel

1. In the **Panel** section, pick a format with **Spec** and, for Eurorack, a width in HP.
2. Click **Auto mounting → Holes** (or **Slots**) to place the mounting holes where the standard puts them.
3. Press `H`, choose a diameter on the left, and click on the panel to place holes for jacks, pots and LEDs.
4. Press `R` and drag to draw a rectangular cutout. Press `T` to add a label. Press `G` to add a gauge scale.
5. Watch the **Checks** list. Click an entry to select the feature it is about.
6. Save with `⌘S`, then use **Export** in the header to write the fabrication file.

## Panel formats

Sizes follow the published mechanical standards rather than nominal ones.

| Format | Source | What it sets |
|---|---|---|
| Eurorack 3U | [Doepfer A-100](https://www.doepfer.de/a100_man/a100m_e.htm) | 128.5 mm height; real panel widths (8 HP is 40.3 mm, not 40.64); 3.2 mm holes 3 mm from top and bottom, on the 5.08 mm grid starting 7.5 mm from the left |
| Eurorack 1U | [Intellijel 1U](https://intellijel.com/support/1u-technical-specifications/) | 39.65 mm height, same hole rules |
| 19" Rack 1U / 2U / 3U | EIA-310 | 482.6 mm wide; height n × 44.45 − 0.79 mm; holes 465.14 mm apart on the 5/8–5/8–1/2 inch pattern |
| Custom | — | any width and height |

Changing the format sets the width and height to that format's standard size. Changing the format or the width keeps the features you have placed, so check the mounting holes afterwards: positions that were standard for the old size may not be for the new one.

Pulp Logic 1U tiles, which use a different height from Intellijel 1U, are not included.

## Tools

| Tool | Key | How to use |
|---|---|---|
| Select | `V` | Click to select a feature. Drag to move it. Drag a blue handle to resize it. |
| Round Hole | `H` | Click to place. Choose a preset (3.5 mm and 6.35 mm jacks, Alpha 9 mm and 16 mm pots, 3 mm and 5 mm LEDs) or enter a diameter. |
| Rect Cutout | `R` | Click and drag to draw a rectangular cutout. |
| Mounting Hole | `M` | Click to place a mounting hole of the diameter the panel format calls for, drawn with a crosshair. |
| Mounting Slot | `S` | Click to place an oblong mounting hole that gives sideways play: 5.2 × 3.2 mm on Eurorack, 10.5 × 6.5 mm on 19" racks. |
| Text Label | `T` | Click to place a label. Edit its text and font size in the Properties panel. |
| Gauge Scale | `G` | Opens the gauge dialog. See [Gauge scales](#gauge-scales). |

Round holes, mounting holes, mounting slots and rectangular cutouts are *cuts*: they go through the panel and appear in every export. Labels and gauges are *markings*: they are exported to SVG and DXF for printing or engraving, and left out of the STEP solid.

## Selecting, moving and editing

- Click a feature with the Select tool to select it. Click empty canvas to deselect.
- Drag a selected feature to move it. Drag a blue handle to resize it.
- The arrow keys move the selected feature by 0.5 mm. Hold `Shift` for 0.1 mm, or `⌘` / `Ctrl` for 5 mm.
- The **Properties** panel shows the selected feature's type, its X and Y, and its size (diameter, or width and height, or text and font size). Type a value to set it exactly. X and Y are the feature's centre, in millimetres from the panel's top-left corner.
- `Delete` or `Backspace` removes the selected feature.
- `⌘Z` undoes and `⌘⇧Z` redoes, up to 50 steps.

## Gauge scales

A gauge scale is a set of tick marks with optional numbers, for the dial around a pot or the scale beside a slider.

Press `G` to open the dialog. It sets:

- **Shape of scale**: Round or Linear.
- **Radius** (round) or **Length** (linear).
- **Starting angle** and **End angle** (round scales only).
- **Number of tick marks** and their length.
- **Number of sub tick marks** between each pair of main ticks, and their length.
- **Plot baseline**: draw the arc or line the ticks stand on.
- **Add labeling**: number the main ticks, from an **Initial value** in steps of **Increment**, with a **Label spacing** from the ticks and a **Text size**. **Rotate text** turns each number to follow a round scale.

Click **OK** and the gauge appears at the centre of the panel. Drag it into position, usually centred on the hole it belongs to; it will snap to the hole's centre.

To change a gauge, select it and press `G` again.

## Mounting holes

### Auto mounting

**Auto mounting → Holes** or **Slots** replaces the existing mounting holes and slots with new ones at the standard positions for the panel format.

On Eurorack it places four from 6 HP, one near each corner, and two on narrower panels. Doepfer only asks for four from 10 HP, but a panel held on one side can twist. On a 19" rack panel it places two on each post for every rack unit of height. On a Custom panel, which has no standard, it places 3 mm holes 5 mm in from each corner.

Slots give the panel sideways play, which helps when it sits between neighbours of slightly different widths. Where a slot would leave too thin a wall to the panel edge, as on the narrowest panels, a round hole is placed instead.

### Check mounting

**Check mounting** opens a report on the mounting holes and slots, measured against the panel format's standard, with a pass or fail verdict. It shows:

- for each hole or slot, whether it is where the rail or rack post has a thread, and whether the screw fits through it;
- for each rail or post, whether it has enough of them: on Eurorack, one per rail below 10 HP and two from 10 HP; on a 19" rack, two per post.

Problems are listed first. Click a line to select that hole on the canvas.

### Fix problems

When something is wrong, **Fix problems** in the report repairs it, changing as little as it can:

- a hole that is off position moves to the nearest standard position;
- a hole too small for the screw is widened;
- a hole that lands on top of another is removed;
- missing holes are added.

The report then lists what it changed. One undo takes all of it back.

A Custom panel has no standard, so there is nothing to check or fix.

## Checks

The **Checks** list is recomputed as you work. It flags:

- cuts that are outside the panel or cross its edge
- cuts that overlap, or leave less than 0.7 mm of material between them or to the edge
- cuts that sit over a rail or rack post
- mounting holes and slots that are not at a standard position or are too small for the screw, and rails or rack posts with too few of them
- panel widths and heights that are off-standard
- labels and gauges that are off the panel

Errors are things that cannot be made or will not fit. Warnings are things that may be intended. Click an entry to select the feature it is about.

Nothing stops you exporting a panel that has errors.

## Snapping

Everything snaps to a 0.5 mm grid. While you place or move a feature, a blue guide line appears when it lines up with a panel edge or the centre of another feature, and the feature snaps to it. X and Y snap independently, so you can align on one axis at a time.

For a position off the grid, type it in the Properties panel or nudge with `Shift` + arrow.

## Moving around the canvas

| Action | Input |
|---|---|
| Pan | Two-finger scroll (trackpad) or mouse wheel |
| Pan by dragging | Hold `Space`, then drag |
| Zoom | Pinch (trackpad) or `⌘` / `Ctrl` + scroll |
| Zoom in steps | **−** and **+** in the header |
| Reset view | **1:1** in the header |

## Files

Projects are JSON files. **Open**, **Save** and **Save As…** are in the header and, on macOS, in the File menu.

- A `*` after the document name means there are unsaved changes.
- Opening another project, closing the window or quitting with unsaved changes asks whether to save first.
- A new document is called `untitledPanel`. The name follows the file you open or save to, and is the default file name for exports.
- The **Light** / **Dark** button switches theme. The app follows the system theme until you pick one, then remembers your choice and the window placement.

To open a project from the command line, pass its path: `panelboss panel.json`.

## Export

**Export** in the header writes a fabrication file:

| Format | Use | Contents |
|---|---|---|
| SVG | Inkscape, Illustrator, laser cutters | group `cut` (outline, holes, slots, cutouts) and group `silk` (labels, gauges) |
| DXF | KiCad, Fusion 360, AutoCAD, CNC | layer `User.1` (outline, holes, slots, cutouts) and layer `User.2` (labels, gauges) |
| STP | 3D CAD, 3D printing | a 1 mm thick solid with every hole, slot and cutout cut through; labels and gauges are left out |

All three are in millimetres.

In DXF, the panel outline, each rectangular cutout and each mounting slot is a single closed `LWPOLYLINE`, so the file can be used directly as a KiCad board outline.

The STEP solid is 1 mm thick whatever your material. Change the thickness in your CAD program if you need the real one.

To export all three formats without opening the app, and print the check results:

```bash
cargo run -p panelboss-core --example export -- panel.json [out-dir]
```

## The browser version

PanelBoss can also run in a web browser (see the README for how to build it). It is the same app, with these differences:

- In Chrome and Edge, Open, Save and Export use the system file dialogs, and Save writes back to the file you opened or last saved to.
- Safari and Firefox do not let web pages do that. There, Open uses the browser's file chooser, and Save and Export download the file to your downloads folder.
- There is no menu bar.
- Closing the tab does not ask about unsaved changes.

## Keyboard shortcuts

| Shortcut | Action |
|---|---|
| `V` `H` `R` `M` `S` `T` `G` | Activate tool |
| `⌘Z` / `Ctrl+Z` | Undo (50 steps) |
| `⌘⇧Z` / `Ctrl+Y` | Redo |
| `⌘O` / `Ctrl+O` | Open project |
| `⌘S` / `Ctrl+S` | Save project |
| `⌘⇧S` / `Ctrl+Shift+S` | Save project as… |
| `⌘Q` / `Ctrl+Q` | Quit |
| `Delete` / `Backspace` | Delete selected feature |
| Arrow keys | Move selected feature by 0.5 mm |
| `Shift` + arrow | Move selected feature by 0.1 mm |
| `⌘` / `Ctrl` + arrow | Move selected feature by 5 mm |
| `Space` + drag | Pan |

Tool keys, undo and the arrow keys stand down while you are typing in a text field.

On macOS the same commands are in the menu bar: **PanelBoss** (About, Hide, Quit), **File** (Open, Save, Save As, Export), **Edit** (Undo, Redo, Delete Selected), **Panel** (Auto Mounting, Check Mounting), **View** (zoom) and **Window**.

## Project file format

A project is a JSON file. All measurements are millimetres from the panel's top-left corner, with Y pointing down:

```json
{
  "spec": "eurorack_3u",
  "width": 40.3,
  "height": 128.5,
  "features": [
    { "id": "a1", "type": "mounting_hole", "x": 7.5, "y": 3.0, "diameter": 3.2 },
    { "id": "b2", "type": "round_hole", "x": 20.0, "y": 60.0, "diameter": 6.35 },
    { "id": "c3", "type": "rect_cutout", "x": 20.0, "y": 30.0, "width": 12.0, "height": 8.0 },
    { "id": "d4", "type": "text_label", "x": 20.0, "y": 70.0, "text": "OUT", "fontSize": 3.0 }
  ]
}
```

- `spec` is one of `eurorack_3u`, `eurorack_1u`, `rack_1u`, `rack_2u`, `rack_3u` or `custom`.
- Feature types are `round_hole`, `mounting_hole`, `mounting_slot`, `rect_cutout`, `text_label` and `gauge`.
- `x` and `y` are always the feature's centre.
- `id` only has to be unique within the file.

## Known limits

- A cut that crosses the panel edge is flagged by the checks, but STEP export still writes it as if it were inside the panel, which gives an invalid solid.
- The DXF files open in KiCad and other tolerant readers. Strict readers such as `ezdxf` reject them, because the entities lack subclass markers.
- The 0.7 mm minimum wall, the slot sizes and the 6.5 mm rack hole are common practice, not part of the standards listed above.
- On macOS, **Quit** from the Dock icon exits without asking about unsaved changes. Quit from the menu bar or with `⌘Q` asks.
- Double-clicking a project file in Finder does not open it in PanelBoss.
- PanelBoss is developed and tested on macOS. The Windows and Linux builds pass the automated tests but have not been tried by hand.
