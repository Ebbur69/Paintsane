//! QuickShape, as in Procreate: a stroke held still at its end snaps to a clean line, arc,
//! polyline, ellipse, triangle or quadrilateral. While the pen stays down, dragging scales and
//! turns it; a second finger makes it regular (circle, square, equilateral triangle) and turns
//! it in 15° steps. After the pen lifts, "Edit Shape" shows its nodes to drag.

pub type P = (f32, f32);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Line,
    Arc,
    Polyline,
    Triangle,
    Quad,
    Ellipse,
}

/// A clean shape.
#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    Line(P, P),
    /// Start, a point on the arc, end.
    Arc(P, P, P),
    Poly { pts: Vec<P>, closed: bool },
    Ellipse { c: P, a: f32, b: f32, angle: f32, start: f32 },
}

fn dist(a: P, b: P) -> f32 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

fn seg_dist(p: P, a: P, b: P) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let l2 = dx * dx + dy * dy;
    if l2 < 1e-6 {
        return dist(p, a);
    }
    let t = (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / l2).clamp(0.0, 1.0);
    dist(p, (a.0 + dx * t, a.1 + dy * t))
}

/// Circle through three points: centre and radius.
fn circle3(a: P, b: P, c: P) -> Option<(P, f32)> {
    let d = 2.0 * (a.0 * (b.1 - c.1) + b.0 * (c.1 - a.1) + c.0 * (a.1 - b.1));
    if d.abs() < 1e-4 {
        return None;
    }
    let (a2, b2, c2) = (a.0 * a.0 + a.1 * a.1, b.0 * b.0 + b.1 * b.1, c.0 * c.0 + c.1 * c.1);
    let x = (a2 * (b.1 - c.1) + b2 * (c.1 - a.1) + c2 * (a.1 - b.1)) / d;
    let y = (a2 * (c.0 - b.0) + b2 * (a.0 - c.0) + c2 * (b.0 - a.0)) / d;
    Some(((x, y), dist((x, y), a)))
}

fn wrap(a: f32) -> f32 {
    let t = std::f32::consts::TAU;
    ((a % t) + t) % t
}

/// Points along the arc from `a` through `m` to `b` (a straight line if they are in a row).
fn arc_points(a: P, m: P, b: P) -> Vec<P> {
    let Some((c, r)) = circle3(a, m, b) else { return vec![a, b] };
    if r > 1e5 {
        return vec![a, b];
    }
    let ang = |p: P| (p.1 - c.1).atan2(p.0 - c.0);
    let (t0, tm, t1) = (ang(a), ang(m), ang(b));
    // go the way that passes through m
    let ccw = wrap(tm - t0) < wrap(t1 - t0);
    let sweep = if ccw { wrap(t1 - t0) } else { -wrap(t0 - t1) };
    // enough corners that the curve stays within ~0.3 px; the brush spaces its own dabs
    let n = (sweep.abs() / (2.0 * (1.0 - 0.3 / r.max(1.0)).clamp(-1.0, 1.0).acos()).max(0.01)).ceil().clamp(8.0, 720.0) as usize;
    (0..=n).map(|i| {
        let t = t0 + sweep * i as f32 / n as f32;
        (c.0 + r * t.cos(), c.1 + r * t.sin())
    }).collect()
}

impl Shape {
    pub fn kind(&self) -> Kind {
        match self {
            Shape::Line(..) => Kind::Line,
            Shape::Arc(..) => Kind::Arc,
            Shape::Poly { closed: false, .. } => Kind::Polyline,
            Shape::Poly { pts, .. } if pts.len() == 3 => Kind::Triangle,
            Shape::Poly { .. } => Kind::Quad,
            Shape::Ellipse { .. } => Kind::Ellipse,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Shape::Line(..) => "line",
            Shape::Arc(..) => "arc",
            Shape::Poly { closed: false, .. } => "polyline",
            Shape::Poly { pts, .. } if pts.len() == 3 => "triangle",
            Shape::Poly { .. } if self.is_rect() => "rectangle",
            Shape::Poly { .. } => "quadrilateral",
            Shape::Ellipse { a, b, .. } if (a - b).abs() < 0.01 * a.max(*b) => "circle",
            Shape::Ellipse { .. } => "ellipse",
        }
    }

