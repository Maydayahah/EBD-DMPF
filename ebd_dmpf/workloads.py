from __future__ import annotations

import math
import random
from dataclasses import dataclass
from typing import Iterable


@dataclass(frozen=True)
class TargetSet:
    indices: tuple[int, ...]
    pattern: str

    @property
    def size(self) -> int:
        return len(self.indices)


def index_depth(n: int) -> int:
    if n <= 1:
        return 1
    return math.ceil(math.log2(n))


def generate_targets(n: int, t: int, pattern: str, seed: int = 0) -> TargetSet:
    rng = random.Random(seed)
    if t > n:
        raise ValueError("t must be no larger than n")

    if pattern == "random":
        values = sorted(rng.sample(range(n), t))
    elif pattern == "adjacent":
        start = rng.randrange(0, n - t + 1)
        values = list(range(start, start + t))
    elif pattern in {"clustered", "four_clusters"}:
        clusters = min(4, t)
        values: set[int] = set()
        centers = [rng.randrange(n) for _ in range(clusters)]
        offset = 0
        while len(values) < t:
            center = centers[len(values) % clusters]
            candidate = min(n - 1, max(0, center + offset))
            values.add(candidate)
            offset = -offset if offset > 0 else 1 - offset
            if len(values) < t and len(values) + (n - len(values)) <= t:
                values.update(range(n))
        values = sorted(list(values))[:t]
    else:
        raise ValueError(f"unknown target pattern: {pattern}")
    return TargetSet(tuple(values), pattern)


def prefix_share_rate(indices: Iterable[int], n: int) -> float:
    values = tuple(sorted(indices))
    if not values:
        return 0.0
    depth = index_depth(n)
    active_prefixes: set[tuple[int, int]] = set()
    for idx in values:
        for level in range(1, depth + 1):
            active_prefixes.add((level, idx >> (depth - level)))
    max_prefixes = len(values) * depth
    return 1.0 - (len(active_prefixes) / max_prefixes)


def boundary_slots(indices: Iterable[int], n: int, w: int) -> int:
    values = tuple(sorted(indices))
    if not values:
        return w + 1
    depth = index_depth(n)
    active_by_level: dict[int, set[int]] = {level: set() for level in range(depth + 1)}
    for idx in values:
        for level in range(depth + 1):
            active_by_level[level].add(idx >> (depth - level) if level else 0)

    boundaries = 0
    for level in range(depth):
        for prefix in active_by_level[level]:
            left = prefix << 1
            right = left | 1
            left_active = left in active_by_level[level + 1]
            right_active = right in active_by_level[level + 1]
            if left_active != right_active:
                boundaries += 1
    return max(w + 1, boundaries)
