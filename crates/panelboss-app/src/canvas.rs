//! The drawing surface: painting the panel and its features, pan and zoom,
//! and the mouse interaction for each tool.
//!
//! Mouse handling is split from egui (`mouse_down` / `mouse_drag` / `mouse_up`
//! / `hover` take plain positions) so it can be tested without a window.

use eframe::egui::epaint::TextShape;
use eframe::egui::{
    pos2, vec2, Align2, Color32, CursorIcon, FontId, Key, Painter, Pos2, Rect, Sense, Shape,
    Stroke, StrokeKind, Ui, Vec2,
};
use panelboss_core::checks::{worst_by_feature, Severity};
use panelboss_core::gauge::{label_value, sub_tick_fracs, tick_fracs, MIN_SWEEP_DEG};
use panelboss_core::snapping::smart_snap;
use panelboss_core::specs::DEFAULT_SCALE;
use panelboss_core::standards::{Zone, HP_MM};
use panelboss_core::{Feature, Gauge, GaugeShape, TextLabel};

use crate::app::{App, Tool};

/// Gap between the cards and the panel at zero pan.
const PADDING: f32 = 30.0;
/// Space kept around the panel when it is fitted to the view.
pub const FIT_MARGIN: f32 = 28.0;
const ANCHOR_PX: f32 = 7.0;
/// How close (in screen points) the cursor must be to an edge or feature centre to snap to it.
const SNAP_PX: f32 = 10.0;
/// Slack around features when clicking them.
const HIT_TOLERANCE: f32 = 7.0;
/// Slack around resize handles; smaller, so a handle doesn't swallow a small hole.
const ANCHOR_TOLERANCE: f32 = 4.0;
pub const MIN_ZOOM: f32 = 0.1;
pub const MAX_ZOOM: f32 = 20.0;

/// The interface's one blue, in the shade made for dark surfaces: the panel
/// is drawn dark in both themes.
fn accent() -> Color32 {
    crate::theme::palette(true).accent
}

const CUT_FILL: Color32 = Color32::from_rgb(0x08, 0x08, 0x08);
const CUT_STROKE: Color32 = Color32::from_rgb(0x77, 0x77, 0x77);
const PANEL_FILL: Color32 = Color32::from_rgb(0x1e, 0x1e, 0x1e);
const PANEL_STROKE: Color32 = Color32::from_rgb(0x4a, 0x4a, 0x4a);
const LABEL_COLOR: Color32 = Color32::from_rgb(0xbb, 0xbb, 0xbb);
const GAUGE_COLOR: Color32 = Color32::from_rgb(0x88, 0x88, 0x88);

/// Colour for a design-rule check result, on the canvas and in the checks list.
pub fn severity_color(severity: Severity) -> Color32 {
    match severity {
        Severity::Error => Color32::from_rgb(0xec, 0x5b, 0x5b),
        Severity::Warning => Color32::from_rgb(0xf0, 0xa8, 0x32),
        Severity::Info => Color32::from_gray(0x80),
    }
}

/// Measures a line of monospace text: `(text, font size in points) -> size`.
/// Injected so hit-testing works the same with real fonts and in tests.
pub type Measure<'a> = &'a dyn Fn(&str, f32) -> Vec2;

/// Mapping between panel millimetres and screen points.
#[derive(Debug, Clone, Copy)]
pub struct Xf {
    /// Screen position of the panel's top-left corner.
    pub origin: Pos2,
    /// Screen points per mm.
    pub scale: f32,
}

impl Xf {
    pub fn to_screen(self, x: f64, y: f64) -> Pos2 {
        pos2(
            self.origin.x + x as f32 * self.scale,
            self.origin.y + y as f32 * self.scale,
        )
    }

    pub fn to_mm(self, p: Pos2) -> (f64, f64) {
        (
            ((p.x - self.origin.x) / self.scale) as f64,
            ((p.y - self.origin.y) / self.scale) as f64,
        )
    }

    fn len(self, mm: f64) -> f32 {
        mm as f32 * self.scale
    }

