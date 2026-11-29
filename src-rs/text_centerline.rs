//! Vector medial paths for shaped font outlines. No pixel grid is involved.
use crate::{Artwork, MAX_POINTS, MAX_STROKES, Point, Stroke};
use boostvoronoi::{
    prelude::{Builder, Line, VoronoiVisualUtils},
    utils::visual_utils::SimpleAffine,
};
use i_overlay::{
    core::{fill_rule::FillRule, overlay::Overlay, overlay_rule::OverlayRule},
    i_float::int::point::IntPoint,
};

const GRID: f64 = 1_000_000.0;
const MAX_GLYPH_SEGMENTS: usize = 16_384;

struct Edge {
    ends: [usize; 2],
    points: Vec<Point>,
    length: f64,
    active: bool,
}
impl Edge {
    fn other(&self, v: usize) -> usize {
        if self.ends[0] == v {
            self.ends[1]
        } else {
            self.ends[0]
        }
    }
}

fn inside(p: Point, rings: &[Vec<IntPoint<i32>>]) -> bool {
    let mut winding = 0;
    for ring in rings {
        for (a, b) in ring
            .iter()
            .zip(ring.iter().cycle().skip(1))
            .take(ring.len())
        {
            let (ax, ay, bx, by) = (a.x as f64, a.y as f64, b.x as f64, b.y as f64);
            let cross = (bx - ax) * (p.y - ay) - (by - ay) * (p.x - ax);
            if ay <= p.y && p.y < by && cross > 0. {
                winding += 1;
            }
            if by <= p.y && p.y < ay && cross < 0. {
                winding -= 1;
            }
        }
    }
    winding != 0
}

fn distance(p: Point, a: Point, b: Point) -> f64 {
    let dx = b.x - a.x;
    let dy = b.y - a.y;
    let d = dx * dx + dy * dy;
    let t = if d == 0. {
        0.
    } else {
        (((p.x - a.x) * dx + (p.y - a.y) * dy) / d).clamp(0., 1.)
    };
    p.distance(Point::new(a.x + t * dx, a.y + t * dy))
}

// Remove only terminal branches shorter than a local stroke radius multiple.
// Loops and their holes are never cut; junctions of surviving branches stay fixed.
fn prune(edges: &mut [Edge], adj: &[Vec<usize>], radii: &[f64]) {
    loop {
        let degree: Vec<_> = adj
            .iter()
            .map(|a| a.iter().filter(|&&e| edges[e].active).count())
            .collect();
        let mut remove = Vec::new();
        for (start, &deg) in degree.iter().enumerate() {
            if deg != 1 {
                continue;
            }
            let mut v = start;
            let mut previous = usize::MAX;
            let mut chain = Vec::new();
            let mut length = 0.;
            loop {
                let Some(&e) = adj[v].iter().find(|&&e| e != previous && edges[e].active) else {
                    break;
                };
                chain.push(e);
                length += edges[e].length;
                v = edges[e].other(v);
                previous = e;
                if degree[v] != 2 {
                    break;
                }
            }
            if degree[v] >= 3 && length <= 1.65 * radii[v] {
                remove.extend(chain);
            }
        }
        if remove.is_empty() {
            break;
        }
        for e in remove {
            edges[e].active = false;
        }
    }
}

// Bounded chord simplification: preserve endpoints/junctions, never apply a
// repeated smoothing filter that shrinks curves or drifts a closed loop.
fn simplify(points: Vec<Point>, error: f64) -> Vec<Point> {
    if points.len() <= 2 {
        return points;
    }
    let mut keep = vec![false; points.len()];
    keep[0] = true;
    keep[points.len() - 1] = true;
    let mut stack = vec![(0, points.len() - 1)];
    while let Some((a, b)) = stack.pop() {
        let mut farthest = None;
        let mut max = error;
        for i in a + 1..b {
            let d = distance(points[i], points[a], points[b]);
            if d > max {
                max = d;
                farthest = Some(i);
            }
        }
        if let Some(i) = farthest {
            keep[i] = true;
            stack.push((a, i));
            stack.push((i, b));
        }
    }
    points
        .into_iter()
        .zip(keep)
        .filter_map(|(p, k)| k.then_some(p))
        .collect()
}

