//! STEP AP214 exporter for flat panels.
//!
//! The panel sits in the XY plane. Z = 0 is the back face, Z = T is the front
//! face. All dimensions in mm. Round holes and rect cutouts are through-cuts.
//! Text labels and gauges are ignored (the silk layer has no 3-D geometry).
//!
//! Orientation follows ISO 10303-42: every face's topological normal (the
//! surface normal, flipped when `same_sense` is false) points out of the
//! material, outer loops run counter-clockwise about that normal and inner
//! loops clockwise, so each edge is used once in each direction.

use std::time::{SystemTime, UNIX_EPOCH};

use crate::model::{Feature, Panel};
use crate::numfmt::to_fixed;

/// Thickness of the exported solid.
pub const PANEL_THICKNESS_MM: f64 = 1.0;

const T: f64 = PANEL_THICKNESS_MM;

/// STEP entity instance id (`#123`).
type Id = usize;

/// Format a number for STEP (always needs a decimal point).
fn f(n: f64) -> String {
    to_fixed(n, 6)
}

fn flag(b: bool) -> &'static str {
    if b {
        ".T."
    } else {
        ".F."
    }
}

fn refs(ids: &[Id]) -> String {
    ids.iter()
        .map(|id| format!("#{id}"))
        .collect::<Vec<_>>()
        .join(",")
}

// ---------------------------------------------------------------------------
// Tiny entity builder. Every method appends entities and returns the id of
// the last one.
// ---------------------------------------------------------------------------

struct StepBuilder {
    lines: Vec<String>,
    next: Id,
}

impl StepBuilder {
    fn new() -> Self {
        Self {
            lines: Vec::new(),
            next: 1,
        }
    }

    fn add(&mut self, def: impl AsRef<str>) -> Id {
        let id = self.next;
        self.next += 1;
        self.lines.push(format!("#{id} = {};", def.as_ref()));
        id
    }

    fn pt(&mut self, x: f64, y: f64, z: f64) -> Id {
        self.add(format!("CARTESIAN_POINT('',({},{},{}))", f(x), f(y), f(z)))
    }

    fn dir(&mut self, x: f64, y: f64, z: f64) -> Id {
        self.add(format!("DIRECTION('',({},{},{}))", f(x), f(y), f(z)))
    }

    fn ax2(&mut self, origin: Id, norm: Id, reference: Id) -> Id {
        self.add(format!(
            "AXIS2_PLACEMENT_3D('',#{origin},#{norm},#{reference})"
        ))
    }

    fn vtx(&mut self, pt: Id) -> Id {
        self.add(format!("VERTEX_POINT('',#{pt})"))
    }

    fn line(&mut self, origin_pt: Id, direction: Id, mag: f64) -> Id {
        let v = self.add(format!("VECTOR('',#{direction},{})", f(mag)));
        self.add(format!("LINE('',#{origin_pt},#{v})"))
    }

    fn circle(&mut self, origin: Id, norm: Id, reference: Id, r: f64) -> Id {
        let ax = self.ax2(origin, norm, reference);
        self.add(format!("CIRCLE('',#{ax},{})", f(r)))
    }

    fn plane(&mut self, origin: Id, norm: Id, reference: Id) -> Id {
        let ax = self.ax2(origin, norm, reference);
        self.add(format!("PLANE('',#{ax})"))
    }

    fn cylinder(&mut self, origin: Id, norm: Id, reference: Id, r: f64) -> Id {
        let ax = self.ax2(origin, norm, reference);
        self.add(format!("CYLINDRICAL_SURFACE('',#{ax},{})", f(r)))
    }

    fn edge(&mut self, v1: Id, v2: Id, curve: Id) -> Id {
        self.add(format!("EDGE_CURVE('',#{v1},#{v2},#{curve},.T.)"))
    }

    /// A straight edge from `v1` to `v2`, starting at `origin_pt` and running
    /// `mag` along `direction`.
    fn line_edge(&mut self, v1: Id, v2: Id, origin_pt: Id, direction: Id, mag: f64) -> Id {
        let curve = self.line(origin_pt, direction, mag);
        self.edge(v1, v2, curve)
    }

