# Existing product guarantees carried forward for review

The source snapshots are Graph `26fc14c25f5aa1f7c8c622e4e8e3efb86c5db104` and Revision `559e7024951497ec4d96167f2286353cec1e152a`. This identifies behaviors to cover with new product tests and does not copy the previous test implementations.

| Contract | Coverage to retain |
| --- | --- |
| Isolation and atomicity | Scope and exact snapshot isolation, directed and undirected parallel edges, competing updates from the same base, no accepted prefix after refusal, exact cross-space dependency fence |
| Identity and replay | Deterministic bytes, exact original receipt after subsequent commits or lost response, changed intent rejection, no growth on repeated retries |
| DAG and history | Verify preexisting exact parents and acyclicity; preserve the first-parent state, explicit merge resolution, and stable results for an earlier accepted revision |
| Retention and ownership | Protect staged and visible roots, reclaim only after owner release and grace, reject stale registration and ABA, preserve evidence through re-registration and crash |
| Restart and opening | Avoid initialization on existing-open, classify missing or invalid schema, preserve committed graph and receipt together across abrupt exit and restart |
| Resource admission | Bound or cancel open, read, write, traversal and in-flight operations; preserve committed state and account for memory beyond engine buffers |
| Evidence and packaging | Signed evidence and replay/epoch controls where used by consumers; independent package tests without private paths or registries |

The engine owns physical recovery, durability and indexing. The product tests should assert observable consistency and classify failures at product boundaries.