fn glyph(rings: &[Stroke], em: f64, work: &mut usize) -> Result<Vec<Stroke>, String> {
    if rings.iter().map(|r| r.points.len()).sum::<usize>() > MAX_GLYPH_SEGMENTS {
        return Err("Glyph is too detailed for vector centerlines. Use Outline.".into());
    }
    let origin = rings
        .iter()
        .flat_map(|r| &r.points)
        .fold(Point::new(f64::INFINITY, f64::INFINITY), |a, p| {
            Point::new(a.x.min(p.x), a.y.min(p.y))
        });
    let scale = GRID / em;
    let mut contours = Vec::new();
    for ring in rings {
        let mut contour = Vec::new();
        for p in &ring.points {
            let x = ((p.x - origin.x) * scale).round();
            let y = ((p.y - origin.y) * scale).round();
            if !x.is_finite() || !y.is_finite() || x.abs().max(y.abs()) > 100_000_000. {
                return Err("Glyph exceeds vector centerline coordinate limit.".into());
            }
            contour.push(IntPoint::new(x as i32, y as i32));
        }
        contour.dedup();
        if contour.first() == contour.last() {
            contour.pop();
        }
        if contour.len() >= 3 {
            contours.push(contour);
        }
    }
    let shapes = Overlay::from_subj(&contours).overlay(OverlayRule::Subject, FillRule::NonZero);
    let mut result = Vec::new();
    for shape in shapes {
        let segments: Vec<Line<i32>> = shape
            .iter()
            .flat_map(|r| {
                r.iter()
                    .zip(r.iter().cycle().skip(1))
                    .take(r.len())
                    .map(|(a, b)| Line::from([a.x, a.y, b.x, b.y]))
            })
            .collect();
        if segments.len() > MAX_GLYPH_SEGMENTS {
            return Err("Glyph is too detailed for vector centerlines. Use Outline.".into());
        }
        *work = work
            .checked_sub(segments.len().saturating_mul(segments.len()))
            .ok_or(
                "Text is too detailed for centerline tracing. Split it into shorter text objects.",
            )?;
        let diagram = Builder::<i32>::default()
            .with_segments(segments.iter())
            .and_then(|b| b.build())
            .map_err(|e| format!("Could not resolve font centerlines: {e}"))?;
        let mut edges = Vec::new();
        let mut adj = vec![Vec::new(); diagram.vertices().len()];
        let mut radii = vec![0.0_f64; adj.len()];
        let affine = SimpleAffine::default();
        for e in diagram.edges() {
            let twin = diagram
                .edge(e.twin().map_err(|e| e.to_string())?)
                .map_err(|e| e.to_string())?;
            if !e.is_primary() || e.id().usize() > twin.id().usize() {
                continue;
            }
            let (Some(a), Some(b)) = (e.vertex0(), twin.vertex0()) else {
                continue;
            };
            let va = diagram.vertex(a).map_err(|e| e.to_string())?;
            let vb = diagram.vertex(b).map_err(|e| e.to_string())?;
            let mut points = vec![[va.x(), va.y()], [vb.x(), vb.y()]];
            let c = diagram
                .cell(e.cell().map_err(|e| e.to_string())?)
                .map_err(|e| e.to_string())?;
            let t = diagram
                .cell(twin.cell().map_err(|e| e.to_string())?)
                .map_err(|e| e.to_string())?;
            if e.is_curved() {
                let (pc, sc) = if c.contains_point() { (c, t) } else { (t, c) };
                let line = &segments[pc.source_index().usize()];
                let point = if pc.contains_segment_startpoint() {
                    line.start
                } else {
                    line.end
                };
                VoronoiVisualUtils::discretize(
                    &point,
                    &segments[sc.source_index().usize()],
                    GRID / 16384.,
                    &affine,
                    &mut points,
                );
            }
            let points: Vec<_> = points.into_iter().map(|p| Point::new(p[0], p[1])).collect();
            let m = points.len() / 2;
            let mid = Point::new(
                (points[m - 1].x + points[m].x) / 2.,
                (points[m - 1].y + points[m].y) / 2.,
            );
            if !inside(mid, &shape) {
                continue;
            }
            let line = segments[c.source_index().usize()];
            let p0 = Point::new(line.start.x as f64, line.start.y as f64);
            let p1 = Point::new(line.end.x as f64, line.end.y as f64);
            for (v, p) in [(a, points[0]), (b, *points.last().unwrap())] {
                radii[v.usize()] = if c.contains_segment() {
                    distance(p, p0, p1)
                } else if c.contains_segment_startpoint() {
                    p.distance(p0)
                } else {
                    p.distance(p1)
                };
            }
            let length = points.windows(2).map(|w| w[0].distance(w[1])).sum();
            let id = edges.len();
            adj[a.usize()].push(id);
            adj[b.usize()].push(id);
            edges.push(Edge {
                ends: [a.usize(), b.usize()],
                points,
                length,
                active: true,
            });
        }
        prune(&mut edges, &adj, &radii);
        let degree: Vec<_> = adj
            .iter()
            .map(|a| a.iter().filter(|&&e| edges[e].active).count())
            .collect();
        // Start at endpoints and junctions first, then walk remaining cycles.
        let starts = (0..adj.len())
            .filter(|&v| degree[v] != 2)
            .chain((0..adj.len()).filter(|&v| degree[v] == 2));
        let mut used = vec![false; edges.len()];
        let before = result.len();
        for start in starts {
            for &first in &adj[start] {
                if used[first] || !edges[first].active {
                    continue;
                }
                let mut v = start;
                let mut e = first;
                let mut points = Vec::new();
                loop {
                    used[e] = true;
                    let edge = &edges[e];
                    let skip = usize::from(!points.is_empty());
                    if v == edge.ends[0] {
                        points.extend(edge.points.iter().skip(skip).copied());
                    } else {
                        points.extend(edge.points.iter().rev().skip(skip).copied());
                    }
                    v = edge.other(v);
                    if degree[v] != 2 || v == start {
                        break;
                    }
                    let Some(&next) = adj[v].iter().find(|&&i| edges[i].active && !used[i]) else {
                        break;
                    };
                    e = next;
                }
                let closed = v == start;
                let points = simplify(points, GRID / 8192.)
                    .into_iter()
                    .map(|p| Point::new(origin.x + p.x / scale, origin.y + p.y / scale))
                    .collect();
                result.push(Stroke {
                    points,
                    layer: rings[0].layer.clone(),
                    group: rings[0].group,
                    closed,
                    filled: false,
                });
            }
        }
        if result.len() == before {
            // A round/square dot has a point-like medial axis. Keep a tiny,
            // finite pen mark (the G-code model has no stationary ink dot).
            if let Some((v, &radius)) = radii
                .iter()
                .enumerate()
                .filter(|(_, r)| **r > 0.)
                .max_by(|a, b| a.1.total_cmp(b.1))
            {
                let p = &diagram.vertices()[v];
                let half = (GRID / 4096.).min(radius / 4.);
                result.push(Stroke {
                    points: vec![
                        Point::new(origin.x + (p.x() - half) / scale, origin.y + p.y() / scale),
                        Point::new(origin.x + (p.x() + half) / scale, origin.y + p.y() / scale),
                    ],
                    layer: rings[0].layer.clone(),
                    group: rings[0].group,
                    closed: false,
                    filled: false,
                });
            }
        }
    }
    Ok(result)
}

