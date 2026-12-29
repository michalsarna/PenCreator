//! The centre lines of closed shapes: one line along the middle of the smaller width, so a letter of an ordinary font is drawn with
//! single strokes instead of its outline.
//!
//! The middle of a shape is its medial axis: the points that are as far from one side as from the other. It is taken from the
//! Voronoi diagram of points along the outline. The medial axis itself is not what a hand would draw, so three things are
//! put right: the branches into the corners go (a bar ends half its width before the end), the axis bends towards the foot of a `T`
//! where the strokes meet and is made straight again there, and a shape with no length (a dot) gives a dot.
use base_core::geom::{seg_dist, Polyline, Pt};
use base_core::ops;
use base_core::scene::{Kind, Shape};

/// A line to draw; the first point is not repeated when it is closed.
pub type Line = Polyline;

/// Points along the outline of one island: a guard, a longer outline gets them farther apart.
const MAX_POINTS: usize = 20_000;

/// The centre lines of the closed outlines of `shapes`. Each object is taken by itself, with the holes that are objects of
/// their own in its group (`base_core::fill_parts`). A shape without a middle line gets a mark as long as the pen is wide (`pen`),
/// so it is as round as the pen makes it, and seen in the preview.
pub fn of_shapes(shapes: &[&Shape], pen: f64) -> Vec<Line> {
    let mut all: Vec<(&Shape, Vec<Polyline>)> = shapes
        .iter()
        .map(|s| {
            let closed: Vec<Polyline> = s.polys().into_iter().filter(has_area).collect();
            (*s, if matches!(s.kind, Kind::Text(_)) { merge_letters(closed) } else { closed })
        })
        .collect();
    let islands: Vec<Vec<Polyline>> = base_core::fill_parts::parts(&all)
        .into_iter()
        .flat_map(|p| {
            let rings: Vec<Polyline> = p.into_iter().flat_map(|i| std::mem::take(&mut all[i].1)).collect();
            ops::islands(&rings)
        })
        .collect();
    ops::par_map(&islands, |i| of_island(i, pen)).into_iter().flatten().collect()
}

/// Whether an outline encloses something; one that does not (an open line, a line there and back) has no middle and is drawn as it is.
pub fn has_area(p: &Polyline) -> bool {
    p.closed && p.pts.len() >= 3 && p.area().abs() > 1e-6
}

/// The letters of a script font lie over each other where they join: they are one shape there, not a hole. A hole of a letter is
/// an outline inside another one that goes round the other way.
fn merge_letters(rings: Vec<Polyline>) -> Vec<Polyline> {
    let turn: Vec<bool> = rings.iter().map(|r| signed_area(&r.pts) > 0.0).collect();
    let hole = |i: usize| (0..rings.len()).any(|j| j != i && turn[i] != turn[j] && rings[i].pts.iter().all(|p| rings[j].contains(*p)));
    let (mut holes, mut outer) = (vec![], vec![]);
    for (i, r) in rings.iter().enumerate() {
        if hole(i) { holes.push(r.clone()) } else { outer.push(r.clone()) }
    }
    let outer = ops::union_all(&outer);
    if holes.is_empty() { outer } else { ops::boolean(&outer, &holes, ops::BoolOp::Difference) }
}

fn signed_area(p: &[Pt]) -> f64 {
    (0..p.len()).map(|i| (p[i], p[(i + 1) % p.len()])).map(|(a, b)| a.x * b.y - b.x * a.y).sum::<f64>() / 2.0
}

fn add(a: Pt, d: Pt, k: f64) -> Pt {
    Pt::new(a.x + d.x * k, a.y + d.y * k)
}

/// The direction from `a` to `b`, `None` when they are the same point.
fn direction(a: Pt, b: Pt) -> Option<Pt> {
    let l = a.dist(b);
    (l > 1e-9).then(|| Pt::new((b.x - a.x) / l, (b.y - a.y) / l))
}

fn dot(a: Pt, b: Pt) -> f64 {
    a.x * b.x + a.y * b.y
}

/// The sides of the outlines sorted into rows, to ask quickly whether a point is inside.
struct Inside {
    y0: f64,
    row: f64,
    rows: Vec<Vec<(Pt, Pt)>>,
}

