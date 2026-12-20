# Interconnect self-checks

## Minimal paths and safety

**Question.** Every packet in a two-dimensional mesh uses a shortest route. Does that prove absence of resource deadlock?

**Answer.** No. Individual path length is a progress metric only when a packet can advance. Different allowed orders can make the combined channel dependency graph cyclic. Dimension order, channel class discipline, or an explicitly justified escape route addresses the shared resource condition, not the individual hop distance.

## Where the bottleneck moves

**Question.** Can doubling link width double application bandwidth?

**Answer.** Only if serialization on those links is the limiting stage and the offered demand can use the additional capacity. A serializer, single receive queue, hot endpoint, or narrow cut can dominate instead. Compare sustained accepted throughput and tail latency under a fixed workload with the old and new configuration.

## Separate liveness from fairness

**Question.** A round-robin arbiter offers each requester a turn. Does every packet have a bounded end-to-end delay?

**Answer.** Not from the arbiter alone. The bound requires progress downstream and constraints on request persistence, packet length, and which traffic shares each buffer. A local grant opportunity is not a system delivery guarantee.

## Measure collective work

**Question.** Why can a reduction sometimes send less data than distributing every source value?

**Answer.** An associative operation can combine partial aggregates in the fabric or at representatives. Results are still sensitive to operation order for some numeric types; tree shape can also change the timing and pressure on shared links.

Run the [mesh and collective labs](labs.md) before layering in occupancy, serialization, and arbitration. Their checks do not establish cycle-accurate hardware performance.