pub(crate) fn trace(mut art: Artwork, em: f64) -> Result<Artwork, String> {
    let mut strokes = Vec::new();
    let mut work = 100_000_000;
    let mut points = 0;
    for rings in art.strokes.chunk_by(|a, b| a.group == b.group) {
        let paths = glyph(rings, em, &mut work)?;
        if paths.is_empty() {
            return Err(
                "A glyph has no drawable vector centerline. Use Outline to keep every mark.".into(),
            );
        }
        points += paths.iter().map(|s| s.points.len()).sum::<usize>();
        strokes.extend(paths);
        if points > MAX_POINTS || strokes.len() > MAX_STROKES {
            return Err("Text centerlines exceed the geometry limit.".into());
        }
    }
    if strokes.is_empty() {
        return Err("Text has no drawable vector centerlines. Use Outline.".into());
    }
    art.strokes = strokes;
    crate::check_size(&art.strokes)?;
    Ok(art)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ring(points: &[(f64, f64)]) -> Stroke {
        let mut p: Vec<_> = points.iter().map(|&(x, y)| Point::new(x, y)).collect();
        p.push(p[0]);
        Stroke {
            points: p,
            layer: "test".into(),
            group: 0,
            closed: true,
            filled: false,
        }
    }
    fn run(rings: Vec<Stroke>) -> Vec<Stroke> {
        trace(
            Artwork {
                strokes: rings,
                warnings: vec![],
            },
            10.,
        )
        .unwrap()
        .strokes
    }
    #[test]
    fn rectangle_has_one_exact_axis_without_cap_forks() {
        let paths = run(vec![ring(&[(0., 0.), (20., 0.), (20., 2.), (0., 2.)])]);
        assert_eq!(paths.len(), 1);
        assert_eq!(paths[0].points.len(), 2);
        assert!(paths[0].points.iter().all(|p| (p.y - 1.).abs() < 1e-6));
        assert!((paths[0].points[0].distance(paths[0].points[1]) - 18.).abs() < 1e-6);
    }
    #[test]
    fn rotated_stroke_is_straight_not_a_pixel_staircase() {
        let mut r = ring(&[(0., 0.), (20., 0.), (20., 2.), (0., 2.)]);
        let (s, c) = 0.31_f64.sin_cos();
        for p in &mut r.points {
            *p = Point::new(c * p.x - s * p.y, s * p.x + c * p.y);
        }
        let paths = run(vec![r]);
        assert_eq!(paths.len(), 1);
        assert_eq!(paths[0].points.len(), 2);
        assert!(
            paths[0]
                .points
                .iter()
                .all(|p| (-s * p.x + c * p.y - 1.).abs() < 1e-4)
        );
    }
    #[test]
    fn annulus_is_one_smooth_closed_center_circle() {
        let circle = |radius: f64, reverse: bool| {
            let mut p: Vec<_> = (0..512)
                .map(|i| {
                    let t = std::f64::consts::TAU * i as f64 / 512.;
                    (radius * t.cos(), radius * t.sin())
                })
                .collect();
            if reverse {
                p.reverse();
            }
            ring(&p)
        };
        let paths = run(vec![circle(10., false), circle(8., true)]);
        assert_eq!(paths.len(), 1);
        assert!(paths[0].closed);
        assert!(
            paths[0]
                .points
                .iter()
                .all(|p| (p.x.hypot(p.y) - 9.).abs() < 0.003)
        );
    }
    #[test]
    fn overlapping_bars_form_one_t_with_three_connected_branches() {
        let paths = run(vec![
            ring(&[(0., 0.), (2., 0.), (2., 10.), (0., 10.)]),
            ring(&[(-6., 8.), (8., 8.), (8., 10.), (-6., 10.)]),
        ]);
        assert_eq!(paths.len(), 3, "{paths:?}");
        // Medial junction is equidistant from the top and both reentrant corners.
        let center = Point::new(1., 8.75);
        assert!(
            paths
                .iter()
                .all(|s| s.points.first().unwrap().distance(center) < 0.01
                    || s.points.last().unwrap().distance(center) < 0.01)
        );
        assert!(paths.iter().all(|s| !s.closed));
    }
    #[test]
    fn dot_and_diacritic_components_are_not_lost() {
        let paths = run(vec![
            ring(&[(0., 0.), (2., 0.), (2., 8.), (0., 8.)]),
            ring(&[(0., 10.), (2., 10.), (2., 12.), (0., 12.)]),
        ]);
        assert_eq!(paths.len(), 2);
        assert!(paths.iter().any(|s| s.points.iter().all(|p| p.y > 10.)));
        assert!(paths.iter().all(|s| s.points.len() >= 2));
    }
}
