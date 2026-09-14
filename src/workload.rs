use std::collections::BTreeSet;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TargetSet {
    pub indices: Vec<usize>,
    pub pattern: String,
}

pub fn index_depth(n: usize) -> usize {
    if n <= 1 {
        1
    } else {
        usize::BITS as usize - (n - 1).leading_zeros() as usize
    }
}

#[derive(Clone, Debug)]
pub struct SmallRng {
    state: u64,
}

impl SmallRng {
    pub fn new(seed: u64) -> Self {
        Self { state: seed | 1 }
    }

    pub fn next_u64(&mut self) -> u64 {
        let mut z = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        self.state = z;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    pub fn gen_range(&mut self, upper: usize) -> usize {
        (self.next_u64() as usize) % upper
    }
}

pub fn generate_targets(n: usize, t: usize, pattern: &str, seed: u64) -> TargetSet {
    assert!(t <= n, "target count must not exceed database size");
    let mut rng = SmallRng::new(seed);
    let mut set = BTreeSet::new();
    match pattern {
        "random" => {
            while set.len() < t {
                set.insert(rng.gen_range(n));
            }
        }
        "adjacent" => {
            let start = rng.gen_range(n - t + 1);
            for value in start..start + t {
                set.insert(value);
            }
        }
        "clustered" | "four_clusters" => {
            let clusters = t.min(4);
            let centers: Vec<usize> = (0..clusters).map(|_| rng.gen_range(n)).collect();
            let mut radius = 0usize;
            while set.len() < t {
                for center in &centers {
                    if set.len() == t {
                        break;
                    }
                    let left = center.saturating_sub(radius);
                    set.insert(left);
                    if set.len() == t {
                        break;
                    }
                    let right = (*center + radius).min(n - 1);
                    set.insert(right);
                }
                radius += 1;
            }
        }
        other => panic!("unknown target pattern: {other}"),
    }
    TargetSet {
        indices: set.into_iter().take(t).collect(),
        pattern: pattern.to_string(),
    }
}

pub fn prefix_share_rate(indices: &[usize], n: usize) -> f64 {
    if indices.is_empty() {
        return 0.0;
    }
    let depth = index_depth(n);
    let mut prefixes = BTreeSet::new();
    for &idx in indices {
        for level in 1..=depth {
            prefixes.insert((level, idx >> (depth - level)));
        }
    }
    1.0 - (prefixes.len() as f64 / (indices.len() * depth) as f64)
}

pub fn boundary_slots(indices: &[usize], n: usize, w: usize) -> usize {
    if indices.is_empty() {
        return w + 1;
    }
    let depth = index_depth(n);
    let mut active_by_level: Vec<BTreeSet<usize>> = vec![BTreeSet::new(); depth + 1];
    for &idx in indices {
        for level in 0..=depth {
            let prefix = if level == 0 { 0 } else { idx >> (depth - level) };
            active_by_level[level].insert(prefix);
        }
    }
    let mut boundaries = 0usize;
    for level in 0..depth {
        for &prefix in &active_by_level[level] {
            let left = prefix << 1;
            let right = left | 1;
            let left_active = active_by_level[level + 1].contains(&left);
            let right_active = active_by_level[level + 1].contains(&right);
            if left_active != right_active {
                boundaries += 1;
            }
        }
    }
    boundaries.max(w + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adjacent_has_more_prefix_sharing_than_random() {
        let random = generate_targets(4096, 64, "random", 1);
        let adjacent = generate_targets(4096, 64, "adjacent", 1);
        assert!(prefix_share_rate(&adjacent.indices, 4096) > prefix_share_rate(&random.indices, 4096));
    }
}