    /// An `EDGE_LOOP` over the given `(edge, forward)` pairs, in order.
    fn edge_loop(&mut self, edges: &[(Id, bool)]) -> Id {
        let oriented: Vec<Id> = edges
            .iter()
            .map(|&(edge, fwd)| self.add(format!("ORIENTED_EDGE('',*,*,#{edge},{})", flag(fwd))))
            .collect();
        self.add(format!("EDGE_LOOP('',({}))", refs(&oriented)))
    }

    fn outer_bound(&mut self, edge_loop: Id, same: bool) -> Id {
        self.add(format!("FACE_OUTER_BOUND('',#{edge_loop},{})", flag(same)))
    }

    fn inner_bound(&mut self, edge_loop: Id, same: bool) -> Id {
        self.add(format!("FACE_BOUND('',#{edge_loop},{})", flag(same)))
    }

    fn face(&mut self, bounds: &[Id], surface: Id, same: bool) -> Id {
        self.add(format!(
            "ADVANCED_FACE('',({}),#{surface},{})",
            refs(bounds),
            flag(same)
        ))
    }
}

/// Faces collected while building, closed into a shell at the end.
#[derive(Default)]
struct Shell {
    faces: Vec<Id>,
    /// Inner bounds (holes) of the bottom face (z = 0).
    bottom_inners: Vec<Id>,
    /// Inner bounds (holes) of the top face (z = T).
    top_inners: Vec<Id>,
}

// ---------------------------------------------------------------------------
// Main builder
// ---------------------------------------------------------------------------

