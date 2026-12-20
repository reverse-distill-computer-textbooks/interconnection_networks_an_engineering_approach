# How to reason about an interconnect

These notes follow the Morgan Kaufmann revised printing of Duato, Yalamanchili, and Ni (©2003). The [edition record](references.md) explains the numbered headings and print page markers. The original IEEE printing is distinct.

![Layers of interconnect reasoning](../figures/layers.svg)

## Start with three separate questions

**Placement:** Which endpoints actually communicate, and what physical cuts must carry that traffic? A mesh is cheap to lay out, but a workload can put almost all demand across a handful of links.

**Routing:** Which walks are allowed? Two equal-length paths are not interchangeable if only one leaves an escape route or breaks a cycle of resource dependencies.

**Flow control:** When may a packet advance? Buffers, credits, and arbitration determine waiting and fairness, even when the graph and paths are unchanged.

A useful diagnosis works backward from the workload. If near-zero-load latency is high, count the pipeline stages and physical hops. If throughput collapses only under synchronized bursts, check concentration, arbitration, and injection limits. If valid requests never retire, distinguish resource deadlock, routing livelock, and starvation before changing the design.

## Reading route

Begin with [topology](01.md), [switching](02.md), and [progress guarantees](03.md). Then compare [routing](04.md), [collectives](05.md), and [fault recovery](06.md). Bring the model down to [hardware](07.md), [software](08.md), and [benchmarking](09.md). Close with [formal terminology](app-a.md), [vocabulary](app-b.md), and the [paired Python/Rust labs](labs.md).
