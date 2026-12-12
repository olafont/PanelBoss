//! Line icons, drawn with the painter on a 24 × 24 grid.
//!
//! With `tone` set, closed areas are filled with it first: that is the
//! two-tone look of the ribbon's tools. Without it the icon is monochrome.

use eframe::egui::{self, pos2, Color32, Painter, Pos2, Rect, Shape, Stroke};
use std::f32::consts::TAU;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Home,
    Folder,
    Close,
    Plus,
    Help,
    Search,
    Dots,
    Grip,
    ChevronDown,
    ChevronUp,
    ChevronRight,
    Eye,
    EyeOff,
    Document,
    Fit,
    ZoomIn,
    ZoomOut,
    Sun,
    Moon,
    Sidebar,
    SidebarRight,
    Save,
    SaveAs,
    New,
    Undo,
    Redo,
    Pointer,
    RoundHole,
    RectCutout,
    MountingHole,
    MountingSlot,
    Text,
    Gauge,
    AutoHoles,
    AutoSlots,
    Check,
    Trash,
    Pencil,
    Svg,
    Dxf,
    Step,
    OneToOne,
    Grid,
    Rails,
    Ruler,
    Warning,
    Monitor,
    Reset,
    Panel,
}

struct Pen<'a> {
    painter: &'a Painter,
    origin: Pos2,
    scale: f32,
    stroke: Stroke,
    tone: Option<Color32>,
}

impl Pen<'_> {
    fn p(&self, x: f32, y: f32) -> Pos2 {
        pos2(
            self.origin.x + x * self.scale,
            self.origin.y + y * self.scale,
        )
    }

    fn line(&self, a: (f32, f32), b: (f32, f32)) {
        self.painter
            .line_segment([self.p(a.0, a.1), self.p(b.0, b.1)], self.stroke);
    }

    fn path(&self, points: &[(f32, f32)], closed: bool) {
        let points: Vec<Pos2> = points.iter().map(|&(x, y)| self.p(x, y)).collect();
        self.painter.add(if closed {
            Shape::closed_line(points, self.stroke)
        } else {
            Shape::line(points, self.stroke)
        });
    }

    /// Fill a convex area with the second tone, if there is one.
    fn fill(&self, points: &[(f32, f32)]) {
        if let Some(tone) = self.tone {
            let points: Vec<Pos2> = points.iter().map(|&(x, y)| self.p(x, y)).collect();
            self.painter
                .add(Shape::convex_polygon(points, tone, Stroke::NONE));
        }
    }

    fn fill_rect(&self, min: (f32, f32), max: (f32, f32)) {
        self.fill(&[min, (max.0, min.1), max, (min.0, max.1)]);
    }

    fn circle(&self, c: (f32, f32), r: f32) {
        self.painter
            .circle_stroke(self.p(c.0, c.1), r * self.scale, self.stroke);
    }

    fn fill_circle(&self, c: (f32, f32), r: f32) {
        if let Some(tone) = self.tone {
            self.painter
                .circle_filled(self.p(c.0, c.1), r * self.scale, tone);
        }
    }

    fn dot(&self, c: (f32, f32), r: f32) {
        self.painter
            .circle_filled(self.p(c.0, c.1), r * self.scale, self.stroke.color);
    }

    fn rect(&self, min: (f32, f32), max: (f32, f32)) {
        self.fill_rect(min, max);
        self.painter.rect_stroke(
            Rect::from_min_max(self.p(min.0, min.1), self.p(max.0, max.1)),
            2.0 * self.scale,
            self.stroke,
            egui::StrokeKind::Middle,
        );
    }

    /// Points of an arc, angles in turns, clockwise on screen from "east".
    fn arc(c: (f32, f32), r: f32, from: f32, to: f32) -> Vec<(f32, f32)> {
        let steps = 24;
        (0..=steps)
            .map(|i| {
                let a = (from + (to - from) * i as f32 / steps as f32) * TAU;
                (c.0 + r * a.cos(), c.1 + r * a.sin())
            })
            .collect()
    }

    fn rays(&self, c: (f32, f32), inner: f32, outer: f32, count: usize) {
        for i in 0..count {
            let a = i as f32 / count as f32 * TAU;
            let (s, co) = a.sin_cos();
            self.line(
                (c.0 + inner * co, c.1 + inner * s),
                (c.0 + outer * co, c.1 + outer * s),
            );
        }
    }

    fn magnifier(&self) {
        self.fill_circle((10.5, 10.5), 6.5);
        self.circle((10.5, 10.5), 6.5);
        self.line((15.3, 15.3), (20.5, 20.5));
    }

    fn eye(&self) {
        let outline = [
            (2.5, 12.0),
            (5.5, 8.2),
            (9.0, 6.4),
            (12.0, 6.0),
            (15.0, 6.4),
            (18.5, 8.2),
            (21.5, 12.0),
            (18.5, 15.8),
            (15.0, 17.6),
            (12.0, 18.0),
            (9.0, 17.6),
            (5.5, 15.8),
        ];
        self.fill(&outline);
        self.path(&outline, true);
        self.circle((12.0, 12.0), 2.8);
    }

    fn document(&self) {
        let outline = [
            (6.0, 3.0),
            (14.0, 3.0),
            (18.5, 7.5),
            (18.5, 21.0),
            (6.0, 21.0),
        ];
        self.fill(&outline);
        self.path(&outline, true);
        self.path(&[(14.0, 3.0), (14.0, 7.5), (18.5, 7.5)], false);
    }

    /// An oblong with round ends, filling the box `min`..`max`.
    fn slot(&self, min: (f32, f32), max: (f32, f32)) {
        let r = (max.1 - min.1) / 2.0;
        let cy = (min.1 + max.1) / 2.0;
        let mut outline = Pen::arc((max.0 - r, cy), r, -0.25, 0.25);
        outline.extend(Pen::arc((min.0 + r, cy), r, 0.25, 0.75));
        self.fill(&outline);
        self.path(&outline, true);
    }

    fn corners(&self) {
        self.path(&[(3.0, 8.0), (3.0, 3.0), (8.0, 3.0)], false);
        self.path(&[(16.0, 3.0), (21.0, 3.0), (21.0, 8.0)], false);
        self.path(&[(21.0, 16.0), (21.0, 21.0), (16.0, 21.0)], false);
        self.path(&[(8.0, 21.0), (3.0, 21.0), (3.0, 16.0)], false);
    }
}

