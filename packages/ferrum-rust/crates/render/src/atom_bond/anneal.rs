//! Deterministic binary simulated annealing for coupled label-placement choices.
//!
//! Hard exclusions are solved exactly before optimization. The annealer explores
//! only legal states and finishes with a bounded downhill pass on the best state.

/// Choose a legal binary state with low total placement cost.
///
/// Each row supplies the unary cost for state zero and state one.  Infinite values
/// forbid a state.  A pair matrix is indexed by the first state and then the second
/// state, and infinite entries forbid the corresponding joint placement.  The result
/// is deterministic for identical inputs.
pub(super) fn solve(
    costs: &[[f64; 2]],
    pairs: &[(usize, usize, [[f64; 2]; 2])],
) -> Option<Vec<usize>> {
    validate_problem(costs, pairs)?;
    if pairs.is_empty() {
        return costs
            .iter()
            .map(|cost| {
                let best = usize::from(cost[1] < cost[0]);
                cost[best].is_finite().then_some(best)
            })
            .collect();
    }
    let mut state = feasible_seed(costs.len(), costs, pairs)?;

    let neighbors = neighbors(costs.len(), pairs);
    let mut current = total_cost(&state, costs, pairs);
    let mut best = state.clone();
    let mut best_cost = current;
    let mut random = Random::new(seed(costs, pairs));
    let iterations = (costs.len() * 96 + pairs.len() * 12).clamp(192, 12_000);
    for iteration in 0..iterations {
        let index = random.index(costs.len());
        let proposal = 1 - state[index];
        let difference = flip_difference(index, proposal, &state, costs, pairs, &neighbors);
        if !difference.is_finite() {
            continue;
        }
        let remaining = 1.0 - iteration as f64 / iterations as f64;
        let temperature = 0.004 + 0.36 * remaining * remaining;
        if difference <= 0.0 || random.unit() < (-difference / temperature).exp() {
            state[index] = proposal;
            current += difference;
            if current < best_cost {
                best = state.clone();
                best_cost = current;
            }
        }
    }
    greedy_descent(&mut best, costs, pairs, &neighbors);
    Some(best)
}

fn validate_problem(costs: &[[f64; 2]], pairs: &[(usize, usize, [[f64; 2]; 2])]) -> Option<()> {
    for cost in costs.iter().flatten() {
        if cost.is_nan() || *cost < 0.0 {
            return None;
        }
    }
    for &(first, second, matrix) in pairs {
        if first == second || first >= costs.len() || second >= costs.len() {
            return None;
        }
        for cost in matrix.iter().flatten() {
            if cost.is_nan() || *cost < 0.0 {
                return None;
            }
        }
    }
    Some(())
}

fn feasible_seed(
    count: usize,
    costs: &[[f64; 2]],
    pairs: &[(usize, usize, [[f64; 2]; 2])],
) -> Option<Vec<usize>> {
    let mut graph = vec![Vec::new(); count * 2];
    let mut reverse = vec![Vec::new(); count * 2];
    let mut add_implication = |from: usize, to: usize| {
        graph[from].push(to);
        reverse[to].push(from);
    };
    for (index, cost) in costs.iter().enumerate() {
        for (state, value) in cost.iter().enumerate() {
            if !value.is_finite() {
                add_implication(literal(index, state), literal(index, 1 - state));
            }
        }
    }
    for &(first, second, matrix) in pairs {
        for (first_state, row) in matrix.iter().enumerate() {
            for (second_state, value) in row.iter().enumerate() {
                if !value.is_finite() {
                    add_implication(
                        literal(first, first_state),
                        literal(second, 1 - second_state),
                    );
                    add_implication(
                        literal(second, second_state),
                        literal(first, 1 - first_state),
                    );
                }
            }
        }
    }
    let components = strongly_connected_components(&graph, &reverse);
    let mut state = Vec::with_capacity(count);
    for index in 0..count {
        let zero = components[literal(index, 0)];
        let one = components[literal(index, 1)];
        if zero == one {
            return None;
        }
        state.push(usize::from(one > zero));
    }
    if hard_constraints_hold(&state, costs, pairs) {
        Some(state)
    } else {
        None
    }
}

