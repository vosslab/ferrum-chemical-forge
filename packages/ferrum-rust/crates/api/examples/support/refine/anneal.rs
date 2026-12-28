//! Seeded Metropolis search over the layout's bounded geometric edits.

use crate::model::{Layout, Pose};
use crate::score::{Metrics, Scorer};

const BACKOFF: [f64; 7] = [1.0, 0.8, 0.6, 0.42, 0.25, 0.14, 0.06];
const POLISH_STEPS: [f64; 4] = [0.08, 0.04, 0.02, 0.01];

/// Returns the best scoring pose followed by smaller and geometrically distinct proposals.
pub fn candidates(layout: &Layout, seed: u64) -> Vec<Pose> {
    let bounds = layout.bounds();
    if bounds.is_empty() {
        return Vec::new();
    }
    let scorer = Scorer::new(layout);
    let baseline = scorer.metrics(&layout.original());
    let search = Search {
        layout,
        bounds: &bounds,
        scorer,
        baseline,
    };
    let mut random = SplitMix64(seed);

    // Pairwise ink checks dominate the work. Keep the search bounded as drawings grow.
    let ink_count = layout.radii.len() + layout.before_edges.len().max(layout.end_edges.len());
    let evaluations = (40_000_000 / ink_count.max(1).pow(2)).clamp(18, 4_800);
    let restarts = (evaluations / 220).clamp(1, 6);
    let evaluations_per_run = evaluations / restarts;
    let polish_rounds = (evaluations_per_run / (8 * bounds.len())).min(POLISH_STEPS.len());
    let annealing_steps = (evaluations_per_run - 2 * bounds.len() * polish_rounds)
        .min(160 + 60 * bounds.len().min(10));
    let mut ranked: [Vec<Proposal>; BACKOFF.len()] = std::array::from_fn(|_| Vec::new());
    for _ in 0..restarts {
        let best = search.run(annealing_steps, polish_rounds, &mut random);
        for proposal in std::iter::once(best.objective).chain(best.improving) {
            for (fraction, group) in BACKOFF.into_iter().zip(&mut ranked) {
                let parameters: Vec<_> = proposal
                    .parameters
                    .iter()
                    .map(|parameter| parameter * fraction)
                    .collect();
                let measures = search.scorer.metrics(&layout.pose(&parameters));
                if improves(&search.baseline, &measures) {
                    group.push(Proposal {
                        score: measures.total(),
                        parameters,
                    });
                }
            }
        }
    }
    for group in &mut ranked {
        group.sort_by(|a, b| a.score.total_cmp(&b.score));
    }
    shortlist(&ranked, &bounds)
        .into_iter()
        .map(|proposal| layout.pose(&proposal.parameters))
        .collect()
}

fn shortlist<'a>(
    ranked: &'a [Vec<Proposal>; BACKOFF.len()],
    bounds: &[(f64, f64)],
) -> Vec<&'a Proposal> {
    let leaders = ranked.iter().filter_map(|group| group.first());
    let mut selected: Vec<_> = leaders
        .clone()
        .min_by(|a, b| a.score.total_cmp(&b.score))
        .into_iter()
        .collect();

    // Try one strong candidate for each edit size before considering a second
    // basin. Native playback validation is substantially costlier than scoring.
    for leader in leaders {
        if separated(leader, &selected, bounds, 0.0) {
            selected.push(leader);
        }
    }
    for group in ranked {
        if let Some(alternative) = group
            .iter()
            .find(|candidate| separated(candidate, &selected, bounds, 0.025))
        {
            selected.push(alternative);
        }
    }
    selected
}

fn separated(
    candidate: &Proposal,
    selected: &[&Proposal],
    bounds: &[(f64, f64)],
    separation: f64,
) -> bool {
    selected.iter().all(|prior| {
        candidate
            .parameters
            .iter()
            .zip(&prior.parameters)
            .zip(bounds)
            .any(|((a, b), (low, high))| (a - b).abs() > 1e-6 + separation * (high - low))
    })
}

fn improves(baseline: &Metrics, trial: &Metrics) -> bool {
    trial.total() < baseline.total() - 1e-6
        && trial.blast <= baseline.blast + 1e-6
        && trial.collision <= baseline.collision + 0.002
}

struct Proposal {
    parameters: Vec<f64>,
    score: f64,
}

struct Best {
    objective: Proposal,
    improving: Option<Proposal>,
}

struct Search<'a> {
    layout: &'a Layout,
    bounds: &'a [(f64, f64)],
    scorer: Scorer<'a>,
    baseline: Metrics,
}

