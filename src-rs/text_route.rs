//! Continuous walks of saved centerline text. Never connect different glyphs,
//! layers, or gaps. Retraces follow existing graph edges, not straight shortcuts.
use crate::{MAX_POINTS, Point, Stroke};
use std::{
    cmp::Reverse,
    collections::{BTreeMap, BTreeSet, BinaryHeap},
};

const PRECISION: f64 = 10_000_000.; // 0.0000001 mm, only numerical coincidence.
const LIMIT: &str =
    "Continuous text is too complex; disable Continuous text strokes or split the text.";

struct Graph {
    points: Vec<Point>,
    edges: Vec<(usize, usize)>,
    adj: Vec<Vec<usize>>,
}
impl Graph {
    fn other(&self, e: usize, v: usize) -> usize {
        let (a, b) = self.edges[e];
        if a == v { b } else { a }
    }
    fn length(&self, e: usize) -> f64 {
        let (a, b) = self.edges[e];
        self.points[a].distance(self.points[b])
    }
    fn new(strokes: &[Stroke]) -> Result<Self, String> {
        let mut ids = BTreeMap::new();
        let mut points = Vec::new();
        let mut edges = BTreeSet::new();
        for s in strokes {
            let mut vertices = Vec::new();
            for &p in &s.points {
                if !p.x.is_finite() || !p.y.is_finite() || p.x.abs().max(p.y.abs()) > 1e8 {
                    return Err("Invalid text route coordinates".into());
                }
                let key = (
                    (p.x * PRECISION).round() as i64,
                    (p.y * PRECISION).round() as i64,
                );
                let id = *ids.entry(key).or_insert_with(|| {
                    let i = points.len();
                    points.push(p);
                    i
                });
                vertices.push(id);
            }
            if s.closed
                && let Some(&first) = vertices.first()
            {
                vertices.push(first);
            }
            for w in vertices.windows(2) {
                if w[0] != w[1] {
                    edges.insert((w[0].min(w[1]), w[0].max(w[1])));
                }
            }
        }
        let edges: Vec<_> = edges.into_iter().collect();
        let mut adj = vec![Vec::new(); points.len()];
        for (e, &(a, b)) in edges.iter().enumerate() {
            adj[a].push(e);
            adj[b].push(e);
        }
        Ok(Self { points, edges, adj })
    }

    // Greedily pair the nearest odd vertices along EXISTING lines. Leave two
    // unpaired for an open walk. This is bounded route inspection, not a claim
    // of globally optimal Chinese-postman matching or original handwriting order.
    fn pair(
        &self,
        odd: &BTreeSet<usize>,
        counts: &mut [usize],
        budget: &mut usize,
    ) -> Result<(usize, usize), String> {
        let mut dist = vec![f64::INFINITY; self.points.len()];
        let mut owner = vec![usize::MAX; self.points.len()];
        let mut previous = vec![None; self.points.len()];
        let mut queue = BinaryHeap::new();
        for &v in odd {
            dist[v] = 0.;
            owner[v] = v;
            queue.push(Reverse((0_u64, v)));
        }
        while let Some(Reverse((bits, v))) = queue.pop() {
            if bits != dist[v].to_bits() {
                continue;
            }
            for &e in &self.adj[v] {
                *budget = budget.checked_sub(1).ok_or(LIMIT)?;
                let w = self.other(e, v);
                let d = dist[v] + self.length(e);
                if d < dist[w] {
                    dist[w] = d;
                    owner[w] = owner[v];
                    previous[w] = Some((v, e));
                    queue.push(Reverse((d.to_bits(), w)));
                }
            }
        }
        let best = self
            .edges
            .iter()
            .enumerate()
            .filter(|(_, (a, b))| {
                owner[*a] != usize::MAX && owner[*b] != usize::MAX && owner[*a] != owner[*b]
            })
            .min_by(|(e, (a, b)), (f, (c, d))| {
                (dist[*a] + self.length(*e) + dist[*b])
                    .total_cmp(&(dist[*c] + self.length(*f) + dist[*d]))
                    .then(e.cmp(f))
            })
            .ok_or("Disconnected text routing graph")?;
        let (edge, &(a, b)) = best;
        counts[edge] += 1;
        for mut v in [a, b] {
            while let Some((next, e)) = previous[v] {
                counts[e] += 1;
                v = next;
            }
        }
        Ok((owner[a], owner[b]))
    }