/// Export the panel as a STEP solid. `timestamp` goes into the file header;
/// use [`iso8601_utc_now`] for the current time.
pub fn export_stp(panel: &Panel, timestamp: &str) -> String {
    let mut s = StepBuilder::new();
    let (w, h) = (panel.width, panel.height);
    let mut shell = Shell::default();

    // ---- Eight box corner vertices ----
    let b_p = [
        s.pt(0.0, 0.0, 0.0),
        s.pt(w, 0.0, 0.0),
        s.pt(w, h, 0.0),
        s.pt(0.0, h, 0.0),
    ];
    let t_p = [
        s.pt(0.0, 0.0, T),
        s.pt(w, 0.0, T),
        s.pt(w, h, T),
        s.pt(0.0, h, T),
    ];
    let b_v = b_p.map(|p| s.vtx(p));
    let t_v = t_p.map(|p| s.vtx(p));

    // Direction primitives (reused)
    let d_px = s.dir(1.0, 0.0, 0.0);
    let d_nx = s.dir(-1.0, 0.0, 0.0);
    let d_py = s.dir(0.0, 1.0, 0.0);
    let d_ny = s.dir(0.0, -1.0, 0.0);
    let d_pz = s.dir(0.0, 0.0, 1.0);
    let d_nz = s.dir(0.0, 0.0, -1.0);

    // ---- Bottom perimeter edges (z=0): 0→1 (+X), 1→2 (+Y), 2→3 (-X), 3→0 (-Y) ----
    let b0 = s.line_edge(b_v[0], b_v[1], b_p[0], d_px, w);
    let b1 = s.line_edge(b_v[1], b_v[2], b_p[1], d_py, h);
    let b2 = s.line_edge(b_v[2], b_v[3], b_p[2], d_nx, w);
    let b3 = s.line_edge(b_v[3], b_v[0], b_p[3], d_ny, h);

    // ---- Top perimeter edges (z=T) ----
    let t0 = s.line_edge(t_v[0], t_v[1], t_p[0], d_px, w);
    let t1 = s.line_edge(t_v[1], t_v[2], t_p[1], d_py, h);
    let t2 = s.line_edge(t_v[2], t_v[3], t_p[2], d_nx, w);
    let t3 = s.line_edge(t_v[3], t_v[0], t_p[3], d_ny, h);

    // ---- Vertical pillar edges ----
    let v0 = s.line_edge(b_v[0], t_v[0], b_p[0], d_pz, T);
    let v1 = s.line_edge(b_v[1], t_v[1], b_p[1], d_pz, T);
    let v2 = s.line_edge(b_v[2], t_v[2], b_p[2], d_pz, T);
    let v3 = s.line_edge(b_v[3], t_v[3], b_p[3], d_pz, T);

    // ---- Bottom face (z=0, normal -Z) ----
    // Outward normal is -Z, so the loop runs clockwise seen from +Z:
    // 0→3→2→1→0, i.e. the bottom edges reversed. Inner bounds are added once
    // the holes are known.
    let bf_loop = s.edge_loop(&[(b3, false), (b2, false), (b1, false), (b0, false)]);
    let bf_outer = s.outer_bound(bf_loop, true);
    let bf_surf = s.plane(b_p[0], d_nz, d_px);

    // ---- Top face (z=T, normal +Z): counter-clockwise seen from +Z ----
    let tf_loop = s.edge_loop(&[(t0, true), (t1, true), (t2, true), (t3, true)]);
    let tf_outer = s.outer_bound(tf_loop, true);
    let tf_surf = s.plane(t_p[0], d_pz, d_px);

    // ---- Four perimeter side faces ----
    // (loop, plane origin, plane normal, plane reference direction)
    let sides = [
        // Front (y=0, normal -Y)
        (
            [(b0, true), (v1, true), (t0, false), (v0, false)],
            b_p[0],
            d_ny,
            d_px,
        ),
        // Right (x=W, normal +X)
        (
            [(b1, true), (v2, true), (t1, false), (v1, false)],
            b_p[1],
            d_px,
            d_py,
        ),
        // Back (y=H, normal +Y)
        (
            [(b2, true), (v3, true), (t2, false), (v2, false)],
            b_p[2],
            d_py,
            d_nx,
        ),
        // Left (x=0, normal -X)
        (
            [(b3, true), (v0, true), (t3, false), (v3, false)],
            b_p[3],
            d_nx,
            d_ny,
        ),
    ];
    for (edges, origin, norm, reference) in sides {
        let lp = s.edge_loop(&edges);
        let ob = s.outer_bound(lp, true);
        let surf = s.plane(origin, norm, reference);
        shell.faces.push(s.face(&[ob], surf, true));
    }

    // ---- Holes and cutouts ----
    for feat in &panel.features {
        match feat {
            Feature::RoundHole(h) => add_round_hole(&mut s, &mut shell, h.x, h.y, h.diameter / 2.0),
            Feature::MountingHole(h) => {
                add_round_hole(&mut s, &mut shell, h.x, h.y, h.diameter / 2.0)
            }
            Feature::MountingSlot(m) if m.is_round() => {
                add_round_hole(&mut s, &mut shell, m.x, m.y, m.end_radius())
            }
            Feature::MountingSlot(m) => add_slot(
                &mut s,
                &mut shell,
                m.x,
                m.y,
                m.half_travel(),
                m.end_radius(),
            ),
            Feature::RectCutout(c) => {
                add_rect_cutout(&mut s, &mut shell, c.x, c.y, c.width, c.height)
            }
            Feature::TextLabel(_) | Feature::Gauge(_) => {}
        }
    }

    // ---- Finalise top and bottom faces (now that all inner bounds exist) ----
    let mut bottom_bounds = vec![bf_outer];
    bottom_bounds.extend(&shell.bottom_inners);
    shell.faces.push(s.face(&bottom_bounds, bf_surf, true));

    let mut top_bounds = vec![tf_outer];
    top_bounds.extend(&shell.top_inners);
    shell.faces.push(s.face(&top_bounds, tf_surf, true));

    // ---- Closed shell + solid ----
    let shell_id = s.add(format!("CLOSED_SHELL('',({}))", refs(&shell.faces)));
    let solid = s.add(format!("MANIFOLD_SOLID_BREP('panel',#{shell_id})"));

    // ---- AP214 product structure ----
    let app_ctx = s.add("APPLICATION_CONTEXT('AUTOMOTIVE_DESIGN')");
    s.add(format!(
        "APPLICATION_PROTOCOL_DEFINITION('draft international standard','automotive_design',1997,#{app_ctx})"
    ));
    let prod_ctx = s.add(format!(
        "PRODUCT_DEFINITION_CONTEXT('part definition',#{app_ctx},'design')"
    ));
    let prod = s.add(format!("PRODUCT('panel','panel','',(#{prod_ctx}))"));
    s.add(format!(
        "PRODUCT_RELATED_PRODUCT_CATEGORY('part',$,(#{prod}))"
    ));
    let formation = s.add(format!(
        "PRODUCT_DEFINITION_FORMATION_WITH_SPECIFIED_SOURCE('','',#{prod},.NOT_KNOWN.)"
    ));
    let prod_def = s.add(format!(
        "PRODUCT_DEFINITION('design','',#{formation},#{prod_ctx})"
    ));
    let prod_shape = s.add(format!("PRODUCT_DEFINITION_SHAPE('','',#{prod_def})"));

    // Units context (mm)
    let mm = s.add("(NAMED_UNIT(*) SI_UNIT(.MILLI.,.METRE.) LENGTH_UNIT())");
    let rad = s.add("(NAMED_UNIT(*) SI_UNIT($,.RADIAN.) PLANE_ANGLE_UNIT())");
    let sr = s.add("(NAMED_UNIT(*) SI_UNIT($,.STERADIAN.) SOLID_ANGLE_UNIT())");
    let repr_ctx = s.add(format!(
        "(GEOMETRIC_REPRESENTATION_CONTEXT(3) GLOBAL_UNIT_ASSIGNED_CONTEXT((#{mm},#{rad},#{sr})) REPRESENTATION_CONTEXT('3D','Representations in 3D'))"
    ));

    let repr = s.add(format!(
        "ADVANCED_BREP_SHAPE_REPRESENTATION('',(#{solid}),#{repr_ctx})"
    ));
    s.add(format!(
        "SHAPE_DEFINITION_REPRESENTATION(#{prod_shape},#{repr})"
    ));

    let mut out = vec![
        "ISO-10303-21;".to_string(),
        "HEADER;".to_string(),
        "FILE_DESCRIPTION(('PanelBoss STEP Export'),'2;1');".to_string(),
        format!("FILE_NAME('panel.stp','{timestamp}',(''),(''),'PanelBoss','','');"),
        "FILE_SCHEMA(('AUTOMOTIVE_DESIGN { 1 0 10303 214 1 1 1 1 }'));".to_string(),
        "ENDSEC;".to_string(),
        "DATA;".to_string(),
    ];
    out.append(&mut s.lines);
    out.push("ENDSEC;".to_string());
    out.push("END-ISO-10303-21;".to_string());
    out.join("\n")
}

