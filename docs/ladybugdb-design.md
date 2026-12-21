# Zixcel Graph storage design

Zixcel Graph is one Rust crate for embedded property graphs and revision history. The database feature uses LadybugDB for persistent and in-memory databases. The revision module exposes deterministic identity and receipt types with the database feature disabled.

## Storage and publication

Own the schema and the Cypher statements used to access it. Use LadybugDB node primary keys for scoped identity, relationship tables for adjacency and native bounded recursive matches for traversal. Bind external values through prepared statements. Use typed columns for fields involved in lookup and traversal. Validate space scope, endpoint presence, property bounds and edge identity in the writer transaction. The 0.23.1 relationship UNIQUE constraint can enforce immutable edge identifiers in the native relationship table, with application validation for the non-null requirement. Point inserts perform scan-based validation. The edge representation should be accepted only after measuring the resulting batch cost.

Use one connection and one explicit write transaction for each publication. Disable multi-writes explicitly. The 0.23.1 source includes a concurrent check-then-insert race for UNIQUE enforcement and provides an explicit multiple-writers setting. Open the transaction before checking preconditions, and report a busy writer separately from a stale head. Check the receipt keyed by (space, operation ID) first. An exact replay returns the original receipt after later head changes. Reuse with a different intent is a conflict. For a new operation, check the target head and each exact source revision in that transaction, apply the batch and write the revision, parent relationships, receipt and head before committing. Application preparation runs before this transaction. External effects require application-level delivery and reconciliation.

Store the canonical current graph as native nodes and relationships. Store immutable revision deltas and DAG edges in the same database. Each revision has a first parent for replay and may have additional same-space parents recording an application-resolved merge. Accept existing, earlier parents only. Replay first-parent deltas from the nearest retained logical snapshot to reconstruct historical state. A logical snapshot bounds reconstruction work. Physical checkpoints, indexes, locking, WAL and recovery belong to LadybugDB.

Use a versioned, length-framed digest over space, operation, exact base, ordered parents, ordered source dependencies and canonical changes. The sequence is a history order and the digest is the revision identity. Store one receipt per operation and return it only after commit. When delivery is uncertain, use the same operation ID to look up the receipt. Keep signing separate from physical commits where a caller needs independently verifiable evidence.

Storage owns reachability and explicit retention registrations. Callers own authorization, data interpretation and external object custody. Keep heads, protected receipts and explicit pins as retention roots. Reclamation may remove unreachable history only within the same writer fence and within a bounded work budget. Preserve the ability to reconstruct every revision still covered by the retention contract. Never shorten the idempotency guarantee silently.

Bound changes, input/output bytes, historical reconstruction, traversal depth/results and query time. Use the engine's buffer pool, thread and database limits. Distinguish explicit creation, read-only opening, and owner read-write opening that can replay the WAL. Existing-open must validate the product schema and reject missing data rather than initialize it.

## Verification gates

- Exercise application invariants at the API boundary, including an exact replay with stale dependencies, error rollback after a partial batch, non-linear history, and recovery after process termination before and after commit.
- Build the database feature on Linux and Windows, and verify the revision feature graph without any native database dependency. Build the packaged crate from an isolated Cargo consumer.
- Resolve and record the checksummed published Cargo archive and complete Rust and native dependency inventory. Force the source build. Record bundled components and their licenses and versions, and account for native libraries resolved by the build host. Retain the existing OSS checks and require reviewed advisory results for both dependency graphs.
- Measure both products with matching workload, toolchain, runner, fixtures, release settings and durability. Record point reads and writes, multi-hop traversal, batches, transaction latency, concurrent readers and writers, peak RSS, on-disk bytes including sidecars, cold open and executable bytes. Retain raw samples and runtime metadata. Existing debug observations are historical measurements.

## Upstream version reviewed

- [Published Rust package 0.23.1](https://docs.rs/crate/lbug/0.23.1)
- [Native engine release v0.23.1](https://github.com/LadybugDB/ladybug/releases/tag/v0.23.1)
- [Relationship constraints and enforcement in v0.23.1](https://github.com/LadybugDB/ladybug/blob/v0.23.1/docs/unique_constraints.md)
- [Rust connection and prepared execution source at the release's pinned binding revision](https://github.com/LadybugDB/ladybug-rust/blob/17e2fa2a25cebcc04513c29236df968516c22638/src/connection.rs)