fn strongly_connected_components(graph: &[Vec<usize>], reverse: &[Vec<usize>]) -> Vec<usize> {
    let mut seen = vec![false; graph.len()];
    let mut order = Vec::with_capacity(graph.len());
    for start in 0..graph.len() {
        if seen[start] {
            continue;
        }
        let mut stack = vec![(start, 0)];
        seen[start] = true;
        while let Some((node, next)) = stack.last_mut() {
            if *next < graph[*node].len() {
                let neighbor = graph[*node][*next];
                *next += 1;
                if !seen[neighbor] {
                    seen[neighbor] = true;
                    stack.push((neighbor, 0));
                }
            } else {
                order.push(*node);
                stack.pop();
            }
        }
    }
    let mut components = vec![usize::MAX; graph.len()];
    let mut component = 0;
    for start in order.into_iter().rev() {
        if components[start] != usize::MAX {
            continue;
        }
        let mut stack = vec![start];
        components[start] = component;
        while let Some(node) = stack.pop() {
            for &neighbor in &reverse[node] {
                if components[neighbor] == usize::MAX {
                    components[neighbor] = component;
                    stack.push(neighbor);
                }
            }
        }
        component += 1;
    }
    components
}

fn neighbors(count: usize, pairs: &[(usize, usize, [[f64; 2]; 2])]) -> Vec<Vec<usize>> {
    let mut result = vec![Vec::new(); count];
    for (pair_index, &(first, second, _)) in pairs.iter().enumerate() {
        result[first].push(pair_index);
        result[second].push(pair_index);
    }
    result
}

fn total_cost(state: &[usize], costs: &[[f64; 2]], pairs: &[(usize, usize, [[f64; 2]; 2])]) -> f64 {
    costs
        .iter()
        .enumerate()
        .map(|(index, cost)| cost[state[index]])
        .chain(
            pairs
                .iter()
                .map(|&(first, second, matrix)| matrix[state[first]][state[second]]),
        )
        .sum()
}

fn flip_difference(
    index: usize,
    proposed: usize,
    state: &[usize],
    costs: &[[f64; 2]],
    pairs: &[(usize, usize, [[f64; 2]; 2])],
    neighbors: &[Vec<usize>],
) -> f64 {
    let mut difference = costs[index][proposed] - costs[index][state[index]];
    for &pair_index in &neighbors[index] {
        let (first, second, matrix) = pairs[pair_index];
        let old = matrix[state[first]][state[second]];
        let new = if first == index {
            matrix[proposed][state[second]]
        } else {
            matrix[state[first]][proposed]
        };
        difference += new - old;
    }
    difference
}

fn greedy_descent(
    state: &mut [usize],
    costs: &[[f64; 2]],
    pairs: &[(usize, usize, [[f64; 2]; 2])],
    neighbors: &[Vec<usize>],
) {
    // Bound the cleanup as well as the stochastic search. On ties keep
    // the conventional right side, including for distant uncoupled sites.
    for _ in 0..=state.len().min(32) {
        let mut improved = false;
        for index in 0..state.len() {
            let proposed = 1 - state[index];
            let difference = flip_difference(index, proposed, state, costs, pairs, neighbors);
            if difference < 0.0 || (difference == 0.0 && proposed == 0) {
                state[index] = proposed;
                improved = true;
            }
        }
        if !improved {
            return;
        }
    }
}

fn hard_constraints_hold(
    state: &[usize],
    costs: &[[f64; 2]],
    pairs: &[(usize, usize, [[f64; 2]; 2])],
) -> bool {
    state
        .iter()
        .enumerate()
        .all(|(index, &selected)| costs[index][selected].is_finite())
        && pairs
            .iter()
            .all(|&(first, second, matrix)| matrix[state[first]][state[second]].is_finite())
}

const fn literal(index: usize, state: usize) -> usize {
    index * 2 + state
}