// ---------------------------------------------------------------------------
// Hole helpers
// ---------------------------------------------------------------------------

fn add_round_hole(s: &mut StepBuilder, shell: &mut Shell, cx: f64, cy: f64, r: f64) {
    // Two seam points: A at angle 0 (cx+r, cy), B at angle 180 (cx-r, cy).
    // Splitting into two half-faces avoids the repeated-seam-edge problem that
    // causes some readers to render the hole as two D-shaped halves.
    let (b_a_pt, b_b_pt) = (s.pt(cx + r, cy, 0.0), s.pt(cx - r, cy, 0.0));
    let (t_a_pt, t_b_pt) = (s.pt(cx + r, cy, T), s.pt(cx - r, cy, T));
    let (b_a, b_b) = (s.vtx(b_a_pt), s.vtx(b_b_pt));
    let (t_a, t_b) = (s.vtx(t_a_pt), s.vtx(t_b_pt));

    let ref_x = s.dir(1.0, 0.0, 0.0);
    let norm_z = s.dir(0.0, 0.0, 1.0);

    // Circle geometry at each Z level (shared by both arcs at that level)
    let b_centre = s.pt(cx, cy, 0.0);
    let b_circle = s.circle(b_centre, norm_z, ref_x, r);
    let t_centre = s.pt(cx, cy, T);
    let t_circle = s.circle(t_centre, norm_z, ref_x, r);

    // Semicircular arcs, all counter-clockwise seen from +Z
    let b_arc1 = s.edge(b_a, b_b, b_circle); // A→B upper half
    let b_arc2 = s.edge(b_b, b_a, b_circle); // B→A lower half
    let t_arc1 = s.edge(t_a, t_b, t_circle);
    let t_arc2 = s.edge(t_b, t_a, t_circle);

    // Vertical seam edges
    let seam_a = s.line_edge(b_a, t_a, b_a_pt, norm_z, T);
    let seam_b = s.line_edge(b_b, t_b, b_b_pt, norm_z, T);

    let cyl_origin = s.pt(cx, cy, 0.0);
    let cyl = s.cylinder(cyl_origin, norm_z, ref_x, r);

    // The cylinder's own normal points away from the axis, into the panel,
    // so both wall faces are flagged reversed to face the void, and their
    // loops (listed counter-clockwise about the surface normal) are reversed
    // with them.
    // Upper half-cylinder face (+Y side): A_bot → B_bot → B_top → A_top
    let up = s.edge_loop(&[
        (b_arc1, true),
        (seam_b, true),
        (t_arc1, false),
        (seam_a, false),
    ]);
    let up_bound = s.outer_bound(up, false);
    shell.faces.push(s.face(&[up_bound], cyl, false));

    // Lower half-cylinder face (-Y side): B_bot → A_bot → A_top → B_top
    let low = s.edge_loop(&[
        (b_arc2, true),
        (seam_a, true),
        (t_arc2, false),
        (seam_b, false),
    ]);
    let low_bound = s.outer_bound(low, false);
    shell.faces.push(s.face(&[low_bound], cyl, false));

    // Inner bound on the bottom face (normal -Z): counter-clockwise from +Z
    let b_inner = s.edge_loop(&[(b_arc1, true), (b_arc2, true)]);
    shell.bottom_inners.push(s.inner_bound(b_inner, true));

    // Inner bound on the top face (normal +Z): clockwise from +Z
    let t_inner = s.edge_loop(&[(t_arc1, false), (t_arc2, false)]);
    shell.top_inners.push(s.inner_bound(t_inner, true));
}