    fn is_rect(&self) -> bool {
        let Shape::Poly { pts, closed: true } = self else { return false };
        pts.len() == 4
            && (0..4).all(|i| {
                let (a, b, c) = (pts[i], pts[(i + 1) % 4], pts[(i + 2) % 4]);
                let (u, v) = ((b.0 - a.0, b.1 - a.1), (c.0 - b.0, c.1 - b.1));
                (u.0 * v.0 + u.1 * v.1).abs() < 0.02 * (u.0.hypot(u.1) * v.0.hypot(v.1)).max(1e-3)
            })
    }

    /// The path to draw.
    pub fn points(&self) -> Vec<P> {
        match self {
            Shape::Line(a, b) => vec![*a, *b],
            Shape::Arc(a, m, b) => arc_points(*a, *m, *b),
            Shape::Poly { pts, closed } => {
                let mut v = pts.clone();
                if *closed {
                    v.push(pts[0]);
                }
                v
            }
            Shape::Ellipse { c, a, b, angle, start } => {
                let (s, co) = angle.sin_cos();
                let r = a.max(*b).max(1.0);
                let n = (std::f32::consts::TAU / (2.0 * (1.0 - 0.3 / r).clamp(-1.0, 1.0).acos()).max(0.01)).ceil().clamp(24.0, 720.0) as usize;
                (0..=n)
                    .map(|i| {
                        let t = start + std::f32::consts::TAU * i as f32 / n as f32;
                        let (u, v) = (a * t.cos(), b * t.sin());
                        (c.0 + u * co - v * s, c.1 + u * s + v * co)
                    })
                    .collect()
            }
        }
    }

    /// The point it is scaled and turned around while the pen is held: lines and open paths
    /// turn on their start, closed shapes on their middle.
    pub fn anchor(&self) -> P {
        match self {
            Shape::Line(a, _) | Shape::Arc(a, _, _) => *a,
            Shape::Poly { pts, closed: false } => pts[0],
            Shape::Poly { pts, .. } => {
                let n = pts.len() as f32;
                (pts.iter().map(|p| p.0).sum::<f32>() / n, pts.iter().map(|p| p.1).sum::<f32>() / n)
            }
            Shape::Ellipse { c, .. } => *c,
        }
    }

    /// Scaled by `k` and turned by `rot` (radians) around `o`.
    pub fn transformed(&self, o: P, k: f32, rot: f32) -> Shape {
        let (s, co) = rot.sin_cos();
        let f = |p: &P| {
            let (dx, dy) = (p.0 - o.0, p.1 - o.1);
            (o.0 + k * (dx * co - dy * s), o.1 + k * (dx * s + dy * co))
        };
        match self {
            Shape::Line(a, b) => Shape::Line(f(a), f(b)),
            Shape::Arc(a, m, b) => Shape::Arc(f(a), f(m), f(b)),
            Shape::Poly { pts, closed } => Shape::Poly { pts: pts.iter().map(f).collect(), closed: *closed },
            Shape::Ellipse { c, a, b, angle, start } => Shape::Ellipse { c: f(c), a: a * k, b: b * k, angle: angle + rot, start: *start },
        }
    }

    /// Regular version (Procreate's second finger): circle, square, equilateral triangle.
    /// Other shapes stay as they are.
    pub fn regular(&self) -> Shape {
        match self {
            Shape::Ellipse { c, a, b, angle, start } => {
                let r = (a + b) / 2.0;
                Shape::Ellipse { c: *c, a: r, b: r, angle: *angle, start: *start }
            }
            Shape::Poly { pts, closed: true } if pts.len() == 3 || pts.len() == 4 => {
                let n = pts.len();
                let o = self.anchor();
                // same middle, same average reach, first corner keeps its direction
                let r = pts.iter().map(|p| dist(*p, o)).sum::<f32>() / n as f32;
                let t0 = (pts[0].1 - o.1).atan2(pts[0].0 - o.0);
                // keep the corner order's turning direction
                let cross = (pts[1].0 - pts[0].0) * (pts[2].1 - pts[1].1) - (pts[1].1 - pts[0].1) * (pts[2].0 - pts[1].0);
                let dir = if cross >= 0.0 { 1.0 } else { -1.0 };
                let mut out: Vec<P> = (0..n).map(|i| {
                    let t = t0 + dir * std::f32::consts::TAU * i as f32 / n as f32;
                    (o.0 + r * t.cos(), o.1 + r * t.sin())
                }).collect();
                if n == 4 {
                    // a square sits upright if the original was nearly so
                    let e = (pts[1].1 - pts[0].1).atan2(pts[1].0 - pts[0].0);
                    let side = (out[1].1 - out[0].1).atan2(out[1].0 - out[0].0);
                    let snap = (e / std::f32::consts::FRAC_PI_2).round() * std::f32::consts::FRAC_PI_2;
                    let want = if (e - snap).abs() < 0.15 { snap } else { e };
                    let fix = want - side;
                    out = Shape::Poly { pts: out, closed: true }.transformed(o, 1.0, fix).nodes();
                }
                Shape::Poly { pts: out, closed: true }
            }
            s => s.clone(),
        }
    }

