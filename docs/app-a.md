# Appendix A: State the deadlock model before making a claim

## A.1 Fix the assumptions
Declare resource granularity, when a packet releases a resource, which output choices are legal, and whether endpoints can drain. A proof for one set of hold/release rules does not automatically transfer to another.

## A.2 Define dependencies and progress
A directed edge can represent the ability to hold one resource while requesting another under the routing relation. Distinguish possible edges across all routes from a wait state actually reachable in one execution. An escape subnetwork also needs assumptions about transitions into its resources.

## A.3 State what the theorem establishes
Under the appropriate finite-resource hold-and-wait assumptions, strict ranks on allowed dependencies prohibit a directed wait cycle. A cycle in an overapproximation is a reason to refine the model, not automatically a reachable deadlock. Fairness and progress of endpoints are separate obligations.

## Worked example
If allowed resource transitions only increase the rank in 0, 1, 2, a dependency from 2 back to 0 is disallowed. A packet can still wait indefinitely if the final consumer never drains, so cycle exclusion is not an end-to-end delivery proof.

## Self-check
**Can a resource wait graph prove fairness by itself?** No. Fairness concerns which requests are granted across executions and needs an arbitration or scheduling argument.