fn add_rect_cutout(s: &mut StepBuilder, shell: &mut Shell, cx: f64, cy: f64, w: f64, h: f64) {
    let (x0, x1) = (cx - w / 2.0, cx + w / 2.0);
    let (y0, y1) = (cy - h / 2.0, cy + h / 2.0);

    // 8 corner vertices (4 bottom, 4 top)
    let b_p = [
        s.pt(x0, y0, 0.0),
        s.pt(x1, y0, 0.0),
        s.pt(x1, y1, 0.0),
        s.pt(x0, y1, 0.0),
    ];
    let t_p = [
        s.pt(x0, y0, T),
        s.pt(x1, y0, T),
        s.pt(x1, y1, T),
        s.pt(x0, y1, T),
    ];
    let b_v = b_p.map(|p| s.vtx(p));
    let t_v = t_p.map(|p| s.vtx(p));

    let (d_px, d_nx) = (s.dir(1.0, 0.0, 0.0), s.dir(-1.0, 0.0, 0.0));
    let (d_py, d_ny) = (s.dir(0.0, 1.0, 0.0), s.dir(0.0, -1.0, 0.0));
    let d_pz = s.dir(0.0, 0.0, 1.0);

    // Direction and length of the perimeter edge leaving each corner:
    // 0→1 (+X), 1→2 (+Y), 2→3 (-X), 3→0 (-Y)
    let runs = [(d_px, w), (d_py, h), (d_nx, w), (d_ny, h)];

    let be: [Id; 4] = std::array::from_fn(|i| {
        s.line_edge(b_v[i], b_v[(i + 1) % 4], b_p[i], runs[i].0, runs[i].1)
    });
    let te: [Id; 4] = std::array::from_fn(|i| {
        s.line_edge(t_v[i], t_v[(i + 1) % 4], t_p[i], runs[i].0, runs[i].1)
    });
    let ve: [Id; 4] = std::array::from_fn(|i| s.line_edge(b_v[i], t_v[i], b_p[i], d_pz, T));

    // Four side walls. The plane normals point out of the cutout, so each
    // face is flagged reversed to face into the void, and its loop (listed
    // counter-clockwise about the plane normal) is reversed with it.
    // (plane normal, plane reference direction) for the wall starting at corner i
    let walls = [(d_ny, d_px), (d_px, d_py), (d_py, d_nx), (d_nx, d_ny)];
    for (i, (norm, reference)) in walls.into_iter().enumerate() {
        let j = (i + 1) % 4;
        let lp = s.edge_loop_then(
            &[(be[i], true), (ve[j], true), (te[i], false), (ve[i], false)],
            |s| s.plane(b_p[i], norm, reference),
        );
        let ob = s.outer_bound(lp.edge_loop, false);
        shell.faces.push(s.face(&[ob], lp.surface, false));
    }

    // Inner bounds. Both list the perimeter reversed (clockwise from +Z).
    // The top face (normal +Z) uses that as is; the bottom face (normal -Z)
    // needs the opposite, so its bound is flagged reversed.
    let b_inner = s.edge_loop(&[
        (be[0], false),
        (be[3], false),
        (be[2], false),
        (be[1], false),
    ]);
    shell.bottom_inners.push(s.inner_bound(b_inner, false));

    let t_inner = s.edge_loop(&[
        (te[0], false),
        (te[3], false),
        (te[2], false),
        (te[1], false),
    ]);
    shell.top_inners.push(s.inner_bound(t_inner, true));
}