fn seed(costs: &[[f64; 2]], pairs: &[(usize, usize, [[f64; 2]; 2])]) -> u64 {
    let mut value = 0x7a7e_57d1_0c59_9a41_u64;
    for cost in costs.iter().flatten() {
        value = mix(value, cost.to_bits());
    }
    for &(first, second, matrix) in pairs {
        value = mix(value, first as u64);
        value = mix(value, second as u64);
        for cost in matrix.iter().flatten() {
            value = mix(value, cost.to_bits());
        }
    }
    value
}

const fn mix(value: u64, input: u64) -> u64 {
    value.rotate_left(11) ^ input.wrapping_mul(0x9e37_79b9_7f4a_7c15)
}

struct Random {
    state: u64,
}

impl Random {
    const fn new(seed: u64) -> Self {
        Self { state: seed | 1 }
    }

    fn next(&mut self) -> u64 {
        self.state ^= self.state >> 12;
        self.state ^= self.state << 25;
        self.state ^= self.state >> 27;
        self.state.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }

    fn index(&mut self, upper: usize) -> usize {
        (self.next() % upper as u64) as usize
    }

    fn unit(&mut self) -> f64 {
        let fraction = self.next() >> 11;
        fraction as f64 * (1.0 / ((1_u64 << 53) as f64))
    }
}

#[cfg(test)]
mod tests {
    use super::solve;

    #[test]
    fn independent_sites_choose_the_lower_cost_and_prefer_zero_on_a_tie() {
        assert_eq!(solve(&[[1.0, 0.0], [0.0, 0.0]], &[]), Some(vec![1, 0]));
    }

    #[test]
    fn distant_label_keeps_its_conventional_side_when_neighbors_rearrange() {
        let pairs = [(0, 1, [[0.7, 1.0], [0.0, 0.7]])];
        assert_eq!(solve(&[[0.0; 2]; 3], &pairs), Some(vec![1, 0, 0]));
    }

    #[test]
    fn hard_constraints_admit_only_the_legal_combination() {
        let infinity = f64::INFINITY;
        let pairs = [(0, 1, [[infinity, infinity], [infinity, 0.0]])];
        assert_eq!(solve(&[[0.0, 0.0], [0.0, 0.0]], &pairs), Some(vec![1, 1]));
    }

    #[test]
    fn contradictory_hard_constraints_return_none() {
        assert_eq!(solve(&[[f64::INFINITY, f64::INFINITY]], &[]), None);
    }

    #[test]
    fn three_coupled_sites_agree_with_exhaustive_feasibility() {
        // Each pair has four potentially forbidden orientations. Cover every
        // combination on a triangle, including cycles with no legal assignment.
        let costs = [[0.0; 2]; 3];
        for mask in 0_u16..4096 {
            let mut bits = mask;
            let pairs = [(0, 1), (1, 2), (2, 0)].map(|(a, b)| {
                let mut matrix = [[0.0; 2]; 2];
                for entry in matrix.iter_mut().flatten() {
                    if bits & 1 != 0 {
                        *entry = f64::INFINITY;
                    }
                    bits >>= 1;
                }
                (a, b, matrix)
            });
            let possible = (0..8).any(|n| {
                let state = [n & 1, (n >> 1) & 1, n >> 2];
                super::hard_constraints_hold(&state, &costs, &pairs)
            });
            let result = solve(&costs, &pairs);
            assert_eq!(result.is_some(), possible, "forbidden combinations {mask}");
            if let Some(state) = result {
                assert!(super::hard_constraints_hold(&state, &costs, &pairs));
            }
        }
    }

    #[test]
    fn annealing_escapes_a_two_flip_local_trap_reproducibly() {
        let pairs = [(0, 1, [[0.0, 0.35], [0.35, 0.0]])];
        let costs = [[0.1, 0.0], [0.1, 0.0]];
        assert_eq!(solve(&costs, &pairs), Some(vec![1, 1]));
        assert_eq!(solve(&costs, &pairs), Some(vec![1, 1]));
    }
}
