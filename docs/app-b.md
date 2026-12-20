# Appendix B: Read the interconnect shorthand

Separate terms for the switching discipline (SAF for store-and-forward, VCT for virtual cut-through) from terms about geometry (MIN for multistage interconnection network) and interface (MPI for Message Passing Interface). A virtual channel, or VC, is a logical flow-control resource, not a separate physical link. Document overloaded abbreviations at each first use; PCS here denotes pipelined circuit switching.

## Worked example
“Two VCs on a VCT fabric” means two separately tracked logical channels at a link, not two independent wires. The physical link may still carry at most one word per cycle even with two ready VCs.

## Self-check
**Does a MIN specify that packets are stored at every stage?** No; it names a topology class, not a switching discipline.