/// A slot: two straight walls joined by two half-cylinders. `half_travel` is
/// the offset from the centre to each rounded end's centre, along X or Y.
fn add_slot(
    s: &mut StepBuilder,
    shell: &mut Shell,
    cx: f64,
    cy: f64,
    half_travel: (f64, f64),
    r: f64,
) {
    // `u` runs along the slot, `v` is `u` turned a quarter-turn counter-clockwise.
    let (u, half) = if half_travel.0 > 0.0 {
        ((1.0, 0.0), half_travel.0)
    } else {
        ((0.0, 1.0), half_travel.1)
    };
    let v = (-u.1, u.0);
    let length = 2.0 * half;

    // The two end centres, and the four points where a straight wall meets
    // an arc, in counter-clockwise order seen from +Z:
    //   p[0] → arc about the far end → p[1] → straight → p[2]
    //        → arc about the near end → p[3] → straight → p[0]
    let far = (cx + u.0 * half, cy + u.1 * half);
    let near = (cx - u.0 * half, cy - u.1 * half);
    let corners = [
        (far.0 - v.0 * r, far.1 - v.1 * r),
        (far.0 + v.0 * r, far.1 + v.1 * r),
        (near.0 + v.0 * r, near.1 + v.1 * r),
        (near.0 - v.0 * r, near.1 - v.1 * r),
    ];

    let b_p = corners.map(|(x, y)| s.pt(x, y, 0.0));
    let t_p = corners.map(|(x, y)| s.pt(x, y, T));
    let b_v = b_p.map(|p| s.vtx(p));
    let t_v = t_p.map(|p| s.vtx(p));

    let d_u = s.dir(u.0, u.1, 0.0);
    let d_nu = s.dir(-u.0, -u.1, 0.0);
    let d_v = s.dir(v.0, v.1, 0.0);
    let d_nv = s.dir(-v.0, -v.1, 0.0);
    let ref_x = s.dir(1.0, 0.0, 0.0);
    let norm_z = s.dir(0.0, 0.0, 1.0);

    // The outline at one Z level: [far arc, straight back, near arc, straight out].
    let outline = |s: &mut StepBuilder, z: f64, pts: [Id; 4], vs: [Id; 4]| -> [Id; 4] {
        let far_centre = s.pt(far.0, far.1, z);
        let far_circle = s.circle(far_centre, norm_z, ref_x, r);
        let near_centre = s.pt(near.0, near.1, z);
        let near_circle = s.circle(near_centre, norm_z, ref_x, r);
        [
            s.edge(vs[0], vs[1], far_circle),
            s.line_edge(vs[1], vs[2], pts[1], d_nu, length),
            s.edge(vs[2], vs[3], near_circle),
            s.line_edge(vs[3], vs[0], pts[3], d_u, length),
        ]
    };
    let be = outline(s, 0.0, b_p, b_v);
    let te = outline(s, T, t_p, t_v);
    let ve: [Id; 4] = std::array::from_fn(|i| s.line_edge(b_v[i], t_v[i], b_p[i], norm_z, T));

    // Walls. Each surface's own normal points away from the slot, into the
    // panel, so every face is flagged reversed to face the void, and its loop
    // (listed counter-clockwise about the surface normal) is reversed with it.
    for i in 0..4 {
        let j = (i + 1) % 4;
        let surface = match i {
            0 => {
                let origin = s.pt(far.0, far.1, 0.0);
                s.cylinder(origin, norm_z, ref_x, r)
            }
            1 => s.plane(b_p[1], d_v, d_nu),
            2 => {
                let origin = s.pt(near.0, near.1, 0.0);
                s.cylinder(origin, norm_z, ref_x, r)
            }
            _ => s.plane(b_p[3], d_nv, d_u),
        };
        let wall = s.edge_loop(&[(be[i], true), (ve[j], true), (te[i], false), (ve[i], false)]);
        let bound = s.outer_bound(wall, false);
        shell.faces.push(s.face(&[bound], surface, false));
    }

    // Inner bounds. Both list the outline reversed (clockwise from +Z): right
    // for the top face, flagged reversed for the bottom face.
    let b_inner = s.edge_loop(&[
        (be[3], false),
        (be[2], false),
        (be[1], false),
        (be[0], false),
    ]);
    shell.bottom_inners.push(s.inner_bound(b_inner, false));
    let t_inner = s.edge_loop(&[
        (te[3], false),
        (te[2], false),
        (te[1], false),
        (te[0], false),
    ]);
    shell.top_inners.push(s.inner_bound(t_inner, true));
}

