//! Geometric estimates used to rank reaction layouts before native validation.

use std::collections::BTreeSet;

use crate::model::{Layout, Pose};

/// Space around the cleaving bond, measured in units of two label heights.
pub const BLAST_RADIUS: f64 = 2.25;
/// Samples include both authored endpoints and the intervening travel.
pub const TRAVEL_TIMES: [f64; 7] = [0.0, 0.14, 0.31, 0.48, 0.65, 0.82, 1.0];

/// Returns a sampled point along a quadratic travel path.
pub fn point_at(before: [f64; 2], control: [f64; 2], end: [f64; 2], time: f64) -> [f64; 2] {
    let remaining = 1.0 - time;
    let weights = [remaining * remaining, 2.0 * remaining * time, time * time];
    std::array::from_fn(|axis| {
        weights[0] * before[axis] + weights[1] * control[axis] + weights[2] * end[axis]
    })
}

/// Weighted costs for the authored poses and sampled paths. Lower is better.
#[derive(Debug, Default)]
pub struct Metrics {
    /// Ink and canvas edges within the blast radius.
    pub blast: f64,
    /// Offset of the blast from the center of the drawing.
    pub center: f64,
    /// Label overlaps, strokes close to unrelated labels, and stroke crossings.
    pub collision: f64,
    /// Short travel of moving endpoints of the cleaving bond.
    pub travel: f64,
    /// Area across poses and clearance from the canvas edges.
    pub footprint: f64,
}

impl Metrics {
    /// Returns the total cost without the search's preference for smaller edits.
    pub fn total(&self) -> f64 {
        self.blast + self.center + self.collision + self.travel + self.footprint
    }
}

/// Scores a single pose against the layout's topology and visible ink.
pub fn metrics(layout: &Layout, pose: &Pose) -> Metrics {
    Scorer::new(layout).metrics(pose)
}

pub(crate) struct Scorer<'a> {
    layout: &'a Layout,
    labels: Vec<usize>,
    before: Vec<[usize; 2]>,
    shared: Vec<[usize; 2]>,
    end: Vec<[usize; 2]>,
    earlier_strokes: Vec<Vec<[usize; 2]>>,
}

impl<'a> Scorer<'a> {
    pub(crate) fn new(layout: &'a Layout) -> Self {
        let visible = |[a, b]: &&[usize; 2]| !layout.hidden[*a] && !layout.hidden[*b];
        let labels = layout
            .radii
            .iter()
            .enumerate()
            .filter_map(|(index, &radius)| (radius > 0.0 && !layout.hidden[index]).then_some(index))
            .collect();
        let strokes =
            |edges: &BTreeSet<[usize; 2]>| edges.iter().filter(visible).copied().collect();
        Self {
            layout,
            labels,
            before: strokes(&layout.before_edges),
            shared: layout
                .before_edges
                .intersection(&layout.end_edges)
                .filter(visible)
                .copied()
                .collect(),
            end: strokes(&layout.end_edges),
            earlier_strokes: layout
                .earlier
                .iter()
                .map(|endpoint| strokes(&endpoint.edges))
                .collect(),
        }
    }