    /// Handles for Edit Shape.
    pub fn nodes(&self) -> Vec<P> {
        match self {
            Shape::Line(a, b) => vec![*a, *b],
            Shape::Arc(a, m, b) => vec![*a, *m, *b],
            Shape::Poly { pts, .. } => pts.clone(),
            Shape::Ellipse { c, a, b, angle, .. } => {
                let (s, co) = angle.sin_cos();
                vec![(c.0 + a * co, c.1 + a * s), (c.0 - b * s, c.1 + b * co), (c.0 - a * co, c.1 - a * s), (c.0 + b * s, c.1 - b * co)]
            }
        }
    }

    /// Edit Shape: node `i` dragged to `p`. Ellipse nodes set that axis's radius (a circle stays
    /// a circle).
    pub fn move_node(&mut self, i: usize, p: P) {
        match self {
            Shape::Line(a, b) => *(if i == 0 { a } else { b }) = p,
            Shape::Arc(a, m, b) => *[a, m, b].into_iter().nth(i.min(2)).unwrap() = p,
            Shape::Poly { pts, .. } => {
                if let Some(q) = pts.get_mut(i) {
                    *q = p;
                }
            }
            Shape::Ellipse { c, a, b, angle, .. } => {
                let circle = (*a - *b).abs() < 0.01 * a.max(*b);
                let (s, co) = angle.sin_cos();
                let (dx, dy) = (p.0 - c.0, p.1 - c.1);
                let along_a = (dx * co + dy * s).abs();
                let along_b = (-dx * s + dy * co).abs();
                if circle {
                    let r = dx.hypot(dy).max(1.0);
                    (*a, *b) = (r, r);
                } else if i % 2 == 0 {
                    *a = along_a.max(1.0);
                } else {
                    *b = along_b.max(1.0);
                }
            }
        }
    }

    /// Conversions Edit Shape offers for this shape: (label, shape).
    pub fn alternatives(&self) -> Vec<(&'static str, Shape)> {
        match self {
            Shape::Line(a, b) => {
                // an arc bulging a little to one side
                let m = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
                let (dx, dy) = (b.0 - a.0, b.1 - a.1);
                vec![("Line", self.clone()), ("Arc", Shape::Arc(*a, (m.0 - dy * 0.2, m.1 + dx * 0.2), *b))]
            }
            Shape::Arc(a, _, b) => vec![("Line", Shape::Line(*a, *b)), ("Arc", self.clone())],
            Shape::Ellipse { .. } => vec![("Ellipse", self.clone()), ("Circle", self.regular())],
            Shape::Poly { pts, closed: true } if pts.len() == 4 => vec![("Quadrilateral", self.clone()), ("Square", self.regular())],
            Shape::Poly { pts, closed: true } if pts.len() == 3 => vec![("Triangle", self.clone()), ("Equilateral", self.regular())],
            _ => Vec::new(),
        }
    }

    /// Distance from `p` to the drawn shape.
    pub fn distance(&self, p: P) -> f32 {
        let pts = self.points();
        if pts.len() < 2 {
            return pts.first().map_or(f32::MAX, |q| dist(*q, p));
        }
        pts.windows(2).map(|w| seg_dist(p, w[0], w[1])).fold(f32::MAX, f32::min)
    }
}