impl Search<'_> {
    fn run(&self, steps: usize, polish_rounds: usize, random: &mut SplitMix64) -> Best {
        let mut current = vec![0.0; self.bounds.len()];
        let mut next = current.clone();
        let mut current_score = self.evaluate(&current).0;
        let mut best = Best {
            objective: Proposal {
                score: current_score,
                parameters: current.clone(),
            },
            improving: None,
        };
        let starting_temperature = 0.85 + 0.03 * self.baseline.total().min(50.0);
        for step in 0..steps {
            let progress = step as f64 / steps as f64;
            let temperature = starting_temperature * 0.0075_f64.powf(progress);
            let jump = 0.25 * (1.0 - progress) + 0.015;
            next.copy_from_slice(&current);
            if random.unit() < 0.22 {
                for (value, &bounds) in next.iter_mut().zip(self.bounds) {
                    perturb(value, bounds, jump, random);
                }
            } else {
                let index = (random.unit() * self.bounds.len() as f64) as usize;
                perturb(&mut next[index], self.bounds[index], jump, random);
            }
            let next_score = self.consider(&mut best, &next);
            let change = next_score - current_score;
            if change <= 0.0 || random.unit() < (-change / temperature).exp() {
                std::mem::swap(&mut current, &mut next);
                current_score = next_score;
            }
        }

        // A short coordinate search tightens the best basin once the search has cooled.
        for fraction in &POLISH_STEPS[..polish_rounds] {
            for (index, &(low, high)) in self.bounds.iter().enumerate() {
                next.copy_from_slice(&best.objective.parameters);
                let original = next[index];
                for direction in [-1.0, 1.0] {
                    next[index] = (original + direction * fraction * (high - low)).clamp(low, high);
                    self.consider(&mut best, &next);
                }
            }
        }
        best
    }

    fn evaluate(&self, parameters: &[f64]) -> (f64, Metrics) {
        let measures = self.scorer.metrics(&self.layout.pose(parameters));
        let clearance_loss = (measures.blast - self.baseline.blast).max(0.0);
        let collision_risk = (measures.collision - self.baseline.collision).max(0.0);
        let edits = parameters.iter().map(|value| value * value).sum::<f64>();
        let objective = measures.total()
            + 1.4 * measures.blast
            + 24.0 * clearance_loss
            + 22.0 * collision_risk
            + 0.12 * edits;
        (objective, measures)
    }

    fn consider(&self, best: &mut Best, parameters: &[f64]) -> f64 {
        let (objective, measures) = self.evaluate(parameters);
        if objective < best.objective.score {
            best.objective.score = objective;
            best.objective.parameters.copy_from_slice(parameters);
        }
        if improves(&self.baseline, &measures)
            && best
                .improving
                .as_ref()
                .is_none_or(|prior| measures.total() < prior.score)
        {
            best.improving = Some(Proposal {
                score: measures.total(),
                parameters: parameters.to_vec(),
            });
        }
        objective
    }
}

fn perturb(value: &mut f64, (low, high): (f64, f64), jump: f64, random: &mut SplitMix64) {
    let delta = (2.0 * random.unit() - 1.0) * jump * (high - low);
    *value = (*value + delta).clamp(low, high);
}

// SplitMix64 keeps each developer run reproducible without a runtime dependency.
struct SplitMix64(u64);

impl SplitMix64 {
    fn unit(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut bits = self.0;
        bits = (bits ^ (bits >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        bits = (bits ^ (bits >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        bits ^= bits >> 31;
        (bits >> 11) as f64 / (1_u64 << 53) as f64
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use ferrum_api::reaction::{ReactionSources, prepare_reaction};

    use super::{Layout, Scorer, candidates};

    #[test]
    fn seeded_refinement_improves_pfk_without_stretching_bonds() {
        let script = include_str!("../../../../../../../examples/reactions/glycolysis/03_pfk.json");
        let drawing = include_str!(
            "../../../../../../../examples/reactions/glycolysis/pfk_fructose_6_phosphate_atp.cdml"
        );
        let sources = BTreeMap::from([(
            "pfk_fructose_6_phosphate_atp.cdml".to_string(),
            drawing.to_string(),
        )]);
        let prepared = prepare_reaction(
            serde_json::from_str(script).expect("PFK script should deserialize"),
            &ReactionSources::new(&sources),
        )
        .expect("the authored PFK reaction should prepare");
        let layout = Layout::new(&prepared, &[]).expect("PFK should support refinement");
        let original = layout.original();
        let scorer = Scorer::new(&layout);
        let baseline = scorer.metrics(&original);
        let atom_index = |id| {
            prepared.endpoints()[0]
                .atoms
                .iter()
                .position(|atom| atom.id.as_str() == id)
                .expect("the PFK drawing should contain the named atom")
        };
        let bond_length = |positions: &[[f64; 2]], a, b| {
            let [ax, ay] = positions[atom_index(a)];
            let [bx, by] = positions[atom_index(b)];
            (ax - bx).hypot(ay - by)
        };
        let select = || {
            let pose = candidates(&layout, 26)
                .into_iter()
                .next()
                .expect("seeded refinement should propose an improvement");
            let measures = scorer.metrics(&pose);
            assert!(measures.total() < baseline.total());
            for (before, after, a, b) in [
                (&original.initial, &pose.initial, "sugar/c2", "sugar/c3"),
                (
                    &original.end,
                    &pose.end,
                    "atp/p_gamma",
                    "atp/o_gamma_double",
                ),
                (&original.end, &pose.end, "sugar/o1", "atp/p_gamma"),
            ] {
                let change = bond_length(after, a, b) - bond_length(before, a, b);
                assert!(change.abs() < 1e-8, "bond {a} to {b} changed by {change}");
            }
            measures
        };

        let selected = select();
        let replay = select();
        assert!((selected.total() - replay.total()).abs() < 1e-8);
        assert!((selected.blast - replay.blast).abs() < 1e-8);
    }
}