    fn snap_threshold_mm(self) -> f64 {
        (SNAP_PX / self.scale) as f64
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Anchor {
    CircleEdge,
    RectTopLeft,
    RectTopRight,
    RectBottomLeft,
    RectBottomRight,
    /// The handle at a text label's corner; dragging it moves the label.
    TextMove,
}

impl Anchor {
    fn cursor(self) -> CursorIcon {
        match self {
            Anchor::CircleEdge => CursorIcon::ResizeHorizontal,
            Anchor::RectTopLeft | Anchor::RectBottomRight => CursorIcon::ResizeNwSe,
            Anchor::RectTopRight | Anchor::RectBottomLeft => CursorIcon::ResizeNeSw,
            Anchor::TextMove => CursorIcon::Grab,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Drag {
    /// Moving a feature; the offset is from its position to the grab point, in mm.
    Move {
        id: String,
        offset_x: f64,
        offset_y: f64,
    },
    Resize {
        id: String,
        anchor: Anchor,
    },
}

#[derive(Debug, Clone, PartialEq)]
enum Hit {
    Anchor(String, Anchor),
    Feature(String),
}

/// A rectangular cutout being dragged out, in mm.
#[derive(Debug, Clone, Copy, PartialEq)]
struct RectDraft {
    x1: f64,
    y1: f64,
    x2: f64,
    y2: f64,
}

#[derive(Debug, Default)]
pub struct CanvasState {
    /// The mouse button went down on the canvas and is still held.
    pressed: bool,
    drag: Option<Drag>,
    /// Whether the current drag has recorded its undo step yet. It is recorded
    /// on the first real change, so a plain click leaves no undo step behind.
    drag_undo_pushed: bool,
    rect_draft: Option<RectDraft>,
    /// mm positions of the vertical / horizontal snap guides, when shown.
    snap_hint: (Option<f64>, Option<f64>),
    /// Space-drag panning: (pan, pointer position) when it started.
    pan_drag: Option<(Vec2, Pos2)>,
    /// Cursor position in mm, for the readout in the bottom bar.
    pub(crate) cursor_mm: Option<(f64, f64)>,
    /// Whether the pointer is over the panel view, not over a card.
    pub(crate) hovered: bool,
}

// ---------------------------------------------------------------------------
// Feature geometry on screen (shared by painting and hit-testing)
// ---------------------------------------------------------------------------

/// Font size in screen points for text `mm` tall. Clamped so extreme zoom
/// levels neither vanish nor ask the font atlas for enormous glyphs.
fn font_px(mm: f64, scale: f32) -> f32 {
    (mm as f32 * scale).clamp(1.0, 400.0)
}

/// How far below the label's anchor point the bottom of its text box sits, as
/// a fraction of the font size. The label's (x, y) is the text baseline.
const BASELINE_DROP: f32 = 0.22;

fn label_rect(t: &TextLabel, xf: Xf, measure: Measure) -> Rect {
    let px = font_px(t.font_size, xf.scale);
    let size = measure(&t.text, px);
    let width = size.x.max(8.0); // keep an empty label clickable
    let base = xf.to_screen(t.x, t.y);
    Rect::from_min_size(
        pos2(base.x - width / 2.0, base.y + BASELINE_DROP * px - size.y),
        vec2(width, size.y),
    )
}

fn cutout_rect(x: f64, y: f64, width: f64, height: f64, xf: Xf) -> Rect {
    Rect::from_center_size(xf.to_screen(x, y), vec2(xf.len(width), xf.len(height)))
}

fn corner_anchors(rect: Rect) -> Vec<(Pos2, Anchor)> {
    vec![
        (rect.left_top(), Anchor::RectTopLeft),
        (rect.right_top(), Anchor::RectTopRight),
        (rect.left_bottom(), Anchor::RectBottomLeft),
        (rect.right_bottom(), Anchor::RectBottomRight),
    ]
}

/// Outline of a rectangle with fully rounded ends on its short sides.
pub fn stadium(rect: Rect) -> Vec<Pos2> {
    const STEPS: usize = 16; // per rounded end
    let r = rect.width().min(rect.height()) / 2.0;
    // The two end centres, and the angle at which the first end's arc starts
    // (screen angles: 0 = right, a quarter-turn = down).
    let (first, second, start) = if rect.width() >= rect.height() {
        let y = rect.center().y;
        (
            pos2(rect.right() - r, y),
            pos2(rect.left() + r, y),
            -std::f32::consts::FRAC_PI_2,
        )
    } else {
        let x = rect.center().x;
        (pos2(x, rect.bottom() - r), pos2(x, rect.top() + r), 0.0)
    };
    let half_turn = |centre: Pos2, from: f32| {
        (0..=STEPS).map(move |i| {
            let a = from + std::f32::consts::PI * i as f32 / STEPS as f32;
            centre + r * vec2(a.cos(), a.sin())
        })
    };
    half_turn(first, start)
        .chain(half_turn(second, start + std::f32::consts::PI))
        .collect()
}

/// Selection handles for a feature, with their screen positions.
fn anchors(f: &Feature, xf: Xf, measure: Measure) -> Vec<(Pos2, Anchor)> {
    match f {
        Feature::RoundHole(h) => {
            vec![(
                xf.to_screen(h.x, h.y) + vec2(xf.len(h.diameter / 2.0), 0.0),
                Anchor::CircleEdge,
            )]
        }
        Feature::MountingHole(h) => {
            vec![(
                xf.to_screen(h.x, h.y) + vec2(xf.len(h.diameter / 2.0), 0.0),
                Anchor::CircleEdge,
            )]
        }
        Feature::MountingSlot(m) => corner_anchors(cutout_rect(m.x, m.y, m.width, m.height, xf)),
        Feature::RectCutout(r) => {
            let rect = cutout_rect(r.x, r.y, r.width, r.height, xf);
            vec![
                (rect.left_top(), Anchor::RectTopLeft),
                (rect.right_top(), Anchor::RectTopRight),
                (rect.left_bottom(), Anchor::RectBottomLeft),
                (rect.right_bottom(), Anchor::RectBottomRight),
            ]
        }
        Feature::TextLabel(t) => vec![(label_rect(t, xf, measure).right_top(), Anchor::TextMove)],
        Feature::Gauge(_) => Vec::new(),
    }
}

fn feature_contains(f: &Feature, p: Pos2, xf: Xf, measure: Measure) -> bool {
    match f {
        Feature::RoundHole(h) => {
            p.distance(xf.to_screen(h.x, h.y)) <= xf.len(h.diameter / 2.0) + HIT_TOLERANCE
        }
        Feature::MountingHole(h) => {
            p.distance(xf.to_screen(h.x, h.y)) <= xf.len(h.diameter / 2.0) + HIT_TOLERANCE
        }
        Feature::MountingSlot(m) => cutout_rect(m.x, m.y, m.width, m.height, xf)
            .expand(HIT_TOLERANCE)
            .contains(p),
        Feature::RectCutout(r) => cutout_rect(r.x, r.y, r.width, r.height, xf)
            .expand(HIT_TOLERANCE)
            .contains(p),
        Feature::TextLabel(t) => label_rect(t, xf, measure).expand(HIT_TOLERANCE).contains(p),
        Feature::Gauge(g) => {
            let centre = xf.to_screen(g.x, g.y);
            let c = &g.config;
            match c.shape {
                // The whole dial, a little beyond the arc.
                GaugeShape::Round => p.distance(centre) <= xf.len(c.radius) + 5.0 + HIT_TOLERANCE,
                // The baseline and the ticks hanging below it.
                GaugeShape::Linear => {
                    let len = xf.len(c.radius);
                    let depth = xf.len(c.tick_length.max(c.sub_tick_length));
                    Rect::from_min_size(
                        pos2(centre.x - len / 2.0 - 4.0, centre.y - 4.0),
                        vec2(len + 8.0, depth + 8.0),
                    )
                    .expand(HIT_TOLERANCE)
                    .contains(p)
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Interaction
// ---------------------------------------------------------------------------

/// Where the panel's top-left corner sits at zero pan: clear of the ribbon
/// above and the browser at the left.
pub fn home(canvas: Rect) -> Pos2 {
    canvas.min
        + vec2(
            crate::ui::GAP + crate::ui::PANEL_W + PADDING,
            crate::ui::VIEW_INSET_TOP + PADDING,
        )
}

impl App {
    fn xf(&self, canvas: Rect) -> Xf {
        Xf {
            origin: home(canvas) + self.view.pan,
            scale: DEFAULT_SCALE as f32 * self.view.zoom,
        }
    }

    fn hit_test(&self, p: Pos2, xf: Xf, measure: Measure) -> Option<Hit> {
        // Handles of the selected feature take priority over everything.
        if let Some(selected) = self.doc.selected_feature() {
            let reach = ANCHOR_PX / 2.0 + ANCHOR_TOLERANCE;
            for (pos, anchor) in anchors(selected, xf, measure) {
                if (p.x - pos.x).abs() <= reach && (p.y - pos.y).abs() <= reach {
                    return Some(Hit::Anchor(selected.id().to_string(), anchor));
                }
            }
        }
        // Later features are painted on top, so test them first.
        self.doc
            .panel
            .features
            .iter()
            .rev()
            .find(|f| feature_contains(f, p, xf, measure))
            .map(|f| Hit::Feature(f.id().to_string()))
    }

    fn start_move(&mut self, id: String, mm: (f64, f64)) {
        if let Some(f) = self.doc.feature(&id) {
            let (fx, fy) = f.position();
            self.canvas.drag = Some(Drag::Move {
                id,
                offset_x: mm.0 - fx,
                offset_y: mm.1 - fy,
            });
        }
    }

    /// Record the undo step for the drag in progress, once.
    fn push_drag_undo(&mut self) {
        if !self.canvas.drag_undo_pushed {
            self.doc.push_undo();
            self.canvas.drag_undo_pushed = true;
        }
    }

    pub(crate) fn mouse_down(&mut self, p: Pos2, xf: Xf, measure: Measure) {
        let mm = xf.to_mm(p);
        let snapped = smart_snap(&self.doc.panel, mm.0, mm.1, xf.snap_threshold_mm(), None);
        self.canvas.drag = None;
        self.canvas.drag_undo_pushed = false;

        match self.tool {
            Tool::RoundHole => {
                self.doc.push_undo();
                self.doc.add_feature(Feature::round_hole(
                    snapped.x,
                    snapped.y,
                    self.hole_diameter,
                ));
            }
            Tool::MountingHole => {
                self.doc.push_undo();
                let diameter = self.doc.panel.spec.mounting_hole_diameter();
                self.doc
                    .add_feature(Feature::mounting_hole(snapped.x, snapped.y, diameter));
            }
            Tool::MountingSlot => {
                self.doc.push_undo();
                let (width, height) = self.doc.panel.spec.mounting_slot_size();
                self.doc
                    .add_feature(Feature::mounting_slot(snapped.x, snapped.y, width, height));
            }
            Tool::RectCutout => {
                // Drag out the rectangle; it is committed on mouse up.
                self.canvas.rect_draft = Some(RectDraft {
                    x1: snapped.x,
                    y1: snapped.y,
                    x2: snapped.x,
                    y2: snapped.y,
                });
            }
            Tool::TextLabel => {
                self.doc.push_undo();
                let id = self
                    .doc
                    .add_feature(Feature::text_label(snapped.x, snapped.y, "Label", 3.0));
                self.doc.selected_id = Some(id);
                self.tool = Tool::Select;
            }
            Tool::Gauge => {}
            Tool::Select => match self.hit_test(p, xf, measure) {
                Some(Hit::Anchor(id, Anchor::TextMove)) => self.start_move(id, mm),
                Some(Hit::Anchor(id, anchor)) => {
                    self.canvas.drag = Some(Drag::Resize { id, anchor });
                }
                Some(Hit::Feature(id)) => {
                    self.doc.selected_id = Some(id.clone());
                    self.start_move(id, mm);
                }
                None => self.doc.selected_id = None,
            },
        }
    }

    pub(crate) fn mouse_drag(&mut self, p: Pos2, xf: Xf) {
        let mm = xf.to_mm(p);
        let threshold = xf.snap_threshold_mm();

        if let Some(draft) = &mut self.canvas.rect_draft {
            let s = smart_snap(&self.doc.panel, mm.0, mm.1, threshold, None);
            draft.x2 = s.x;
            draft.y2 = s.y;
            self.canvas.snap_hint = (s.hint_x, s.hint_y);
            return;
        }

        match self.canvas.drag.clone() {
            None => {}
            Some(Drag::Move {
                id,
                offset_x,
                offset_y,
            }) => {
                let s = smart_snap(
                    &self.doc.panel,
                    mm.0 - offset_x,
                    mm.1 - offset_y,
                    threshold,
                    Some(&id),
                );
                self.canvas.snap_hint = (s.hint_x, s.hint_y);
                if self
                    .doc
                    .feature(&id)
                    .is_some_and(|f| f.position() != (s.x, s.y))
                {
                    self.push_drag_undo();
                    if let Some(f) = self.doc.feature_mut(&id) {
                        f.set_position(s.x, s.y);
                    }
                }
            }
            Some(Drag::Resize { id, .. }) => {
                let Some(mut resized) = self.doc.feature(&id).cloned() else {
                    return;
                };
                // Handles resize symmetrically about the feature's centre.
                let (cx, cy) = resized.position();
                let (dx, dy) = ((mm.0 - cx).abs(), (mm.1 - cy).abs());
                let round_to = |v: f64, steps_per_mm: f64| {
                    ((v * steps_per_mm).round() / steps_per_mm).max(0.1)
                };
                match &mut resized {
                    Feature::RoundHole(h) => h.diameter = round_to(dx.hypot(dy) * 2.0, 20.0),
                    Feature::MountingHole(h) => h.diameter = round_to(dx.hypot(dy) * 2.0, 20.0),
                    Feature::MountingSlot(m) => {
                        m.width = round_to(dx * 2.0, 10.0);
                        m.height = round_to(dy * 2.0, 10.0);
                    }
                    Feature::RectCutout(r) => {
                        r.width = round_to(dx * 2.0, 10.0);
                        r.height = round_to(dy * 2.0, 10.0);
                    }
                    Feature::TextLabel(_) | Feature::Gauge(_) => {}
                }
                if self.doc.feature(&id) != Some(&resized) {
                    self.push_drag_undo();
                    if let Some(f) = self.doc.feature_mut(&id) {
                        *f = resized;
                    }
                }
            }
        }
    }

    pub(crate) fn mouse_up(&mut self) {
        if let Some(d) = self.canvas.rect_draft.take() {
            let (w, h) = ((d.x2 - d.x1).abs(), (d.y2 - d.y1).abs());
            if w > 0.1 && h > 0.1 {
                self.doc.push_undo();
                self.doc.add_feature(Feature::rect_cutout(
                    (d.x1 + d.x2) / 2.0,
                    (d.y1 + d.y2) / 2.0,
                    w,
                    h,
                ));
            }
        }
        self.canvas.drag = None;
        self.canvas.snap_hint = (None, None);
    }

    /// Mouse moving with no button held: update snap guides, pick the cursor.
    pub(crate) fn hover(&mut self, p: Pos2, xf: Xf, measure: Measure) -> CursorIcon {
        match self.tool {
            Tool::Select => {
                self.canvas.snap_hint = (None, None);
                match self.hit_test(p, xf, measure) {
                    Some(Hit::Anchor(_, anchor)) => anchor.cursor(),
                    Some(Hit::Feature(_)) => CursorIcon::Grab,
                    None => CursorIcon::Default,
                }
            }
            Tool::Gauge => CursorIcon::Default,
            _ => {
                let mm = xf.to_mm(p);
                let s = smart_snap(&self.doc.panel, mm.0, mm.1, xf.snap_threshold_mm(), None);
                self.canvas.snap_hint = (s.hint_x, s.hint_y);
                CursorIcon::Crosshair
            }
        }
    }

    fn drag_cursor(&self) -> CursorIcon {
        match &self.canvas.drag {
            Some(Drag::Move { .. }) => CursorIcon::Grabbing,
            Some(Drag::Resize { anchor, .. }) => anchor.cursor(),
            None => CursorIcon::Crosshair,
        }
    }

    // -----------------------------------------------------------------------
    // egui glue
    // -----------------------------------------------------------------------

    pub(crate) fn canvas(&mut self, ui: &mut Ui) {
        let rect = ui.available_rect_before_wrap();
        let response = ui.allocate_rect(rect, Sense::click_and_drag());
        let painter = ui.painter_at(rect);
        let hovered = response.contains_pointer();

        let measure_painter = painter.clone();
        let measure = move |text: &str, px: f32| -> Vec2 {
            measure_painter
                .layout_no_wrap(text.to_owned(), FontId::monospace(px), Color32::WHITE)
                .size()
        };

        let typing = ui.ctx().text_edit_focused();
        let (pointer, pressed, down, released, moved, zoom_delta, scroll, space) = ui.input(|i| {
            (
                i.pointer.latest_pos(),
                i.pointer.primary_pressed(),
                i.pointer.primary_down(),
                i.pointer.primary_released(),
                i.pointer.delta() != Vec2::ZERO,
                i.zoom_delta(),
                i.smooth_scroll_delta,
                i.key_down(Key::Space) && !typing,
            )
        });

        // ---- Wheel / trackpad: pinch or ⌘-scroll zooms, plain scroll pans ----
        if hovered {
            if zoom_delta != 1.0 {
                if let Some(p) = pointer {
                    // Keep the mm point under the cursor fixed.
                    let anchor = p - home(rect);
                    let old = self.view.zoom;
                    self.view.zoom = (old * zoom_delta).clamp(MIN_ZOOM, MAX_ZOOM);
                    self.view.pan = anchor - (anchor - self.view.pan) * (self.view.zoom / old);
                }
            }
            self.view.pan += scroll;
        }

        let xf = self.xf(rect);
        let mut cursor = None;

        // ---- Mouse ----
        if pressed && hovered {
            if let Some(p) = pointer {
                self.canvas.pressed = true;
                if space {
                    self.canvas.pan_drag = Some((self.view.pan, p));
                } else {
                    self.mouse_down(p, xf, &measure);
                }
            }
        } else if self.canvas.pressed && down {
            if let Some(p) = pointer {
                if let Some((start_pan, start)) = self.canvas.pan_drag {
                    self.view.pan = start_pan + (p - start);
                    cursor = Some(CursorIcon::Grabbing);
                } else {
                    if moved {
                        self.mouse_drag(p, xf);
                    }
                    cursor = Some(self.drag_cursor());
                }
            }
        }
        if released && self.canvas.pressed {
            self.canvas.pressed = false;
            self.canvas.pan_drag = None;
            self.mouse_up();
        }
        if !self.canvas.pressed {
            match pointer.filter(|_| hovered) {
                Some(p) if space => {
                    self.canvas.snap_hint = (None, None);
                    cursor = Some(CursorIcon::Grab);
                    let _ = p;
                }
                Some(p) => cursor = Some(self.hover(p, xf, &measure)),
                None => self.canvas.snap_hint = (None, None),
            }
        }
        self.canvas.cursor_mm = pointer
            .filter(|_| hovered || self.canvas.pressed)
            .map(|p| xf.to_mm(p));
        if let Some(cursor) = cursor {
            ui.ctx().set_cursor_icon(cursor);
        }

        // Pan or zoom may have changed above; paint with the current view.
        self.paint(&painter, rect, self.xf(rect), ui.visuals().dark_mode);
        self.canvas.hovered = hovered;
    }

    // -----------------------------------------------------------------------
    // Painting
    // -----------------------------------------------------------------------

    fn paint(&self, painter: &Painter, rect: Rect, xf: Xf, dark: bool) {
        painter.rect_filled(rect, 0.0, crate::theme::palette(dark).view);

        let panel = &self.doc.panel;
        let panel_rect =
            Rect::from_min_size(xf.origin, vec2(xf.len(panel.width), xf.len(panel.height)));
        painter.rect_filled(panel_rect, 0.0, PANEL_FILL);
        if self.guides.grid {
            paint_grid(painter, rect, panel_rect, xf);
        }
        if self.guides.rails {
            for zone in panel.spec.keep_out_zones(panel.width, panel.height) {
                paint_zone(painter, &zone, xf);
            }
        }
        if self.guides.hp_ticks && panel.spec.is_eurorack() {
            paint_hp_ticks(painter, panel_rect, xf);
        }
        painter.rect_stroke(
            panel_rect,
            0.0,
            Stroke::new(1.5, PANEL_STROKE),
            StrokeKind::Middle,
        );

        let selected = self.doc.selected_id.as_deref();
        let flagged = worst_by_feature(&self.issues);
        for f in &panel.features {
            paint_feature(painter, f, xf, selected == Some(f.id()));
            match flagged.get(f.id()) {
                Some(&severity) if severity != Severity::Info && self.guides.markers => {
                    paint_issue_marker(painter, f, xf, severity_color(severity));
                }
                _ => {}
            }
        }

        // Snap guides
        let guide = Stroke::new(1.0, accent().gamma_multiply(0.6));
        if let Some(x) = self.canvas.snap_hint.0 {
            let px = xf.to_screen(x, 0.0).x;
            let ends = [
                pos2(px, panel_rect.top() - PADDING + 4.0),
                pos2(px, panel_rect.bottom() + PADDING - 4.0),
            ];
            painter.extend(Shape::dashed_line(&ends, guide, 4.0, 3.0));
        }
        if let Some(y) = self.canvas.snap_hint.1 {
            let py = xf.to_screen(0.0, y).y;
            let ends = [
                pos2(panel_rect.left() - PADDING + 4.0, py),
                pos2(panel_rect.right() + PADDING - 4.0, py),
            ];
            painter.extend(Shape::dashed_line(&ends, guide, 4.0, 3.0));
        }

        // Cutout being dragged out
        if let Some(d) = self.canvas.rect_draft {
            let draft = Rect::from_two_pos(xf.to_screen(d.x1, d.y1), xf.to_screen(d.x2, d.y2));
            if draft.width() >= 1.0 && draft.height() >= 1.0 {
                painter.rect_filled(draft, 0.0, accent().gamma_multiply(0.1));
                let outline = [
                    draft.left_top(),
                    draft.right_top(),
                    draft.right_bottom(),
                    draft.left_bottom(),
                    draft.left_top(),
                ];
                painter.extend(Shape::dashed_line(
                    &outline,
                    Stroke::new(1.0, accent()),
                    4.0,
                    3.0,
                ));
            }
        }
    }
}

/// 1 mm grid over the panel, heavier every 5 mm. Hidden when zoomed far out.
fn paint_grid(painter: &Painter, clip: Rect, panel_rect: Rect, xf: Xf) {
    if xf.scale < 1.5 {
        return;
    }
    let visible = clip.intersect(panel_rect);
    if !visible.is_positive() {
        return;
    }
    let stroke = |mm: i64| {
        if mm % 5 == 0 {
            Stroke::new(0.5, Color32::from_gray(46))
        } else {
            Stroke::new(0.3, Color32::from_gray(26))
        }
    };
    // Only the lines that are on screen.
    let range = |lo: f32, hi: f32, origin: f32| {
        let first = ((lo - origin) / xf.scale).ceil().max(0.0) as i64;
        let last = ((hi - origin) / xf.scale).floor() as i64;
        first..=last
    };
    for mm in range(visible.left(), visible.right(), xf.origin.x) {
        let x = xf.origin.x + mm as f32 * xf.scale;
        painter.line_segment(
            [pos2(x, visible.top()), pos2(x, visible.bottom())],
            stroke(mm),
        );
    }
    for mm in range(visible.top(), visible.bottom(), xf.origin.y) {
        let y = xf.origin.y + mm as f32 * xf.scale;
        painter.line_segment(
            [pos2(visible.left(), y), pos2(visible.right(), y)],
            stroke(mm),
        );
    }
}

/// Tint the strip of panel that sits over a rail or rack post, with a line
/// along its inner edge and a caption when there is room.
fn paint_zone(painter: &Painter, zone: &Zone, xf: Xf) {
    let rect = Rect::from_min_size(
        xf.to_screen(zone.x, zone.y),
        vec2(xf.len(zone.width), xf.len(zone.height)),
    );
    let tint = Color32::from_rgba_unmultiplied(240, 168, 50, 14);
    let line = Stroke::new(1.0, Color32::from_rgba_unmultiplied(240, 168, 50, 70));
    painter.rect_filled(rect, 0.0, tint);
    painter.extend(Shape::dashed_line(
        &[
            rect.left_top(),
            rect.right_top(),
            rect.right_bottom(),
            rect.left_bottom(),
            rect.left_top(),
        ],
        line,
        3.0,
        3.0,
    ));
    if rect.width() > 70.0 && rect.height() > 16.0 {
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            zone.kind.label(),
            crate::theme::regular(crate::theme::VERY_SMALL),
            Color32::from_rgba_unmultiplied(240, 168, 50, 110),
        );
    }
}

/// Short ticks along the top and bottom edges at every HP boundary.
fn paint_hp_ticks(painter: &Painter, panel_rect: Rect, xf: Xf) {
    let pitch = xf.len(HP_MM);
    if pitch < 6.0 {
        return;
    }
    let stroke = Stroke::new(1.0, Color32::from_gray(0x5a));
    let mut x = panel_rect.left() + pitch;
    while x < panel_rect.right() - 0.5 {
        painter.line_segment(
            [pos2(x, panel_rect.top()), pos2(x, panel_rect.top() + 4.0)],
            stroke,
        );
        painter.line_segment(
            [
                pos2(x, panel_rect.bottom() - 4.0),
                pos2(x, panel_rect.bottom()),
            ],
            stroke,
        );
        x += pitch;
    }
}

/// Ring a feature that a design-rule check has flagged.
fn paint_issue_marker(painter: &Painter, f: &Feature, xf: Xf, color: Color32) {
    const MARGIN: f32 = 4.0;
    let stroke = Stroke::new(1.5, color);
    match f {
        Feature::RoundHole(h) => {
            painter.circle_stroke(
                xf.to_screen(h.x, h.y),
                xf.len(h.diameter / 2.0) + MARGIN,
                stroke,
            );
        }
        Feature::MountingHole(h) => {
            painter.circle_stroke(
                xf.to_screen(h.x, h.y),
                xf.len(h.diameter / 2.0) + MARGIN,
                stroke,
            );
        }
        Feature::MountingSlot(m) => {
            let rect = cutout_rect(m.x, m.y, m.width, m.height, xf).expand(MARGIN);
            painter.add(Shape::closed_line(stadium(rect), stroke));
        }
        Feature::RectCutout(r) => {
            let rect = cutout_rect(r.x, r.y, r.width, r.height, xf).expand(MARGIN);
            painter.rect_stroke(rect, 2.0, stroke, StrokeKind::Middle);
        }
        Feature::TextLabel(t) => {
            let measure = |text: &str, px: f32| {
                painter
                    .layout_no_wrap(text.to_owned(), FontId::monospace(px), color)
                    .size()
            };
            let rect = label_rect(t, xf, &measure).expand(MARGIN);
            painter.rect_stroke(rect, 2.0, stroke, StrokeKind::Middle);
        }
        Feature::Gauge(g) => {
            painter.circle_stroke(xf.to_screen(g.x, g.y), 6.0, stroke);
        }
    }
}

fn paint_anchor(painter: &Painter, at: Pos2) {
    let handle = Rect::from_center_size(at, Vec2::splat(ANCHOR_PX));
    painter.rect(
        handle,
        0.0,
        accent(),
        Stroke::new(1.0, Color32::WHITE),
        StrokeKind::Middle,
    );
}

fn paint_feature(painter: &Painter, f: &Feature, xf: Xf, selected: bool) {
    let outline = if selected {
        Stroke::new(2.0, accent())
    } else {
        Stroke::new(1.0, CUT_STROKE)
    };

    match f {
        Feature::RoundHole(h) => {
            painter.circle(
                xf.to_screen(h.x, h.y),
                xf.len(h.diameter / 2.0),
                CUT_FILL,
                outline,
            );
        }
        Feature::MountingHole(h) => {
            let (centre, r) = (xf.to_screen(h.x, h.y), xf.len(h.diameter / 2.0));
            painter.circle(centre, r, CUT_FILL, outline);
            // Crosshair marker
            let cross = Stroke::new(0.5, outline.color);
            let arm = r * 0.6;
            painter.line_segment([centre - vec2(arm, 0.0), centre + vec2(arm, 0.0)], cross);
            painter.line_segment([centre - vec2(0.0, arm), centre + vec2(0.0, arm)], cross);
        }
        Feature::MountingSlot(m) => {
            let rect = cutout_rect(m.x, m.y, m.width, m.height, xf);
            painter.add(Shape::convex_polygon(stadium(rect), CUT_FILL, outline));
            // Crosshair marker, as on a mounting hole
            let cross = Stroke::new(0.5, outline.color);
            let arm = rect.width().min(rect.height()) / 2.0 * 0.6;
            let centre = rect.center();
            painter.line_segment([centre - vec2(arm, 0.0), centre + vec2(arm, 0.0)], cross);
            painter.line_segment([centre - vec2(0.0, arm), centre + vec2(0.0, arm)], cross);
        }
        Feature::RectCutout(r) => {
            let rect = cutout_rect(r.x, r.y, r.width, r.height, xf);
            painter.rect(rect, 0.0, CUT_FILL, outline, StrokeKind::Middle);
        }
        Feature::TextLabel(t) => {
            let color = if selected { accent() } else { LABEL_COLOR };
            let galley = painter.layout_no_wrap(
                t.text.clone(),
                FontId::monospace(font_px(t.font_size, xf.scale)),
                color,
            );
            // Same box the hit-test uses, positioned from the real text size.
            let measured = galley.size();
            let rect = label_rect(t, xf, &|_, _| measured);
            painter.galley(
                pos2(rect.center().x - measured.x / 2.0, rect.top()),
                galley,
                color,
            );
        }
        Feature::Gauge(g) => paint_gauge(painter, g, xf, selected),
    }

    if selected {
        let measure = |text: &str, px: f32| {
            painter
                .layout_no_wrap(text.to_owned(), FontId::monospace(px), Color32::WHITE)
                .size()
        };
        for (at, _) in anchors(f, xf, &measure) {
            paint_anchor(painter, at);
        }
    }
}

fn paint_gauge(painter: &Painter, g: &Gauge, xf: Xf, selected: bool) {
    let c = &g.config;
    let centre = xf.to_screen(g.x, g.y);
    let color = if selected { accent() } else { GAUGE_COLOR };
    let major = Stroke::new(0.8, color);
    let minor = Stroke::new(0.8 * 0.65, color);
    let font = FontId::monospace(font_px(c.label_font_size, xf.scale));

    // Label centred on `at`, optionally rotated about its centre.
    let label = |at: Pos2, text: String, angle_deg: Option<f64>| {
        let galley = painter.layout_no_wrap(text, font.clone(), color);
        let shape = TextShape::new(at - galley.size() / 2.0, galley, color);
        painter.add(match angle_deg {
            Some(deg) => {
                shape.with_angle_and_anchor((deg as f32).to_radians(), Align2::CENTER_CENTER)
            }
            None => shape,
        });
    };

    match c.shape {
        GaugeShape::Round => {
            let r = xf.len(c.radius);
            let sweep = c.end_angle - c.start_angle;
            if sweep.abs() < MIN_SWEEP_DEG {
                return;
            }
            // Panel angles: 0 = 12 o'clock, clockwise positive.
            let on_circle = |angle_deg: f64, radius: f32| -> Pos2 {
                let rad = ((angle_deg - 90.0) as f32).to_radians();
                centre + radius * vec2(rad.cos(), rad.sin())
            };

            if c.baseline {
                let segments = ((sweep.abs() / 3.0).ceil() as usize).max(8);
                let arc: Vec<Pos2> = (0..=segments)
                    .map(|i| on_circle(c.start_angle + sweep * i as f64 / segments as f64, r))
                    .collect();
                painter.line(arc, major);
            }

            for (i, frac) in tick_fracs(c).into_iter().enumerate() {
                let angle = c.start_angle + frac * sweep;
                painter.line_segment(
                    [
                        on_circle(angle, r),
                        on_circle(angle, r - xf.len(c.tick_length)),
                    ],
                    major,
                );
                if c.labeling {
                    label(
                        on_circle(angle, r + xf.len(c.label_spacing)),
                        label_value(c, i),
                        c.label_rotate.then_some(angle),
                    );
                }
            }
            for frac in sub_tick_fracs(c) {
                let angle = c.start_angle + frac * sweep;
                painter.line_segment(
                    [
                        on_circle(angle, r),
                        on_circle(angle, r - xf.len(c.sub_tick_length)),
                    ],
                    minor,
                );
            }
        }
        GaugeShape::Linear => {
            let len = xf.len(c.radius);
            let left = centre.x - len / 2.0;
            if c.baseline {
                painter.line_segment([pos2(left, centre.y), pos2(left + len, centre.y)], major);
            }
            for (i, frac) in tick_fracs(c).into_iter().enumerate() {
                let x = left + frac as f32 * len;
                let tick_end = centre.y + xf.len(c.tick_length);
                painter.line_segment([pos2(x, centre.y), pos2(x, tick_end)], major);
                if c.labeling {
                    label(
                        pos2(x, tick_end + xf.len(c.label_spacing)),
                        label_value(c, i),
                        None,
                    );
                }
            }
            for frac in sub_tick_fracs(c) {
                let x = left + frac as f32 * len;
                painter.line_segment(
                    [
                        pos2(x, centre.y),
                        pos2(x, centre.y + xf.len(c.sub_tick_length)),
                    ],
                    minor,
                );
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Tests — the mouse logic, driven without a window
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use panelboss_core::Feature;

    /// Panel origin at (40, 40), 3.5 points per mm — the default view.
    const XF: Xf = Xf {
        origin: pos2(40.0, 40.0),
        scale: 3.5,
    };

    fn fake_measure(text: &str, px: f32) -> Vec2 {
        vec2(text.len() as f32 * px * 0.6, px * 1.2)
    }

    fn at(x: f64, y: f64) -> Pos2 {
        XF.to_screen(x, y)
    }

    fn click(app: &mut App, p: Pos2) {
        app.mouse_down(p, XF, &fake_measure);
        app.mouse_up();
    }

    fn drag(app: &mut App, from: Pos2, to: Pos2) {
        app.mouse_down(from, XF, &fake_measure);
        app.mouse_drag(from.lerp(to, 0.5), XF);
        app.mouse_drag(to, XF);
        app.mouse_up();
    }

    fn undo_steps(app: &mut App) -> usize {
        let mut n = 0;
        while app.doc.can_undo() {
            app.doc.undo();
            n += 1;
        }
        n
    }

    #[test]
    fn round_hole_tool_places_on_grid() {
        let mut app = App::default();
        app.tool = Tool::RoundHole;
        app.hole_diameter = 7.0;
        click(&mut app, at(20.2, 60.3));

        let [Feature::RoundHole(h)] = app.doc.panel.features.as_slice() else {
            panic!()
        };
        assert_eq!((h.x, h.y, h.diameter), (20.0, 60.5, 7.0));
        assert_eq!(
            app.tool,
            Tool::RoundHole,
            "tool stays armed for the next hole"
        );
        assert_eq!(undo_steps(&mut app), 1);
    }

    #[test]
    fn placement_snaps_to_an_existing_feature_axis() {
        let mut app = App::default();
        app.doc.add_feature(Feature::round_hole(20.3, 30.0, 6.0)); // off-grid X
        app.tool = Tool::MountingHole;
        click(&mut app, at(20.6, 90.2));

        let Feature::MountingHole(h) = &app.doc.panel.features[1] else {
            panic!()
        };
        assert_eq!((h.x, h.y, h.diameter), (20.3, 90.0, 3.2));
    }

    #[test]
    fn slot_tool_places_the_format_slot_and_handles_resize_it() {
        let mut app = App::default();
        app.tool = Tool::MountingSlot;
        click(&mut app, at(7.4, 3.1));

        let [Feature::MountingSlot(m)] = app.doc.panel.features.as_slice() else {
            panic!()
        };
        assert_eq!((m.x, m.y, m.width, m.height), (7.5, 3.0, 5.2, 3.2));
        let id = m.id.clone();

        // Select it and pull the bottom-right handle out to make it longer.
        app.tool = Tool::Select;
        click(&mut app, at(7.5, 3.0));
        assert_eq!(app.doc.selected_id.as_deref(), Some(id.as_str()));
        drag(&mut app, at(10.1, 4.6), at(11.5, 4.6));
        let Some(Feature::MountingSlot(m)) = app.doc.feature(&id) else {
            panic!()
        };
        assert_eq!((m.x, m.y, m.width, m.height), (7.5, 3.0, 8.0, 3.2));
    }

    #[test]
    fn mounting_hole_tool_uses_the_format_diameter() {
        let mut app = App::default();
        app.doc.set_panel(panelboss_core::PanelSpec::Rack1U);
        app.tool = Tool::MountingHole;
        click(&mut app, at(20.0, 20.0));
        let [Feature::MountingHole(h)] = app.doc.panel.features.as_slice() else {
            panic!()
        };
        assert_eq!(h.diameter, 6.5);
    }

    #[test]
    fn stadium_outline_fills_its_box_in_both_orientations() {
        for rect in [
            Rect::from_min_size(pos2(10.0, 20.0), vec2(30.0, 8.0)),
            Rect::from_min_size(pos2(10.0, 20.0), vec2(8.0, 30.0)),
        ] {
            let outline = stadium(rect);
            let bounds = Rect::from_points(&outline);
            assert!(
                (bounds.min - rect.min).length() < 1e-3,
                "{bounds:?} vs {rect:?}"
            );
            assert!(
                (bounds.max - rect.max).length() < 1e-3,
                "{bounds:?} vs {rect:?}"
            );
            // Rounded: the box corners themselves are not on the outline.
            assert!(outline.iter().all(|p| p.distance(rect.min) > 1.0));
        }
    }

    #[test]
    fn text_tool_places_selects_and_returns_to_select() {
        let mut app = App::default();
        app.tool = Tool::TextLabel;
        click(&mut app, at(20.0, 20.0));

        assert_eq!(app.tool, Tool::Select);
        let Some(Feature::TextLabel(t)) = app.doc.selected_feature() else {
            panic!()
        };
        assert_eq!((t.text.as_str(), t.font_size), ("Label", 3.0));
    }

    #[test]
    fn click_selects_and_empty_click_deselects_without_undo_steps() {
        let mut app = App::default();
        let id = app.doc.add_feature(Feature::round_hole(20.0, 30.0, 6.0));

        click(&mut app, at(21.0, 30.5));
        assert_eq!(app.doc.selected_id.as_deref(), Some(id.as_str()));
        click(&mut app, at(5.0, 100.0));
        assert_eq!(app.doc.selected_id, None);
        assert_eq!(undo_steps(&mut app), 0, "selecting is not an edit");
    }

    #[test]
    fn dragging_moves_a_feature_as_one_undo_step() {
        let mut app = App::default();
        let id = app.doc.add_feature(Feature::round_hole(20.0, 30.0, 6.0));

        // Grab off-centre; the grab offset is preserved.
        drag(&mut app, at(21.0, 31.0), at(26.0, 51.0));
        assert_eq!(app.doc.feature(&id).unwrap().position(), (25.0, 50.0));

        app.doc.undo();
        assert_eq!(app.doc.feature(&id).unwrap().position(), (20.0, 30.0));
        assert!(!app.doc.can_undo(), "the whole drag was one step");
    }

    #[test]
    fn topmost_feature_wins_when_overlapping() {
        let mut app = App::default();
        app.doc
            .add_feature(Feature::rect_cutout(20.0, 30.0, 20.0, 20.0));
        let top = app.doc.add_feature(Feature::round_hole(20.0, 30.0, 6.0));
        click(&mut app, at(20.0, 30.0));
        assert_eq!(app.doc.selected_id.as_deref(), Some(top.as_str()));
    }

    #[test]
    fn hole_handle_resizes_diameter() {
        let mut app = App::default();
        let id = app.doc.add_feature(Feature::round_hole(20.0, 30.0, 6.0));
        app.doc.selected_id = Some(id.clone());

        // The handle sits on the right edge; drag it out to 5 mm from centre.
        drag(&mut app, at(23.0, 30.0), at(25.0, 30.0));
        let Some(Feature::RoundHole(h)) = app.doc.feature(&id) else {
            panic!()
        };
        assert_eq!((h.x, h.y, h.diameter), (20.0, 30.0, 10.0));
        assert_eq!(undo_steps(&mut app), 1);
    }

    #[test]
    fn rect_handle_resizes_about_the_centre() {
        let mut app = App::default();
        let id = app
            .doc
            .add_feature(Feature::rect_cutout(20.0, 60.0, 10.0, 6.0));
        app.doc.selected_id = Some(id.clone());

        drag(&mut app, at(25.0, 63.0), at(28.0, 65.0)); // bottom-right handle
        let Some(Feature::RectCutout(r)) = app.doc.feature(&id) else {
            panic!()
        };
        assert_eq!((r.x, r.y, r.width, r.height), (20.0, 60.0, 16.0, 10.0));
    }

    #[test]
    fn rect_tool_drags_out_a_cutout() {
        let mut app = App::default();
        app.tool = Tool::RectCutout;
        drag(&mut app, at(10.1, 20.1), at(30.0, 32.2));

        let [Feature::RectCutout(r)] = app.doc.panel.features.as_slice() else {
            panic!()
        };
        assert_eq!((r.x, r.y, r.width, r.height), (20.0, 26.0, 20.0, 12.0));
        assert_eq!(undo_steps(&mut app), 1);
    }

    #[test]
    fn rect_tool_ignores_a_click_without_drag() {
        let mut app = App::default();
        app.tool = Tool::RectCutout;
        click(&mut app, at(10.0, 20.0));
        assert!(app.doc.panel.features.is_empty());
        assert!(!app.doc.can_undo());
    }

    #[test]
    fn text_label_is_clickable_and_its_handle_moves_it() {
        let mut app = App::default();
        let id = app
            .doc
            .add_feature(Feature::text_label(20.0, 40.0, "OUT", 3.0));

        // The text sits just above its baseline point.
        click(&mut app, at(20.0, 39.0));
        assert_eq!(app.doc.selected_id.as_deref(), Some(id.as_str()));

        let Some(Feature::TextLabel(t)) = app.doc.feature(&id) else {
            panic!()
        };
        let handle = label_rect(t, XF, &fake_measure).right_top();
        drag(&mut app, handle, handle + vec2(35.0, 0.0)); // 10 mm right
        assert_eq!(app.doc.feature(&id).unwrap().position(), (30.0, 40.0));
    }

    #[test]
    fn gauges_are_selectable_and_movable() {
        let mut app = App::default();
        let id = app
            .doc
            .add_feature(Feature::gauge(20.0, 60.0, Default::default()));
        drag(&mut app, at(28.0, 66.0), at(28.0, 76.0)); // inside the 15 mm dial
        assert_eq!(app.doc.selected_id.as_deref(), Some(id.as_str()));
        assert_eq!(app.doc.feature(&id).unwrap().position(), (20.0, 70.0));
    }

    #[test]
    fn hover_reports_cursor_and_snap_guides() {
        let mut app = App::default();
        let id = app.doc.add_feature(Feature::round_hole(20.3, 30.0, 6.0));

        assert_eq!(
            app.hover(at(20.0, 30.0), XF, &fake_measure),
            CursorIcon::Grab
        );
        assert_eq!(
            app.hover(at(5.0, 100.0), XF, &fake_measure),
            CursorIcon::Default
        );
        app.doc.selected_id = Some(id);
        assert_eq!(
            app.hover(at(23.3, 30.0), XF, &fake_measure),
            CursorIcon::ResizeHorizontal
        );

        app.tool = Tool::RoundHole;
        assert_eq!(
            app.hover(at(20.5, 80.0), XF, &fake_measure),
            CursorIcon::Crosshair
        );
        assert_eq!(app.canvas.snap_hint, (Some(20.3), None));
    }
}