/// Ramer–Douglas–Peucker: indices of the kept points.
fn rdp(pts: &[P], eps: f32) -> Vec<usize> {
    fn go(pts: &[P], a: usize, b: usize, eps: f32, out: &mut Vec<usize>) {
        let (mut far, mut at) = (0.0, a);
        for i in a + 1..b {
            let d = seg_dist(pts[i], pts[a], pts[b]);
            if d > far {
                far = d;
                at = i;
            }
        }
        if far > eps {
            go(pts, a, at, eps, out);
            out.push(at);
            go(pts, at, b, eps, out);
        }
    }
    if pts.len() < 2 {
        return (0..pts.len()).collect();
    }
    let mut out = vec![0];
    go(pts, 0, pts.len() - 1, eps, &mut out);
    out.push(pts.len() - 1);
    out
}

fn poly_error(pts: &[P], poly: &[P], closed: bool) -> f32 {
    let n = poly.len();
    let segs = if closed { n } else { n - 1 };
    pts.iter().map(|&p| (0..segs).map(|i| seg_dist(p, poly[i], poly[(i + 1) % n])).fold(f32::MAX, f32::min)).sum::<f32>() / pts.len() as f32
}

/// Ellipse from the points' spread; radii from the outer reach along each axis.
fn fit_ellipse(pts: &[P], start: P) -> Option<(Shape, f32)> {
    let n = pts.len() as f32;
    let c = (pts.iter().map(|p| p.0).sum::<f32>() / n, pts.iter().map(|p| p.1).sum::<f32>() / n);
    let (mut sxx, mut syy, mut sxy) = (0.0, 0.0, 0.0);
    for p in pts {
        let (x, y) = (p.0 - c.0, p.1 - c.1);
        sxx += x * x;
        syy += y * y;
        sxy += x * y;
    }
    let angle = 0.5 * (2.0 * sxy).atan2(sxx - syy);
    let (s, co) = angle.sin_cos();
    let mut u: Vec<f32> = pts.iter().map(|p| ((p.0 - c.0) * co + (p.1 - c.1) * s).abs()).collect();
    let mut v: Vec<f32> = pts.iter().map(|p| (-(p.0 - c.0) * s + (p.1 - c.1) * co).abs()).collect();
    u.sort_by(f32::total_cmp);
    v.sort_by(f32::total_cmp);
    let k = (pts.len() * 9 / 10).min(pts.len() - 1);
    let (a, b) = (u[k], v[k]);
    if a <= 1.0 || b <= 1.0 {
        return None;
    }
    let err = pts
        .iter()
        .map(|p| {
            let (x, y) = (p.0 - c.0, p.1 - c.1);
            let (uu, vv) = (x * co + y * s, -x * s + y * co);
            ((uu / a).hypot(vv / b) - 1.0).abs()
        })
        .sum::<f32>()
        / n;
    // start where the hand started, so the brush's taper sits there
    let (x, y) = (start.0 - c.0, start.1 - c.1);
    let t0 = ((-x * s + y * co) / b).atan2((x * co + y * s) / a);
    Some((Shape::Ellipse { c, a, b, angle, start: t0 }, err))
}

