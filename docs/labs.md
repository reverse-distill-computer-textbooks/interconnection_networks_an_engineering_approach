# Interconnect labs

These dependency-free examples model topologies and logical rounds, not real traffic. Run commands from the repository root.

## Dimension-ordered mesh routing

[Python source](../examples/mesh.py) · [Rust source](../examples/mesh.rs)

A router in a rectangular mesh first moves horizontally until its column matches the destination, then vertically until its row matches. For example, going from $(4,1)$ to $(1,3)$ takes three west and two north links, five hops. The rule works with constant routing state because the current position and target determine the next hop; it cannot detour around a failed link or prefer a less busy path.

The lab compares routes with independent breadth-first search over orthogonal grid edges. It checks all ordered endpoint pairs for widths and heights 1–5, including one-cell networks and zero-hop routes. Every hop must be adjacent and in bounds; no X step may follow a Y step. This is a path and ordering check, not a proof of deadlock freedom for a particular router: the model omits buffers, credit and ejection dependencies, and arbitration.

```sh
python3 examples/mesh.py
rustc --edition=2021 -D warnings examples/mesh.rs -o /tmp/duato-mesh
/tmp/duato-mesh
```

```text
mesh fixtures=3025 example_hops=5
```

## Hypercube all-reduce

[Python source](../examples/collective.py) · [Rust source](../examples/collective.rs)

With $2^k$ participants, rank $i$ exchanges a partial sum with rank $i$ XOR $2^j$ in round $j$. Each side reads the previous round's state before any update; an in-place sequential update would double-count. After round $j$, each rank has the sum of the aligned block of $2^{j+1}$ original inputs containing it. For inputs 3, −1, 8, and 2, the first round gives 2, 2, 10, 10; the second gives 12 at every rank.

Tests compare every round and rank with a direct contiguous-block sum for 41 bounded input patterns at each size from 1 to 32 (powers of two). Empty and non-power-of-two groups are rejected. The one-rank case has no rounds and retains its input. Logical rounds are not latency estimates: there is no contention, propagation, or synchronization cost in the model, and the examples use exact small integers (the Rust program is not a general overflow-safe sum library).

```sh
python3 examples/collective.py
rustc --edition=2021 -D warnings examples/collective.rs -o /tmp/duato-collective
/tmp/duato-collective
```

```text
collective fixtures=246 phases=615 example_total=12
```