    pub(crate) fn metrics(&self, pose: &Pose) -> Metrics {
        let layout = self.layout;
        let [a, b] = layout.hero;
        let anchor =
            std::array::from_fn(|axis| (pose.before[a][axis] + pose.before[b][axis]) * 0.5);
        let blast = self.blast_cost(pose, anchor);
        let mut footprint = Footprint::default();
        // Keep single-step footprint accounting when prior steps only hold that pose.
        if layout.earlier.is_empty() {
            footprint.include(layout, &pose.initial);
        }
        for positions in [&pose.before, &pose.end] {
            footprint.include(layout, positions);
        }

        let mut intermediate = vec![[0.0; 2]; pose.before.len()];
        let mut earlier_collision = 0.0;
        for (endpoint, strokes) in layout.earlier.iter().zip(&self.earlier_strokes) {
            let positions = layout.positions_after_initial_edit(&pose.initial, &endpoint.positions);
            for (point, position) in intermediate.iter_mut().zip(positions) {
                *point = position;
            }
            footprint.include(layout, &intermediate);
            earlier_collision += self.collision(&intermediate, strokes);
        }

        let travel_times = &TRAVEL_TIMES[1..TRAVEL_TIMES.len() - 1];
        let mut travel_collision = 0.0;
        for &time in travel_times {
            for (index, point) in intermediate.iter_mut().enumerate() {
                *point = point_at(
                    pose.before[index],
                    pose.controls[index],
                    pose.end[index],
                    time,
                );
            }
            footprint.include(layout, &intermediate);
            travel_collision += self.collision(&intermediate, &self.shared);
        }
        let collision = self.collision(&pose.before, &self.before)
            + 1.8 * travel_collision / travel_times.len() as f64
            + self.collision(&pose.end, &self.end)
            + earlier_collision;
        let travel = layout
            .hero
            .iter()
            .map(|&index| distance(pose.before[index], pose.end[index]))
            .filter(|&length| length > 1e-6)
            .map(|length| positive_square(1.65 - length))
            .sum::<f64>();
        let (center, area) = footprint.costs(layout.viewport, anchor);
        Metrics {
            blast,
            center: 14.0 * center,
            collision: 26.0 * collision,
            travel: 1.5 * travel,
            footprint: area,
        }
    }

    fn blast_cost(&self, pose: &Pose, anchor: [f64; 2]) -> f64 {
        let layout = self.layout;
        let labels = self
            .labels
            .iter()
            .filter(|index| !layout.hero.contains(index))
            .map(|&index| {
                positive_square(
                    BLAST_RADIUS + layout.radii[index] - distance(pose.before[index], anchor),
                )
            })
            .sum::<f64>();
        let mut strokes = 0.0;
        for &[a, b] in &self.before {
            if layout.hero.contains(&a) || layout.hero.contains(&b) {
                continue;
            }
            for fraction in [0.25, 0.5, 0.75] {
                let point = std::array::from_fn(|axis| {
                    pose.before[a][axis] + fraction * (pose.before[b][axis] - pose.before[a][axis])
                });
                strokes += positive_square(BLAST_RADIUS - distance(point, anchor));
            }
        }
        let border = anchor
            .into_iter()
            .zip(layout.viewport)
            .map(|(value, limit)| {
                positive_square(BLAST_RADIUS - value)
                    + positive_square(value + BLAST_RADIUS - limit)
            })
            .sum::<f64>();
        labels + 0.12 * strokes + border
    }

    fn collision(&self, positions: &[[f64; 2]], edges: &[[usize; 2]]) -> f64 {
        let radii = &self.layout.radii;
        let mut overlap = 0.0;
        for (left, &a) in self.labels.iter().enumerate() {
            for &b in &self.labels[left + 1..] {
                let gap = radii[a] + radii[b];
                let [x, y] = difference(positions[a], positions[b]);
                let squared_distance = x * x + y * y;
                if squared_distance < gap * gap {
                    overlap += (gap - squared_distance.sqrt()).powi(2);
                }
            }
        }

        let mut crossings = 0.0;
        for (left, &[a, b]) in edges.iter().enumerate() {
            let stroke = Stroke::new(positions[a], positions[b]);
            for &label in &self.labels {
                if label != a && label != b {
                    overlap += stroke.label_overlap(positions[label], radii[label] + 0.035);
                }
            }
            for &[c, d] in &edges[left + 1..] {
                if a != c && a != d && b != c && b != d {
                    crossings += stroke.crossing(positions[c], positions[d]);
                }
            }
        }
        overlap + 0.8 * crossings
    }
}

#[derive(Clone, Copy)]
struct Footprint {
    lower: [f64; 2],
    upper: [f64; 2],
    outside: f64,
}