impl Inside {
    fn new(sides: &[(Pt, Pt)]) -> Inside {
        let (y0, y1) = sides.iter().fold((f64::MAX, f64::MIN), |(lo, hi), s| (lo.min(s.0.y), hi.max(s.0.y)));
        let n = (sides.len() / 4).clamp(1, 4096);
        let row = ((y1 - y0) / n as f64).max(1e-9);
        let mut rows = vec![vec![]; n];
        let at = |y: f64| (((y - y0) / row).max(0.0) as usize).min(n - 1);
        for s in sides {
            rows[at(s.0.y.min(s.1.y))..=at(s.0.y.max(s.1.y))].iter_mut().for_each(|r| r.push(*s));
        }
        Inside { y0, row, rows }
    }
    fn contains(&self, p: Pt) -> bool {
        let k = (p.y - self.y0) / self.row;
        if !(k >= 0.0 && k <= self.rows.len() as f64) {
            return false;
        }
        let row = &self.rows[(k as usize).min(self.rows.len() - 1)];
        row.iter().filter(|(a, b)| (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x).count() % 2 == 1
    }
}

/// The medial axis as points joined to each other.
struct Net {
    /// The point and its distance from the outline.
    at: Vec<(Pt, f64)>,
    next: Vec<Vec<usize>>,
    /// How far the branches into the corners went that were cut off here.
    corner: Vec<f64>,
}

/// A part of the net between two places where it ends or divides.
struct Branch {
    ends: [usize; 2],
    pts: Vec<(Pt, f64)>,
}

impl Branch {
    fn length(&self) -> f64 {
        self.pts.windows(2).map(|w| w[0].0.dist(w[1].0)).sum()
    }
}

/// One island: its outline and its holes.
fn of_island(rings: &[Polyline], pen: f64) -> Vec<Line> {
    let sides: Vec<(Pt, Pt)> = rings.iter().flat_map(|r| (0..r.pts.len()).map(|i| (r.pts[i], r.pts[(i + 1) % r.pts.len()]))).collect();
    let inside = Inside::new(&sides);
    let Some((mut net, widest)) = medial_axis(rings, &inside) else { return vec![] };
    drop_spurs(&mut net);
    let lines = strokes(&net, &sides, &inside);
    if !lines.is_empty() {
        return lines;
    }
    let half = (widest.1 / 2.0).min(pen.max(0.05) / 2.0);
    vec![Line::new(vec![Pt::new(widest.0.x - half, widest.0.y), Pt::new(widest.0.x + half, widest.0.y)], false)]
}

/// The axis without its branches into the corners, and the widest place of the island.
fn medial_axis(rings: &[Polyline], inside: &Inside) -> Option<(Net, (Pt, f64))> {
    let round: f64 = rings.iter().map(|r| closed_length(&r.pts)).sum();
    let area = rings.iter().map(|r| signed_area(&r.pts)).sum::<f64>().abs();
    if !(round > 1e-9 && area > 1e-9) {
        return None;
    }
    // About ten points across the usual width of the strokes.
    let step = (2.0 * area / round / 10.0).max(round / MAX_POINTS as f64);
    // Every point with its outline and how far along it the point is.
    let (mut pts, mut of) = (vec![], vec![]);
    // The place of the first point of every outline in the list, and its length.
    let (mut firsts, mut lengths) = (vec![], vec![]);
    for (k, r) in rings.iter().enumerate() {
        let mut along = 0.0;
        firsts.push(pts.len());
        for i in 0..r.pts.len() {
            let (a, b) = (r.pts[i], r.pts[(i + 1) % r.pts.len()]);
            let l = a.dist(b);
            let n = (l / step).ceil().max(1.0) as usize;
            for j in 0..n {
                let t = j as f64 / n as f64;
                pts.push(delaunator::Point { x: a.x + (b.x - a.x) * t, y: a.y + (b.y - a.y) * t });
                of.push((k, along + l * t));
            }
            along += l;
        }
        lengths.push(along);
    }
    firsts.push(pts.len());
    let tri = delaunator::triangulate(&pts);
    let n = tri.triangles.len() / 3;
    let p = |i: usize| Pt::new(pts[tri.triangles[i]].x, pts[tri.triangles[i]].y);
    let at: Vec<Option<(Pt, f64)>> = (0..n)
        .map(|t| {
            let c = circumcentre(p(3 * t), p(3 * t + 1), p(3 * t + 2))?;
            inside.contains(c).then(|| (c, c.dist(p(3 * t))))
        })
        .collect();
    let widest = at.iter().flatten().copied().max_by(|a, b| a.1.total_cmp(&b.1))?;
    // How far it is along the outline between the two points a piece of the axis lies between, against the width there: twice
    // the width where a bar with a straight end begins, less in a corner that is not sharp.
    let mut joined: Vec<Vec<(usize, bool)>> = vec![vec![]; n];
    for (e, &o) in tri.halfedges.iter().enumerate() {
        if o == delaunator::EMPTY || o < e {
            continue;
        }
        let (t, u) = (e / 3, o / 3);
        let (Some(a), Some(b)) = (at[t], at[u]) else { continue };
        let (i, j) = (tri.triangles[e], tri.triangles[if e % 3 == 2 { e - 2 } else { e + 1 }]);
        // Between two neighbours on the outline there is no axis, only the way to it.
        let gap = i.abs_diff(j);
        if of[i].0 == of[j].0 && (gap == 1 || gap + 1 == firsts[of[i].0 + 1] - firsts[of[i].0]) {
            continue;
        }
        let main = of[i].0 != of[j].0 || {
            let d = (of[i].1 - of[j].1).abs();
            d.min(lengths[of[i].0] - d) >= 2.0 * (a.1 + b.1) * 0.999
        };
        joined[t].push((u, main));
        joined[u].push((t, main));
    }
    // From the tips inwards, so what is left stays in one piece.
    let mut corner = vec![0.0f64; n];
    let mut tips: Vec<usize> = (0..n).filter(|&t| joined[t].len() == 1).collect();
    while let Some(t) = tips.pop() {
        let [(u, false)] = joined[t][..] else { continue };
        joined[t].clear();
        joined[u].retain(|x| x.0 != t);
        corner[u] = corner[u].max(corner[t] + at[t]?.0.dist(at[u]?.0));
        if joined[u].len() == 1 {
            tips.push(u);
        }
    }
    let next = joined.into_iter().map(|j| j.into_iter().map(|x| x.0).collect()).collect();
    Some((Net { at: at.into_iter().map(|a| a.unwrap_or((Pt::new(0.0, 0.0), 0.0))).collect(), next, corner }, widest))
}

fn closed_length(p: &[Pt]) -> f64 {
    (0..p.len()).map(|i| p[i].dist(p[(i + 1) % p.len()])).sum()
}

fn circumcentre(a: Pt, b: Pt, c: Pt) -> Option<Pt> {
    let (bx, by, cx, cy) = (b.x - a.x, b.y - a.y, c.x - a.x, c.y - a.y);
    let d = 2.0 * (bx * cy - by * cx);
    if d.abs() < 1e-14 {
        return None;
    }
    let (b2, c2) = (bx * bx + by * by, cx * cx + cy * cy);
    Some(Pt::new(a.x + (cy * b2 - by * c2) / d, a.y + (bx * c2 - cx * b2) / d))
}

/// The branches between the ends, the places where the net divides and those in `stops`; closed rings have the same place at both ends.
fn branches(net: &Net, stops: &dyn Fn(usize) -> bool) -> Vec<Branch> {
    let stop: Vec<bool> = (0..net.next.len()).map(|i| net.next[i].len() != 2 || stops(i)).collect();
    let mut out = vec![];
    let mut seen = vec![false; net.next.len()];
    let walk = |from: usize, first: usize, seen: &mut Vec<bool>| {
        let (mut before, mut here) = (from, first);
        let mut pts = vec![net.at[from], net.at[first]];
        while !stop[here] && here != from {
            seen[here] = true;
            let to = if net.next[here][0] == before { net.next[here][1] } else { net.next[here][0] };
            (before, here) = (here, to);
            pts.push(net.at[here]);
        }
        (Branch { ends: [from, here], pts }, before)
    };
    for i in (0..net.next.len()).filter(|&i| stop[i]) {
        for &j in &net.next[i] {
            // Each branch once: from its lower end; one that comes back, or a single step, from the lower neighbour.
            if stop[j] {
                if i < j {
                    out.push(walk(i, j, &mut seen).0);
                }
            } else if !seen[j] {
                out.push(walk(i, j, &mut seen).0);
            }
        }
    }
    for i in 0..net.next.len() {
        if !stop[i] && !seen[i] {
            seen[i] = true;
            out.push(walk(i, net.next[i][0], &mut seen).0);
        }
    }
    out
}

/// Take away the branches that end in a small bump of the outline: they stick out of the stroke they start from by less than a third
/// of its width.
fn drop_spurs(net: &mut Net) {
    loop {
        let sticks_out = |b: &Branch| {
            let [tip, foot] = if net.next[b.ends[0]].len() == 1 { b.ends } else { [b.ends[1], b.ends[0]] };
            (net.next[tip].len() == 1 && net.next[foot].len() > 2).then(|| (b.length() + net.at[tip].1) / net.at[foot].1 - 1.0)
        };
        let all = branches(net, &|_| false);
        // All that are at different places at once, the smallest of each place.
        let mut found: Vec<(f64, &Branch)> = all.iter().filter_map(|b| sticks_out(b).filter(|s| *s < 0.6).map(|s| (s, b))).collect();
        if found.is_empty() {
            return;
        }
        found.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut done = std::collections::HashSet::new();
        for (_, b) in found {
            let foot = if net.next[b.ends[0]].len() == 1 { b.ends[1] } else { b.ends[0] };
            if !done.insert(foot) {
                continue;
            }
            // From the tip to the foot.
            let mut here = if foot == b.ends[0] { b.ends[1] } else { b.ends[0] };
            while here != foot {
                let to = net.next[here][0];
                net.next[here].clear();
                net.next[to].retain(|x| *x != here);
                here = to;
            }
        }
    }
}

/// Where a branch comes to a place where strokes meet: up to which of its points it is undisturbed, and how it goes on from there.
struct Arrival {
    branch: usize,
    end: usize,
    cut: Pt,
    /// How far from the end of the branch that is.
    skip: f64,
    dir: Pt,
    weight: f64,
}

/// The point `d` along the branch from its end `end`.
fn along(b: &Branch, end: usize, d: f64) -> Pt {
    let mut left = d;
    let n = b.pts.len();
    let get = |i: usize| b.pts[if end == 0 { i } else { n - 1 - i }].0;
    for i in 1..n {
        let (p, q) = (get(i - 1), get(i));
        let l = p.dist(q);
        if left <= l && l > 0.0 {
            return add(p, Pt::new(q.x - p.x, q.y - p.y), left / l);
        }
        left -= l;
    }
    get(n - 1)
}

fn arrival(b: &Branch, branch: usize, end: usize, r: f64, free: bool) -> Arrival {
    let len = b.length();
    let mut widths: Vec<f64> = b.pts.iter().map(|p| p.1).collect();
    widths.sort_by(f64::total_cmp);
    let usual = widths[widths.len() / 2] * 1.02;
    // The strokes run into each other as long as it is wider than the branch usually is.
    let most = (3.0 * r).min(len * if free { 0.7 } else { 0.4 });
    let mut skip = 0.0;
    let n = b.pts.len();
    for i in 1..n {
        let (p, q) = if end == 0 { (b.pts[i - 1], b.pts[i]) } else { (b.pts[n - i], b.pts[n - 1 - i]) };
        skip += p.0.dist(q.0);
        if skip >= most || (skip >= 0.9 * r && q.1 <= usual) {
            break;
        }
    }
    let skip = skip.min(most);
    let cut = along(b, end, skip);
    let far = along(b, end, (skip + 0.8 * r).min(len));
    let foot = along(b, end, 0.0);
    let dir = if cut.dist(far) > 0.15 * r { direction(far, cut) } else { direction(cut, foot) };
    Arrival { branch, end, cut, skip, dir: dir.unwrap_or(Pt::new(1.0, 0.0)), weight: len.min(3.0 * r) }
}

/// The point nearest to all the lines the branches go on along, held a little at `near` (two that go straight on meet anywhere).
fn meeting_point(a: &[Arrival], near: Pt) -> Option<Pt> {
    let (mut xx, mut xy, mut yy, mut bx, mut by) = (0.0, 0.0, 0.0, 0.0, 0.0);
    let total: f64 = a.iter().map(|v| v.weight).sum();
    for v in a {
        let (nx, ny) = (-v.dir.y, v.dir.x);
        let d = nx * v.cut.x + ny * v.cut.y;
        xx += v.weight * nx * nx;
        xy += v.weight * nx * ny;
        yy += v.weight * ny * ny;
        bx += v.weight * nx * d;
        by += v.weight * ny * d;
    }
    let hold = 1e-4 * total;
    (xx, yy, bx, by) = (xx + hold, yy + hold, bx + hold * near.x, by + hold * near.y);
    let det = xx * yy - xy * xy;
    (det > 0.0).then(|| Pt::new((bx * yy - by * xy) / det, (by * xx - bx * xy) / det))
}

/// The lines to draw: the branches, straight through the places where they meet, those that go on in the same direction in one stroke.
fn strokes(net: &Net, sides: &[(Pt, Pt)], inside: &Inside) -> Vec<Line> {
    // The outer corner of an `L` divides nothing any more, but the axis cuts it as it bends towards the foot of a `T`.
    let bend = |i: usize| net.next[i].len() == 2 && net.corner[i] >= 0.5 * net.at[i].1;
    let all = branches(net, &bend);
    let meets = |i: usize| net.next[i].len() > 2 || bend(i);
    // Places closer than the strokes are wide are one: two strokes that cross at a slant.
    let mut place: Vec<usize> = (0..net.next.len()).collect();
    fn root(p: &mut [usize], mut i: usize) -> usize {
        while p[i] != i {
            p[i] = p[p[i]];
            i = p[i];
        }
        i
    }
    let mut inner = vec![false; all.len()];
    for (k, b) in all.iter().enumerate() {
        let [i, j] = b.ends;
        if i != j && meets(i) && meets(j) && b.length() < net.at[i].1.max(net.at[j].1) {
            let (a, c) = (root(&mut place, i), root(&mut place, j));
            place[a] = c;
            inner[k] = true;
        }
    }
    let mut at_place: std::collections::BTreeMap<usize, Vec<(usize, usize)>> = Default::default();
    let mut nodes: std::collections::BTreeMap<usize, Vec<usize>> = Default::default();
    for (k, b) in all.iter().enumerate() {
        for end in 0..2 {
            if meets(b.ends[end]) {
                let r = root(&mut place, b.ends[end]);
                nodes.entry(r).or_default().push(b.ends[end]);
                if !inner[k] {
                    at_place.entry(r).or_default().push((k, end));
                }
            }
        }
    }
    // For every end of a branch: how much of it is left out, the point it goes to, and the branch it goes on with.
    let mut skip = vec![[0.0f64; 2]; all.len()];
    let mut to: Vec<[Option<Pt>; 2]> = vec![[None; 2]; all.len()];
    let mut mate: Vec<[Option<(usize, usize)>; 2]> = vec![[None; 2]; all.len()];
    for (p, ends) in &at_place {
        let here = &nodes[p];
        let near = here.iter().fold(Pt::new(0.0, 0.0), |s, i| add(s, net.at[*i].0, 1.0 / here.len() as f64));
        let r = here.iter().map(|i| net.at[*i].1).fold(0.0, f64::max);
        let a: Vec<Arrival> = ends.iter().map(|&(k, end)| arrival(&all[k], k, end, r, net.next[all[k].ends[1 - end]].len() == 1)).collect();
        // 1 when the two go straight on into each other.
        let straight = |i: usize, j: usize| -dot(a[i].dir, a[j].dir);
        let mut pairs: Vec<(f64, usize, usize)> = (0..a.len()).flat_map(|i| (i + 1..a.len()).map(move |j| (i, j))).map(|(i, j)| (straight(i, j), i, j)).collect();
        pairs.sort_by(|x, y| y.0.total_cmp(&x.0));
        // Only two, at a slight bend of a curve: the axis is right as it is.
        let keep = a.len() < 2 || (a.len() == 2 && pairs[0].0 > 40f64.to_radians().cos());
        // The legs of a `W` with a flat foot would meet below it: as far that way as there is room for half a stroke.
        let room = |m: Pt| inside.contains(m) && sides.iter().all(|s| seg_dist(s.0, s.1, m) >= 0.3 * r);
        let meet = meeting_point(&a, near).filter(|_| !keep).map(|m| {
            let way = Pt::new(m.x - near.x, m.y - near.y);
            let far = (1.5 * r / m.dist(near).max(1e-9)).min(1.0);
            (0..=20).map(|i| add(near, way, far * (1.0 - i as f64 / 20.0))).find(|m| room(*m)).unwrap_or(near)
        });
        for v in &a {
            skip[v.branch][v.end] = if meet.is_some() { v.skip } else { 0.0 };
            to[v.branch][v.end] = Some(meet.unwrap_or(near));
        }
        for (s, i, j) in pairs {
            let (x, y) = ((a[i].branch, a[i].end), (a[j].branch, a[j].end));
            if (a.len() == 2 || s > 0.7) && mate[x.0][x.1].is_none() && mate[y.0][y.1].is_none() {
                mate[x.0][x.1] = Some(y);
                mate[y.0][y.1] = Some(x);
            }
        }
    }
    // The points of each branch, from its end 0 to its end 1.
    let lines: Vec<Vec<Pt>> = all
        .iter()
        .enumerate()
        .map(|(k, b)| {
            let (len, mut d, mut out) = (b.length(), 0.0, vec![]);
            out.extend(to[k][0]);
            if skip[k][0] > 0.0 {
                out.push(along(b, 0, skip[k][0]));
            }
            for (i, p) in b.pts.iter().enumerate() {
                if i > 0 {
                    d += p.0.dist(b.pts[i - 1].0);
                }
                if d >= skip[k][0] && d <= len - skip[k][1] {
                    out.push(p.0);
                }
            }
            if skip[k][1] > 0.0 {
                out.push(along(b, 1, skip[k][1]));
            }
            out.extend(to[k][1]);
            for end in 0..2 {
                if net.next[b.ends[end]].len() == 1 {
                    if let Some(q) = to_the_end(b, end, sides) {
                        if end == 0 { out.insert(0, q) } else { out.push(q) }
                    }
                }
            }
            out
        })
        .collect();
    let mut used = inner;
    let mut out = vec![];
    // First the strokes that have an end, then the rings.
    for ring in [false, true] {
        for k in 0..all.len() {
            for end in 0..2 {
                if used[k] || (!ring && mate[k][end].is_some()) {
                    continue;
                }
                let (mut pts, mut here, mut closed) = (vec![], (k, end), false);
                loop {
                    used[here.0] = true;
                    let l = &lines[here.0];
                    if here.1 == 0 { pts.extend(l.iter().copied()) } else { pts.extend(l.iter().rev().copied()) }
                    match mate[here.0][1 - here.1] {
                        Some(n) if n == (k, end) => closed = true,
                        Some(n) if !used[n.0] => {
                            here = n;
                            continue;
                        }
                        _ => {}
                    }
                    break;
                }
                // A ring that meets nothing.
                closed |= all[k].ends[0] == all[k].ends[1] && !meets(all[k].ends[0]);
                let r = all[k].pts.iter().map(|p| p.1).sum::<f64>() / all[k].pts.len() as f64;
                let pts = simplify(pts, closed, (0.01 * r).clamp(0.002, 0.05));
                if pts.len() >= 2 {
                    out.push(Line::new(pts, closed));
                }
            }
        }
    }
    out
}

/// A stroke ends as far from its end as from its sides. With a round end the axis was cut off a little before that: where the line
/// has to go on to.
fn to_the_end(b: &Branch, end: usize, sides: &[(Pt, Pt)]) -> Option<Pt> {
    let (tip, r) = if end == 0 { b.pts[0] } else { b.pts[b.pts.len() - 1] };
    let dir = direction(along(b, end, 0.5 * r), tip)?;
    let hit = sides
        .iter()
        .filter_map(|(p, q)| {
            let (ex, ey) = (q.x - p.x, q.y - p.y);
            let d = dir.x * ey - dir.y * ex;
            if d.abs() < 1e-12 {
                return None;
            }
            let (wx, wy) = (p.x - tip.x, p.y - tip.y);
            let (t, u) = ((wx * ey - wy * ex) / d, (wx * dir.y - wy * dir.x) / d);
            (t > 0.0 && (0.0..=1.0).contains(&u)).then_some(t)
        })
        .fold(f64::INFINITY, f64::min);
    let more = (hit - r).min(r);
    (hit.is_finite() && more > 0.02 * r).then(|| add(tip, dir, more))
}

/// Leave out the points that lie on the line of the others (Douglas–Peucker).
fn simplify(mut pts: Vec<Pt>, closed: bool, tol: f64) -> Vec<Pt> {
    pts.dedup_by(|a, b| a.dist(*b) < 1e-6);
    if closed {
        while pts.len() > 1 && pts[0].dist(pts[pts.len() - 1]) < 1e-6 {
            pts.pop();
        }
        if pts.len() < 3 {
            return vec![];
        }
        // From the first point round to itself, with the farthest one kept.
        pts.push(pts[0]);
    }
    let n = pts.len();
    if n < 3 {
        return pts;
    }
    let mut keep = vec![false; n];
    (keep[0], keep[n - 1]) = (true, true);
    let mut todo = vec![(0, n - 1)];
    while let Some((a, b)) = todo.pop() {
        let far = (a + 1..b).map(|i| (i, seg_dist(pts[a], pts[b], pts[i]))).max_by(|x, y| x.1.total_cmp(&y.1));
        if let Some((i, _)) = far.filter(|f| f.1 > tol) {
            keep[i] = true;
            todo.extend([(a, i), (i, b)]);
        }
    }
    let mut out: Vec<Pt> = pts.into_iter().zip(keep).filter(|x| x.1).map(|x| x.0).collect();
    if closed {
        out.pop();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use base_core::geom::Xf;
    use base_core::scene::Scene;

    fn poly(p: &[(f64, f64)]) -> Polyline {
        Polyline::new(p.iter().map(|p| Pt::new(p.0, p.1)).collect(), true)
    }

    fn lines(rings: Vec<Polyline>) -> Vec<Line> {
        let mut s = Scene::default();
        s.add(0, Kind::Path(rings), Xf::IDENTITY);
        of_shapes(&s.shapes.iter().collect::<Vec<_>>(), 0.4)
    }

    /// The two ends of a line that has only two points, the left or upper one first.
    fn ends(l: &Line) -> [(f64, f64); 2] {
        assert_eq!((l.pts.len(), l.closed), (2, false), "{l:?}");
        let mut e = [(l.pts[0].x, l.pts[0].y), (l.pts[1].x, l.pts[1].y)];
        if (e[0].0 + e[0].1) > (e[1].0 + e[1].1) {
            e.swap(0, 1);
        }
        e
    }

    fn near(a: [(f64, f64); 2], b: [(f64, f64); 2], tol: f64) {
        for (p, q) in a.iter().zip(b) {
            assert!((p.0 - q.0).abs() < tol && (p.1 - q.1).abs() < tol, "{a:?} is not {b:?}");
        }
    }

    /// The letter of the request: the bar is one straight line, the foot another one that starts on it, both in the middle.
    #[test]
    fn a_t_is_a_straight_bar_and_a_straight_foot_in_the_middle_of_their_widths() {
        let t = poly(&[(0.0, 0.0), (132.0, 0.0), (132.0, 20.0), (77.0, 20.0), (77.0, 176.0), (55.0, 176.0), (55.0, 20.0), (0.0, 20.0)]);
        let mut l = lines(vec![t]);
        assert_eq!(l.len(), 2, "{l:?}");
        l.sort_by(|a, b| (a.pts[0].y - a.pts[1].y).abs().total_cmp(&(b.pts[0].y - b.pts[1].y).abs()));
        near(ends(&l[0]), [(10.0, 10.0), (122.0, 10.0)], 0.3);
        near(ends(&l[1]), [(66.0, 10.0), (66.0, 165.0)], 0.3);
    }

    #[test]
    fn a_corner_is_sharp_a_cross_is_two_lines_and_a_ring_is_closed() {
        let l = lines(vec![poly(&[(0.0, 0.0), (10.0, 0.0), (10.0, 50.0), (60.0, 50.0), (60.0, 60.0), (0.0, 60.0)])]);
        assert_eq!((l.len(), l[0].pts.len()), (1, 3), "{l:?}");
        assert!(l[0].pts[1].dist(Pt::new(5.0, 55.0)) < 0.1, "{l:?}");
        let x = [(20.0, 0.0), (30.0, 0.0), (30.0, 20.0), (50.0, 20.0), (50.0, 30.0), (30.0, 30.0), (30.0, 50.0), (20.0, 50.0), (20.0, 30.0), (0.0, 30.0), (0.0, 20.0), (20.0, 20.0)];
        let l = lines(vec![poly(&x)]);
        assert_eq!(l.len(), 2, "{l:?}");
        assert!(l.iter().all(|l| l.pts.len() == 2 && l.pts[0].dist(l.pts[1]) > 39.0), "{l:?}");
        let circle = |r: f64| Polyline::new((0..90).map(|i| (i as f64 * 4.0).to_radians()).map(|a| Pt::new(r * a.cos(), r * a.sin())).collect(), true);
        let l = lines(vec![circle(10.0), circle(6.0)]);
        assert_eq!((l.len(), l[0].closed), (1, true), "{l:?}");
        assert!(l[0].pts.iter().all(|p| (p.dist(Pt::new(0.0, 0.0)) - 8.0).abs() < 0.05), "{l:?}");
    }

    #[test]
    fn a_dot_is_a_dot_and_a_bump_of_the_outline_makes_no_branch() {
        let l = lines(vec![poly(&[(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0)])]);
        assert_eq!(l.len(), 1);
        assert!((l[0].length() - 0.4).abs() < 1e-9 && l[0].pts[0].dist(Pt::new(1.8, 2.0)) < 0.1, "{l:?}");
        let l = lines(vec![poly(&[(0.0, 0.0), (40.0, 0.0), (40.0, 10.0), (21.0, 10.0), (21.0, 11.0), (20.0, 11.0), (20.0, 10.0), (0.0, 10.0)])]);
        assert_eq!(l.len(), 1, "{l:?}");
        assert!(l[0].pts.iter().all(|p| (p.y - 5.0).abs() < 0.3), "{l:?}");
        // Nothing to enclose, nothing to draw here.
        assert!(lines(vec![poly(&[(0.0, 0.0), (10.0, 0.0)]), poly(&[(0.0, 0.0), (10.0, 0.0), (20.0, 0.0)])]).is_empty());
    }

    /// Every point of the line lies in the letter, and the line is much shorter than the outline.
    #[test]
    fn the_letters_of_a_font_are_drawn_inside_their_outlines() {
        let mut s = Scene::default();
        let t = base_core::text::TextData { text: "This is the time of my life ... ABKMQRSWXZ 0123456789 &@".into(), size: 12.0, ..Default::default() };
        s.add(0, Kind::Text(t), Xf::IDENTITY);
        let outline = s.shapes[0].polys();
        let l = of_shapes(&[&s.shapes[0]], 0.4);
        assert!(l.len() > 50);
        let inside = |p: &Pt| outline.iter().filter(|r| r.contains(*p)).count() % 2 == 1;
        let out = l.iter().flat_map(|l| l.pts.windows(2).map(|w| Pt::new((w[0].x + w[1].x) / 2.0, (w[0].y + w[1].y) / 2.0)).chain(l.pts.iter().copied())).filter(|p| !inside(p)).count();
        assert_eq!(out, 0, "points outside the letters");
        let sum = |p: &[Polyline]| p.iter().map(|p| p.length()).sum::<f64>();
        assert!(sum(&l) < 0.55 * sum(&outline), "{} of {}", sum(&l), sum(&outline));
    }
}