    fn routes(
        &self,
        source: &Stroke,
        budget: &mut usize,
        allowance: &mut usize,
    ) -> Result<Vec<Stroke>, String> {
        let mut seen = vec![false; self.points.len()];
        let mut counts = vec![1; self.edges.len()];
        let mut result = Vec::new();
        for root in 0..self.points.len() {
            if seen[root] || self.adj[root].is_empty() {
                continue;
            }
            let mut stack = vec![root];
            let mut component = Vec::new();
            seen[root] = true;
            while let Some(v) = stack.pop() {
                component.push(v);
                for &e in &self.adj[v] {
                    let w = self.other(e, v);
                    if !seen[w] {
                        seen[w] = true;
                        stack.push(w);
                    }
                }
            }
            let mut odd: BTreeSet<_> = component
                .iter()
                .copied()
                .filter(|&v| self.adj[v].len() % 2 == 1)
                .collect();
            while odd.len() > 2 {
                let (a, b) = self.pair(&odd, &mut counts, budget)?;
                odd.remove(&a);
                odd.remove(&b);
            }
            let start = odd
                .iter()
                .copied()
                .chain(component.iter().copied().filter(|_| odd.is_empty()))
                .min_by(|&a, &b| {
                    self.points[b]
                        .y
                        .total_cmp(&self.points[a].y)
                        .then(self.points[a].x.total_cmp(&self.points[b].x))
                })
                .unwrap();
            let visits = component
                .iter()
                .flat_map(|&v| &self.adj[v])
                .map(|&e| counts[e])
                .sum::<usize>()
                / 2
                + 1;
            *allowance = allowance.checked_sub(visits).ok_or(LIMIT)?;
            // Hierholzer's walk splices loops at their common junction. Prefer
            // continuing forward at a crossing; all output edges remain real.
            let mut stack = vec![start];
            let mut walk = Vec::with_capacity(visits);
            while let Some(&v) = stack.last() {
                let previous = stack.iter().rev().nth(1).copied();
                let straight = |w: usize| {
                    previous.map_or(0., |p| {
                        let a = self.points[p];
                        let b = self.points[v];
                        let c = self.points[w];
                        ((b.x - a.x) * (c.x - b.x) + (b.y - a.y) * (c.y - b.y))
                            / (a.distance(b) * b.distance(c))
                    })
                };
                let mut best = None;
                for &e in &self.adj[v] {
                    *budget = budget.checked_sub(1).ok_or(LIMIT)?;
                    if counts[e] > 0
                        && best
                            .is_none_or(|f| straight(self.other(e, v)) > straight(self.other(f, v)))
                    {
                        best = Some(e);
                    }
                }
                if let Some(e) = best {
                    counts[e] -= 1;
                    stack.push(self.other(e, v));
                } else {
                    walk.push(self.points[v]);
                    stack.pop();
                }
            }
            walk.reverse();
            result.push(Stroke {
                closed: walk.first() == walk.last(),
                points: walk,
                layer: source.layer.clone(),
                group: source.group,
                filled: false,
            });
        }
        Ok(result)
    }
}