/// Draw `icon` centred in `rect`.
pub fn paint(painter: &Painter, rect: Rect, icon: Icon, color: Color32, tone: Option<Color32>) {
    let side = rect.width().min(rect.height());
    let scale = side / 24.0;
    let pen = Pen {
        painter,
        origin: rect.center() - egui::vec2(12.0, 12.0) * scale,
        scale,
        stroke: Stroke::new((1.5 * scale).max(1.15), color),
        tone,
    };
    match icon {
        Icon::Home => {
            pen.fill_rect((5.5, 10.0), (18.5, 20.0));
            pen.path(&[(3.0, 11.0), (12.0, 3.5), (21.0, 11.0)], false);
            pen.path(&[(5.5, 9.5), (5.5, 20.0), (18.5, 20.0), (18.5, 9.5)], false);
            pen.path(
                &[(10.0, 20.0), (10.0, 14.0), (14.0, 14.0), (14.0, 20.0)],
                false,
            );
        }
        Icon::Folder => {
            pen.fill_rect((3.0, 8.5), (21.0, 19.0));
            pen.path(
                &[
                    (3.0, 6.0),
                    (9.0, 6.0),
                    (11.0, 8.5),
                    (21.0, 8.5),
                    (21.0, 19.0),
                    (3.0, 19.0),
                ],
                true,
            );
        }
        Icon::Close => {
            pen.line((6.0, 6.0), (18.0, 18.0));
            pen.line((18.0, 6.0), (6.0, 18.0));
        }
        Icon::Plus => {
            pen.line((12.0, 5.0), (12.0, 19.0));
            pen.line((5.0, 12.0), (19.0, 12.0));
        }
        Icon::Help => {
            pen.fill_circle((12.0, 12.0), 9.0);
            pen.circle((12.0, 12.0), 9.0);
            let mut hook = Pen::arc((12.0, 9.6), 2.9, -0.5, 0.2);
            hook.push((12.0, 13.4));
            hook.push((12.0, 14.2));
            pen.path(&hook, false);
            pen.dot((12.0, 17.0), 1.0);
        }
        Icon::Search => pen.magnifier(),
        Icon::Dots => {
            for x in [6.0, 12.0, 18.0] {
                pen.dot((x, 12.0), 1.6);
            }
        }
        Icon::Grip => {
            for x in [9.0, 15.0] {
                for y in [6.0, 12.0, 18.0] {
                    pen.dot((x, y), 1.5);
                }
            }
        }
        Icon::ChevronDown => pen.path(&[(7.0, 9.5), (12.0, 14.5), (17.0, 9.5)], false),
        Icon::ChevronUp => pen.path(&[(7.0, 14.5), (12.0, 9.5), (17.0, 14.5)], false),
        Icon::ChevronRight => pen.path(&[(9.5, 7.0), (14.5, 12.0), (9.5, 17.0)], false),
        Icon::Eye => pen.eye(),
        Icon::EyeOff => {
            pen.eye();
            pen.line((4.5, 4.5), (19.5, 19.5));
        }
        Icon::Document => pen.document(),
        Icon::Fit => {
            pen.corners();
            pen.rect((8.0, 8.0), (16.0, 16.0));
        }
        Icon::ZoomIn => {
            pen.magnifier();
            pen.line((10.5, 7.5), (10.5, 13.5));
            pen.line((7.5, 10.5), (13.5, 10.5));
        }
        Icon::ZoomOut => {
            pen.magnifier();
            pen.line((7.5, 10.5), (13.5, 10.5));
        }
        Icon::Sun => {
            pen.fill_circle((12.0, 12.0), 4.2);
            pen.circle((12.0, 12.0), 4.2);
            pen.rays((12.0, 12.0), 6.8, 9.4, 8);
        }
        Icon::Moon => {
            // A crescent: most of a circle, closed by a smaller arc.
            let mut outline = Pen::arc((11.0, 12.0), 8.5, 0.1, 0.9);
            let inner = Pen::arc((15.5, 12.0), 5.5, 0.82, 0.18);
            outline.extend(inner);
            pen.path(&outline, true);
        }
        Icon::Sidebar => {
            pen.fill_rect((3.0, 4.0), (9.0, 20.0));
            pen.painter.rect_stroke(
                Rect::from_min_max(pen.p(3.0, 4.0), pen.p(21.0, 20.0)),
                2.0 * scale,
                pen.stroke,
                egui::StrokeKind::Middle,
            );
            pen.line((9.0, 4.0), (9.0, 20.0));
        }
        Icon::SidebarRight => {
            pen.fill_rect((15.0, 4.0), (21.0, 20.0));
            pen.painter.rect_stroke(
                Rect::from_min_max(pen.p(3.0, 4.0), pen.p(21.0, 20.0)),
                2.0 * scale,
                pen.stroke,
                egui::StrokeKind::Middle,
            );
            pen.line((15.0, 4.0), (15.0, 20.0));
        }
        Icon::Save | Icon::SaveAs => {
            let outline = [
                (4.0, 4.0),
                (16.5, 4.0),
                (20.0, 7.5),
                (20.0, 20.0),
                (4.0, 20.0),
            ];
            pen.fill(&outline);
            pen.path(&outline, true);
            pen.path(&[(8.0, 4.0), (8.0, 9.0), (15.0, 9.0), (15.0, 4.0)], false);
            if icon == Icon::SaveAs {
                pen.line((12.0, 12.5), (12.0, 17.5));
                pen.line((9.5, 15.0), (14.5, 15.0));
            } else {
                pen.path(
                    &[(8.0, 20.0), (8.0, 14.0), (16.0, 14.0), (16.0, 20.0)],
                    false,
                );
            }
        }
        Icon::New => {
            pen.document();
            pen.line((12.0, 11.0), (12.0, 17.0));
            pen.line((9.0, 14.0), (15.0, 14.0));
        }
        Icon::Undo => {
            pen.path(&[(8.5, 5.0), (4.5, 9.0), (8.5, 13.0)], false);
            let mut curve = vec![(4.5, 9.0), (14.0, 9.0)];
            curve.extend(Pen::arc((14.0, 14.0), 5.0, -0.25, 0.25));
            curve.push((9.0, 19.0));
            pen.path(&curve, false);
        }
        Icon::Redo => {
            pen.path(&[(15.5, 5.0), (19.5, 9.0), (15.5, 13.0)], false);
            let mut curve = vec![(19.5, 9.0), (10.0, 9.0)];
            curve.extend(Pen::arc((10.0, 14.0), 5.0, 0.75, 0.25));
            curve.push((15.0, 19.0));
            pen.path(&curve, false);
        }
        Icon::Pointer => {
            // An arrow pointer; the outline is not convex, so two fills.
            pen.fill(&[(5.0, 3.0), (19.0, 11.5), (12.5, 13.0)]);
            pen.fill(&[(5.0, 3.0), (12.5, 13.0), (9.5, 20.0)]);
            pen.path(&[(5.0, 3.0), (19.0, 11.5), (12.5, 13.0), (9.5, 20.0)], true);
        }
        Icon::RoundHole => {
            pen.fill_circle((12.0, 12.0), 7.5);
            pen.circle((12.0, 12.0), 7.5);
        }
        Icon::RectCutout => pen.rect((3.5, 6.0), (20.5, 18.0)),
        Icon::MountingHole => {
            pen.fill_circle((12.0, 12.0), 6.5);
            pen.circle((12.0, 12.0), 6.5);
            pen.line((12.0, 2.5), (12.0, 21.5));
            pen.line((2.5, 12.0), (21.5, 12.0));
        }
        Icon::MountingSlot => {
            pen.slot((2.5, 7.5), (21.5, 16.5));
            pen.line((12.0, 9.5), (12.0, 14.5));
            pen.line((9.5, 12.0), (14.5, 12.0));
        }
        Icon::Text => {
            pen.path(&[(5.0, 7.5), (5.0, 5.0), (19.0, 5.0), (19.0, 7.5)], false);
            pen.line((12.0, 5.0), (12.0, 19.5));
            pen.line((9.0, 19.5), (15.0, 19.5));
        }
        Icon::Gauge => {
            // An open-bottomed dial with tick marks and a needle.
            let arc = Pen::arc((12.0, 13.5), 9.0, 0.4, 1.1);
            let mut wedge = arc.clone();
            wedge.push((12.0, 13.5));
            pen.fill(&wedge);
            pen.path(&arc, false);
            pen.line((12.0, 4.5), (12.0, 7.5));
            pen.line((3.4, 11.2), (6.2, 12.0));
            pen.line((20.6, 11.2), (17.8, 12.0));
            pen.line((12.0, 13.5), (16.5, 8.5));
            pen.dot((12.0, 13.5), 1.4);
        }
        Icon::AutoHoles => {
            pen.rect((5.0, 2.5), (19.0, 21.5));
            for c in [(9.0, 6.0), (15.0, 6.0), (9.0, 18.0), (15.0, 18.0)] {
                pen.dot(c, 1.5);
            }
        }
        Icon::AutoSlots => {
            pen.rect((5.0, 2.5), (19.0, 21.5));
            for y in [6.0, 18.0] {
                pen.line((7.5, y), (10.5, y));
                pen.line((13.5, y), (16.5, y));
            }
        }
        Icon::Check => {
            pen.fill_circle((12.0, 12.0), 9.0);
            pen.circle((12.0, 12.0), 9.0);
            pen.path(&[(7.5, 12.3), (10.8, 15.5), (16.5, 8.8)], false);
        }
        Icon::Trash => {
            pen.fill(&[(6.5, 7.5), (17.5, 7.5), (16.5, 20.5), (7.5, 20.5)]);
            pen.path(&[(6.5, 7.5), (7.5, 20.5), (16.5, 20.5), (17.5, 7.5)], false);
            pen.line((4.0, 7.5), (20.0, 7.5));
            pen.path(&[(9.5, 7.5), (9.5, 4.0), (14.5, 4.0), (14.5, 7.5)], false);
            pen.line((10.5, 11.0), (10.5, 17.0));
            pen.line((13.5, 11.0), (13.5, 17.0));
        }
        Icon::Pencil => {
            let body = [(15.5, 3.5), (20.5, 8.5), (9.0, 20.0), (4.0, 15.0)];
            pen.fill(&body);
            pen.path(&[(4.0, 15.0), (15.5, 3.5), (20.5, 8.5), (9.0, 20.0)], false);
            pen.path(&[(4.0, 15.0), (3.5, 20.5), (9.0, 20.0)], false);
            pen.line((13.0, 6.0), (18.0, 11.0));
        }
        Icon::Svg => {
            // A drawn curve between two handles.
            pen.document();
            pen.path(&Pen::arc((12.0, 17.5), 3.5, 0.5, 1.0), false);
        }
        Icon::Dxf => {
            pen.document();
            pen.painter.rect_stroke(
                Rect::from_min_max(pen.p(9.0, 11.5), pen.p(15.0, 17.5)),
                0.0,
                pen.stroke,
                egui::StrokeKind::Middle,
            );
        }
        Icon::Step => {
            // A cube.
            let top = [(12.0, 3.0), (20.0, 7.5), (12.0, 12.0), (4.0, 7.5)];
            pen.fill(&top);
            pen.path(&top, true);
            pen.path(
                &[
                    (4.0, 7.5),
                    (4.0, 16.5),
                    (12.0, 21.0),
                    (20.0, 16.5),
                    (20.0, 7.5),
                ],
                false,
            );
            pen.line((12.0, 12.0), (12.0, 21.0));
        }
        Icon::OneToOne => {
            pen.path(&[(4.5, 8.5), (7.0, 6.5), (7.0, 17.5)], false);
            pen.path(&[(15.5, 8.5), (18.0, 6.5), (18.0, 17.5)], false);
            pen.dot((12.0, 9.5), 1.1);
            pen.dot((12.0, 14.5), 1.1);
        }
        Icon::Grid => {
            pen.rect((3.5, 3.5), (20.5, 20.5));
            pen.line((9.2, 3.5), (9.2, 20.5));
            pen.line((14.8, 3.5), (14.8, 20.5));
            pen.line((3.5, 9.2), (20.5, 9.2));
            pen.line((3.5, 14.8), (20.5, 14.8));
        }
        Icon::Rails => {
            pen.fill_rect((3.0, 4.0), (21.0, 8.0));
            pen.fill_rect((3.0, 16.0), (21.0, 20.0));
            pen.line((3.0, 4.0), (21.0, 4.0));
            pen.line((3.0, 8.0), (21.0, 8.0));
            pen.line((3.0, 16.0), (21.0, 16.0));
            pen.line((3.0, 20.0), (21.0, 20.0));
        }
        Icon::Ruler => {
            pen.rect((2.5, 8.0), (21.5, 16.0));
            for x in [6.5, 10.2, 13.8, 17.5] {
                pen.line((x, 8.0), (x, 11.5));
            }
        }
        Icon::Warning => {
            let outline = [(12.0, 3.5), (21.5, 20.0), (2.5, 20.0)];
            pen.fill(&outline);
            pen.path(&outline, true);
            pen.line((12.0, 9.5), (12.0, 14.5));
            pen.dot((12.0, 17.2), 1.0);
        }
        Icon::Monitor => {
            pen.rect((3.0, 4.0), (21.0, 16.0));
            pen.line((12.0, 16.0), (12.0, 20.0));
            pen.line((8.0, 20.0), (16.0, 20.0));
        }
        Icon::Reset => {
            // Three quarters of a turn, ending in an arrow at the upper left.
            pen.path(&Pen::arc((12.0, 12.5), 7.5, -0.17, 0.67), false);
            pen.path(&[(3.7, 5.7), (8.4, 5.9), (6.1, 9.9)], false);
        }
        Icon::Panel => {
            // A front panel: mounting holes, a jack, a cutout.
            pen.rect((6.0, 2.0), (18.0, 22.0));
            pen.dot((9.0, 4.8), 0.9);
            pen.dot((15.0, 4.8), 0.9);
            pen.dot((9.0, 19.2), 0.9);
            pen.dot((15.0, 19.2), 0.9);
            pen.circle((12.0, 9.5), 2.3);
            pen.line((9.5, 15.0), (14.5, 15.0));
        }
    }
}