/// Recognise the stroke `pts` (canvas points). `min` — smallest shape worth snapping (px).
pub fn recognize(pts: &[P], min: f32) -> Option<Shape> {
    let mut v: Vec<P> = Vec::with_capacity(pts.len());
    for &p in pts {
        if v.last().is_none_or(|&l| dist(l, p) > 0.5) {
            v.push(p);
        }
    }
    if v.len() < 3 {
        return None;
    }
    let (x0, x1) = v.iter().fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p.0), b.max(p.0)));
    let (y0, y1) = v.iter().fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p.1), b.max(p.1)));
    let diag = (x1 - x0).hypot(y1 - y0);
    if diag < min {
        return None;
    }
    let (first, last) = (v[0], *v.last().unwrap());
    let length: f32 = v.windows(2).map(|w| dist(w[0], w[1])).sum();
    let chord = dist(first, last);
    if chord > 0.5 * diag && v.iter().all(|&p| seg_dist(p, first, last) < (0.06 * chord).max(2.0)) {
        return Some(Shape::Line(first, last));
    }
    let mut closed = dist(first, last) < 0.3 * diag.max(length / 4.0);
    // overshoot: the hand went round past its start — close the loop where it came back
    if !closed {
        let mut acc = 0.0;
        let mut cut = None;
        for i in 1..v.len() {
            acc += dist(v[i - 1], v[i]);
            if acc > 0.6 * length && dist(v[i], first) < 0.12 * diag {
                cut = Some(i);
                break;
            }
        }
        if let Some(i) = cut {
            // the nearest approach to the start after that
            let j = (i..v.len()).min_by(|&a, &b| dist(v[a], first).total_cmp(&dist(v[b], first))).unwrap_or(i);
            v.truncate(j + 1);
            closed = true;
        }
    }
    let last = *v.last().unwrap();
    let eps = 0.07 * diag;
    if !closed {
        // arc: the circle through start, middle (by length) and end
        let mut acc = 0.0;
        let mut mid = v[v.len() / 2];
        for w in v.windows(2) {
            acc += dist(w[0], w[1]);
            if acc >= length / 2.0 {
                mid = w[1];
                break;
            }
        }
        let arc_err = circle3(first, mid, last).map_or(f32::MAX, |(c, r)| v.iter().map(|p| (dist(*p, c) - r).abs()).sum::<f32>() / v.len() as f32);
        let keep = rdp(&v, eps);
        let poly: Vec<P> = keep.iter().map(|&i| v[i]).collect();
        let poly_err = if (3..=6).contains(&poly.len()) { poly_error(&v, &poly, false) } else { f32::MAX };
        if arc_err < 0.03 * diag && arc_err <= poly_err {
            return Some(Shape::Arc(first, mid, last));
        }
        if poly_err < 0.035 * diag {
            return Some(Shape::Poly { pts: poly, closed: false });
        }
        return None;
    }
    let mut keep: Vec<P> = rdp(&v, eps).iter().map(|&i| v[i]).collect();
    keep.pop();
    let mut i = 0;
    while keep.len() > 2 && i < keep.len() {
        let n = keep.len();
        let (a, b, c) = (keep[(i + n - 1) % n], keep[i], keep[(i + 1) % n]);
        if seg_dist(b, a, c) < eps {
            keep.remove(i);
        } else {
            i += 1;
        }
    }
    let ell = fit_ellipse(&v, first);
    // relative error in px of the ellipse's mean radius, to compare with the polygon's
    let e_err = ell.as_ref().map_or(f32::MAX, |(e, rel)| match e {
        Shape::Ellipse { a, b, .. } => rel * (a + b) / 2.0,
        _ => f32::MAX,
    });
    let p_err = if (3..=4).contains(&keep.len()) { poly_error(&v, &keep, true) } else { f32::MAX };
    if p_err < e_err && p_err < 0.05 * diag {
        if keep.len() == 4 {
            let upright = (0..4).all(|i| {
                let (a, b) = (keep[i], keep[(i + 1) % 4]);
                let (dx, dy) = ((b.0 - a.0).abs(), (b.1 - a.1).abs());
                dx.min(dy) < 0.15 * dx.max(dy)
            });
            if upright {
                let (ax, bx) = keep.iter().fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p.0), b.max(p.0)));
                let (ay, by) = keep.iter().fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p.1), b.max(p.1)));
                keep = vec![(ax, ay), (bx, ay), (bx, by), (ax, by)];
            }
        }
        return Some(Shape::Poly { pts: keep, closed: true });
    }
    let (e, rel) = ell?;
    // hands wobble: up to ~18 % off the ellipse on average still counts
    if rel > 0.18 {
        return None;
    }
    let Shape::Ellipse { a, b, .. } = e else { return None };
    // nearly round: round
    if b / a > 0.85 && a / b > 0.85 {
        return Some(e.regular());
    }
    Some(e)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wobble(i: usize) -> f32 {
        ((i * 7919) % 13) as f32 / 13.0 - 0.5
    }

    #[test]
    fn shapes() {
        let line: Vec<P> = (0..50).map(|i| (i as f32 * 4.0, 100.0 + wobble(i) * 3.0)).collect();
        assert_eq!(recognize(&line, 10.0).unwrap().kind(), Kind::Line);

        let circle: Vec<P> = (0..120).map(|i| {
            let t = i as f32 / 115.0 * std::f32::consts::TAU;
            (200.0 + (80.0 + wobble(i) * 4.0) * t.cos(), 200.0 + (80.0 + wobble(i) * 4.0) * t.sin())
        }).collect();
        assert_eq!(recognize(&circle, 10.0).unwrap().name(), "circle");

        let ellipse: Vec<P> = (0..120).map(|i| {
            let t = i as f32 / 117.0 * std::f32::consts::TAU;
            (200.0 + 140.0 * t.cos(), 200.0 + 60.0 * t.sin())
        }).collect();
        assert_eq!(recognize(&ellipse, 10.0).unwrap().name(), "ellipse");

        let corners = [(0.0, 0.0), (200.0, 0.0), (200.0, 120.0), (0.0, 120.0), (0.0, 0.0)];
        let mut rect = Vec::new();
        for w in corners.windows(2) {
            for k in 0..30 {
                let t = k as f32 / 30.0;
                rect.push((w[0].0 + (w[1].0 - w[0].0) * t + wobble(k) * 2.0, w[0].1 + (w[1].1 - w[0].1) * t + wobble(k + 3) * 2.0));
            }
        }
        let r = recognize(&rect, 10.0).unwrap();
        assert_eq!(r.name(), "rectangle");
        let sq = r.regular();
        let n = sq.nodes();
        let side = |i: usize| dist(n[i], n[(i + 1) % 4]);
        assert!((side(0) - side(1)).abs() < 0.5, "{n:?}");
        assert_eq!(sq.name(), "rectangle");

        let tri_c = [(100.0, 0.0), (200.0, 170.0), (0.0, 170.0), (100.0, 0.0)];
        let mut tri = Vec::new();
        for w in tri_c.windows(2) {
            for k in 0..30 {
                let t = k as f32 / 30.0;
                tri.push((w[0].0 + (w[1].0 - w[0].0) * t, w[0].1 + (w[1].1 - w[0].1) * t));
            }
        }
        let t = recognize(&tri, 10.0).unwrap();
        assert_eq!(t.kind(), Kind::Triangle);
        let e = t.regular().nodes();
        assert!((dist(e[0], e[1]) - dist(e[1], e[2])).abs() < 0.5);

        // an arc (a third of a circle)
        let arc: Vec<P> = (0..60).map(|i| {
            let t = i as f32 / 59.0 * 2.0;
            (300.0 + 100.0 * t.cos(), 300.0 + 100.0 * t.sin())
        }).collect();
        assert_eq!(recognize(&arc, 10.0).unwrap().kind(), Kind::Arc);

        // transform: line turned a quarter and doubled
        let l = Shape::Line((0.0, 0.0), (10.0, 0.0)).transformed((0.0, 0.0), 2.0, std::f32::consts::FRAC_PI_2);
        let Shape::Line(_, b) = l else { panic!() };
        assert!(b.0.abs() < 1e-3 && (b.1 - 20.0).abs() < 1e-3);

        // ellipse node drag sets that radius
        let mut el = Shape::Ellipse { c: (0.0, 0.0), a: 50.0, b: 20.0, angle: 0.0, start: 0.0 };
        el.move_node(1, (0.0, 35.0));
        assert!(matches!(el, Shape::Ellipse { b, .. } if (b - 35.0).abs() < 1e-3));
    }
}

#[cfg(test)]
mod hand_tests {
    use super::*;

    /// A narrow, tilted, hand-drawn oval that overshoots its start, like a "0".
    #[test]
    fn hand_oval() {
        let mut pts = Vec::new();
        for i in 0..=80 {
            let t = i as f32 / 70.0 * std::f32::consts::TAU + 1.4;
            let (u, v) = (75.0 * t.cos() * (1.0 + 0.08 * (3.0 * t).sin()), 32.0 * t.sin());
            let (s, c) = 1.25f32.sin_cos();
            pts.push((300.0 + u * c - v * s, 300.0 + u * s + v * c));
        }
        assert_eq!(recognize(&pts, 10.0).map(|s| s.kind()), Some(Kind::Ellipse));
    }
}