/// `text_layers` identifies visible centerline-text layers by their document
/// indices. It is explicit metadata, never guessed from a display name or ink.
pub(crate) fn connect(
    strokes: Vec<Stroke>,
    text_layers: &BTreeSet<usize>,
) -> Result<Vec<Stroke>, String> {
    let mut output = Vec::new();
    let mut budget = 50_000_000;
    let mut allowance = MAX_POINTS;
    for run in strokes.chunk_by(|a, b| a.layer == b.layer && a.group == b.group) {
        let text = run[0]
            .layer
            .split_once(':')
            .and_then(|(id, _)| id.parse::<usize>().ok())
            .is_some_and(|id| text_layers.contains(&id));
        if text && run.iter().all(|s| !s.filled) {
            output.extend(Graph::new(run)?.routes(&run[0], &mut budget, &mut allowance)?);
        } else {
            allowance = allowance
                .checked_sub(run.iter().map(|s| s.points.len()).sum())
                .ok_or(LIMIT)?;
            output.extend_from_slice(run);
        }
    }
    crate::check_size(&output)?;
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn line(points: &[(f64, f64)]) -> Stroke {
        Stroke {
            points: points.iter().map(|&(x, y)| Point::new(x, y)).collect(),
            layer: "000:Text".into(),
            group: 0,
            closed: false,
            filled: false,
        }
    }
    fn run(s: &[Stroke]) -> Vec<Stroke> {
        connect(s.to_vec(), &BTreeSet::from([0])).unwrap()
    }
    fn length(s: &[Stroke]) -> f64 {
        s.iter()
            .flat_map(|s| s.points.windows(2))
            .map(|w| w[0].distance(w[1]))
            .sum()
    }
    fn edges(s: &[Stroke]) -> BTreeSet<((u64, u64), (u64, u64))> {
        let key = |p: Point| {
            (
                if p.x == 0. { 0 } else { p.x.to_bits() },
                if p.y == 0. { 0 } else { p.y.to_bits() },
            )
        };
        s.iter()
            .flat_map(|s| s.points.windows(2))
            .map(|w| {
                let (a, b) = (key(w[0]), key(w[1]));
                (a.min(b), a.max(b))
            })
            .collect()
    }
    #[test]
    fn reversed_unordered_segments_form_one_chain_without_extra_ink() {
        let src = vec![
            line(&[(2., 0.), (1., 0.)]),
            line(&[(3., 1.), (2., 0.)]),
            line(&[(0., 0.), (1., 0.)]),
        ];
        let dst = run(&src);
        assert_eq!(dst.len(), 1);
        assert!(!dst[0].closed);
        assert_eq!(edges(&src), edges(&dst));
        assert!((length(&src) - length(&dst)).abs() < 1e-10);
    }
    #[test]
    fn t_and_x_branches_stay_down_and_retrace_only_existing_lines() {
        let src = vec![
            line(&[(-2., 0.), (0., 0.), (3., 0.)]),
            line(&[(0., 0.), (0., 1.)]),
        ];
        let dst = run(&src);
        assert_eq!(dst.len(), 1);
        assert_eq!(edges(&src), edges(&dst));
        assert!(
            (length(&dst) - 7.).abs() < 1e-10,
            "shortest branch retraced once"
        );
        let x = vec![
            line(&[(-2., 0.), (0., 0.), (2., 0.)]),
            line(&[(0., -1.), (0., 0.), (0., 1.)]),
        ];
        let dst = run(&x);
        assert_eq!(dst.len(), 1);
        assert_eq!(edges(&x), edges(&dst));
    }
    #[test]
    fn loop_with_stem_and_figure_eight_keep_their_holes_without_retrace() {
        let mut loop_path = line(&[(0., 0.), (2., 0.), (2., 2.), (0., 2.), (0., 0.)]);
        loop_path.closed = true;
        for src in [
            vec![loop_path.clone(), line(&[(-1., 0.), (0., 0.)])],
            vec![
                loop_path,
                line(&[(0., 0.), (-2., 0.), (-2., -2.), (0., -2.), (0., 0.)]),
            ],
        ] {
            let dst = run(&src);
            assert_eq!(dst.len(), 1);
            assert_eq!(edges(&src), edges(&dst));
            assert!((length(&src) - length(&dst)).abs() < 1e-10);
        }
    }
    #[test]
    fn separate_dots_tiny_gaps_glyphs_and_layers_do_not_join() {
        let mut src = vec![
            line(&[(0., 0.), (1., 0.)]),
            line(&[(1.0001, 0.), (2., 0.)]),
            line(&[(1., 2.), (1., 3.)]),
        ];
        assert_eq!(run(&src).len(), 3);
        src[1] = line(&[(1., 0.), (2., 0.)]);
        src[1].group = 1;
        assert_eq!(run(&src).len(), 3);
        src[1].group = 0;
        src[1].layer = "001:Text".into();
        assert_eq!(run(&src).len(), 3);
        assert_eq!(connect(src.clone(), &BTreeSet::new()).unwrap(), src);
    }
    #[test]
    fn reversed_duplicate_edges_are_drawn_once_and_limits_fail_closed() {
        let src = vec![line(&[(0., 0.), (1., 0.)]), line(&[(1., 0.), (0., 0.)])];
        assert_eq!(length(&run(&src)), 1.);
        let src = vec![
            line(&[(-1., 0.), (0., 0.), (1., 0.)]),
            line(&[(0., 0.), (0., 1.)]),
        ];
        assert!(
            Graph::new(&src)
                .unwrap()
                .routes(&src[0], &mut 0, &mut 100)
                .is_err()
        );
        assert!(
            Graph::new(&src)
                .unwrap()
                .routes(&src[0], &mut 10000, &mut 2)
                .is_err()
        );
        assert!(Graph::new(&[line(&[(f64::NAN, 0.), (1., 0.)])]).is_err());
    }
}