struct LoopAndSurface {
    edge_loop: Id,
    surface: Id,
}

impl StepBuilder {
    /// Emit the oriented edges, then the surface, then the loop. This is the
    /// entity order the original exporter used for cutout walls; keeping it
    /// keeps the entity numbering of existing exports.
    fn edge_loop_then(
        &mut self,
        edges: &[(Id, bool)],
        surface: impl FnOnce(&mut Self) -> Id,
    ) -> LoopAndSurface {
        let oriented: Vec<Id> = edges
            .iter()
            .map(|&(edge, fwd)| self.add(format!("ORIENTED_EDGE('',*,*,#{edge},{})", flag(fwd))))
            .collect();
        let surface = surface(self);
        let edge_loop = self.add(format!("EDGE_LOOP('',({}))", refs(&oriented)));
        LoopAndSurface { edge_loop, surface }
    }
}

// ---------------------------------------------------------------------------
// Timestamp
// ---------------------------------------------------------------------------

/// Current UTC time as `YYYY-MM-DDTHH:MM:SS.mmmZ`.
pub fn iso8601_utc_now() -> String {
    let since_epoch = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    iso8601_utc(since_epoch.as_secs(), since_epoch.subsec_millis())
}

fn iso8601_utc(unix_secs: u64, millis: u32) -> String {
    let days = (unix_secs / 86_400) as i64;
    let secs = unix_secs % 86_400;

    // Civil date from day count (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + if month <= 2 { 1 } else { 0 };

    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}.{millis:03}Z",
        secs / 3600,
        secs % 3600 / 60,
        secs % 60
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn iso8601() {
        assert_eq!(iso8601_utc(0, 0), "1970-01-01T00:00:00.000Z");
        assert_eq!(iso8601_utc(1_778_371_200, 7), "2026-05-10T00:00:00.007Z");
        assert_eq!(iso8601_utc(951_782_399, 999), "2000-02-28T23:59:59.999Z");
        assert_eq!(iso8601_utc(951_825_600, 0), "2000-02-29T12:00:00.000Z");
    }
}