impl Default for Footprint {
    fn default() -> Self {
        Self {
            lower: [f64::INFINITY; 2],
            upper: [f64::NEG_INFINITY; 2],
            outside: 0.0,
        }
    }
}

impl Footprint {
    fn include(&mut self, layout: &Layout, positions: &[[f64; 2]]) {
        for (index, point) in positions.iter().enumerate() {
            for (axis, &value) in point.iter().enumerate() {
                self.outside += positive_square(0.02 - value)
                    + positive_square(value + 0.02 - layout.viewport[axis]);
                if !layout.hidden[index] {
                    self.lower[axis] = self.lower[axis].min(value - layout.radii[index]);
                    self.upper[axis] = self.upper[axis].max(value + layout.radii[index]);
                }
            }
        }
    }

    fn costs(self, viewport: [f64; 2], anchor: [f64; 2]) -> (f64, f64) {
        let mut boundary = self.outside;
        if self.lower[0].is_infinite() {
            return (0.0, 1500.0 * boundary);
        }
        let dimensions = difference(self.upper, self.lower);
        let mut center = 0.0;
        for (axis, dimension) in dimensions.into_iter().enumerate() {
            let midpoint = (self.lower[axis] + self.upper[axis]) * 0.5;
            center += ((anchor[axis] - midpoint) / dimension.max(1e-9)).powi(2);
            boundary += positive_square(0.12 - self.lower[axis])
                + positive_square(self.upper[axis] + 0.12 - viewport[axis]);
        }
        (
            center,
            0.065 * dimensions[0] * dimensions[1] + 1500.0 * boundary,
        )
    }
}

struct Stroke {
    start: [f64; 2],
    vector: [f64; 2],
    lower: [f64; 2],
    upper: [f64; 2],
    length_squared: f64,
}

impl Stroke {
    fn new(start: [f64; 2], end: [f64; 2]) -> Self {
        let [x, y] = difference(end, start);
        Self {
            start,
            vector: [x, y],
            lower: [start[0].min(end[0]), start[1].min(end[1])],
            upper: [start[0].max(end[0]), start[1].max(end[1])],
            length_squared: (x * x + y * y).max(1e-12),
        }
    }

    fn label_overlap(&self, point: [f64; 2], gap: f64) -> f64 {
        if point[0] < self.lower[0] - gap
            || point[0] > self.upper[0] + gap
            || point[1] < self.lower[1] - gap
            || point[1] > self.upper[1] + gap
        {
            return 0.0;
        }
        let [x, y] = difference(point, self.start);
        let [dx, dy] = self.vector;
        let fraction = ((x * dx + y * dy) / self.length_squared).clamp(0.0, 1.0);
        let distance = (x - fraction * dx).hypot(y - fraction * dy);
        positive_square(gap - distance)
    }

    fn crossing(&self, start: [f64; 2], end: [f64; 2]) -> f64 {
        if (0..2).any(|axis| {
            (start[axis] < self.lower[axis] && end[axis] < self.lower[axis])
                || (start[axis] > self.upper[axis] && end[axis] > self.upper[axis])
        }) {
            return 0.0;
        }
        let vector = difference(end, start);
        let denominator = cross(self.vector, vector);
        if denominator.abs() <= 1e-10 {
            return 0.0;
        }
        let offset = difference(start, self.start);
        let t = cross(offset, vector) / denominator;
        let s = cross(offset, self.vector) / denominator;
        t.min(1.0 - t).min(s).min(1.0 - s).max(0.0)
    }
}

fn positive_square(value: f64) -> f64 {
    value.max(0.0).powi(2)
}

fn difference(first: [f64; 2], second: [f64; 2]) -> [f64; 2] {
    [first[0] - second[0], first[1] - second[1]]
}

fn distance(first: [f64; 2], second: [f64; 2]) -> f64 {
    let [x, y] = difference(first, second);
    x.hypot(y)
}

fn cross(first: [f64; 2], second: [f64; 2]) -> f64 {
    first[0] * second[1] - first[1] * second[0]
}
