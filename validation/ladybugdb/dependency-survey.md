# Cargo dependency survey

The GitHub connection exposed 125 managed repositories. Their recursive default-branch trees contained 323 Cargo manifests and lockfiles across 81 repositories. The file reads completed without errors. The table records 28 downstream repositories with references. Lockfile-only hits represent dependencies in the resolved graph, including development or optional dependencies. Source-level migration and feature-specific acceptance are pending.

| Repository | Snapshot | Evidence | Files |
| --- | --- | --- | --- |
| coela-oss/engineering | [`6df8d964c861`](https://github.com/coela-oss/engineering/tree/6df8d964c861481b10a94ace896dd32e7a14a657) | Lockfile | `acceptance/semantic/Cargo.lock` |
| hathq/hat-accountant | [`8bae994b01ba`](https://github.com/hathq/hat-accountant/tree/8bae994b01badf1a0eb0b0cfae98b88a6f727db2) | Lockfile | `Cargo.lock` |
| hathq/hat-budget-planner | [`3a5d3af757b4`](https://github.com/hathq/hat-budget-planner/tree/3a5d3af757b475aae9f99346182cfbf942d261be) | Lockfile | `Cargo.lock` |
| hathq/hat-contract-manager | [`563a4e0d2972`](https://github.com/hathq/hat-contract-manager/tree/563a4e0d2972ef590c6402c9d57012d91c927334) | Lockfile | `Cargo.lock` |
| hathq/hat-digital-twin-coordinator | [`188b2cd135c8`](https://github.com/hathq/hat-digital-twin-coordinator/tree/188b2cd135c89fcef1dfef72306eea698a22f965) | Lockfile | `Cargo.lock` |
| hathq/hat-ecosystem-control-inspector | [`2dad334a265d`](https://github.com/hathq/hat-ecosystem-control-inspector/tree/2dad334a265d477796a1a78deaf3b5a79308bc8d) | Lockfile | `Cargo.lock` |
| hathq/hat-execution-evidence | [`f9d4eae82bfa`](https://github.com/hathq/hat-execution-evidence/tree/f9d4eae82bfa3e10ea56360b364faedeb238f2d4) | Manifest | `Cargo.lock`, `Cargo.toml` |
| hathq/hat-github-operator | [`6e3445152668`](https://github.com/hathq/hat-github-operator/tree/6e34451526686525d8ba892c56b0671d6998b887) | Lockfile | `Cargo.lock` |
| hathq/hat-japan-administrative-areas | [`fd3ef02d412c`](https://github.com/hathq/hat-japan-administrative-areas/tree/fd3ef02d412c46de8c99ffeba83a27d8f8661d03) | Lockfile | `Cargo.lock` |
| hathq/hat-japan-government-information | [`81aa7d6f880b`](https://github.com/hathq/hat-japan-government-information/tree/81aa7d6f880b35065c1d03de5507d32d42005ad4) | Lockfile | `Cargo.lock` |
| hathq/hat-local-inference-manager | [`34d7a60aa45b`](https://github.com/hathq/hat-local-inference-manager/tree/34d7a60aa45b44dcd31fba6d8948f2d41eb519fe) | Lockfile | `Cargo.lock` |
| hathq/hat-people-coordinator | [`83e3d3330933`](https://github.com/hathq/hat-people-coordinator/tree/83e3d33309332a94462110fa923aa20663ead402) | Lockfile | `Cargo.lock` |
| hathq/hat-protocol-schema-debugger | [`fd143b09e3dd`](https://github.com/hathq/hat-protocol-schema-debugger/tree/fd143b09e3ddb4fffd4a9550646fdb3d79f7b6ad) | Manifest | `Cargo.lock`, `Cargo.toml` |
| hathq/hat-software-architect | [`99d636861e8d`](https://github.com/hathq/hat-software-architect/tree/99d636861e8db68f580acbacbb3c9edc7c0f6b4c) | Lockfile | `Cargo.lock` |
| hathq/hat-source-curator | [`e4697f809bcd`](https://github.com/hathq/hat-source-curator/tree/e4697f809bcdd3ca86bf0ec70749bc8b4c8377c9) | Lockfile | `Cargo.lock` |
| hathq/hat-specifications | [`bc4876b3e311`](https://github.com/hathq/hat-specifications/tree/bc4876b3e311d640b72b5f25d42b0cb0e641f867) | Manifest | `Cargo.lock`, `Cargo.toml` |
| hathq/hat-website-operator | [`7693d063e08d`](https://github.com/hathq/hat-website-operator/tree/7693d063e08da1ca5aa7270a2e6a56c78ff4d380) | Lockfile | `Cargo.lock` |
| hathq/hatter | [`a5a56e41e920`](https://github.com/hathq/hatter/tree/a5a56e41e9208f9e25aa4f5f9f1cec06ccd35f13) | Manifest | `Cargo.lock`, `Cargo.toml`, `cli/Cargo.toml`, `digital-twin/Cargo.toml`, `hat-package-service/Cargo.toml`, `state-owner/Cargo.toml` |
| hathq/ihat-registry-site | [`7f9dc2e76eac`](https://github.com/hathq/ihat-registry-site/tree/7f9dc2e76eacd07f83f0eeee4aaba16890edfdda) | Lockfile | `tools/catalog-signer/Cargo.lock` |
| hathq/official-hats | [`c83e6c0fefa4`](https://github.com/hathq/official-hats/tree/c83e6c0fefa4edca06128dfc774b1a92dd66a2b8) | Lockfile | `Cargo.lock` |
| neo-erp/hat-nerp-operator | [`9c40c6ee1ebd`](https://github.com/neo-erp/hat-nerp-operator/tree/9c40c6ee1ebd3b7f6c37967572926562520b288f) | Lockfile | `Cargo.lock` |
| neo-erp/nerp-console | [`6b80f58b51a9`](https://github.com/neo-erp/nerp-console/tree/6b80f58b51a90698d617ebb64b6964b764a88e1f) | Manifest | `native/projection-queue/Cargo.lock`, `native/projection-queue/Cargo.toml` |
| semantic-language/sem-lang | [`cf2555c667fb`](https://github.com/semantic-language/sem-lang/tree/cf2555c667fb8ffa8e1fd87a76d8436618e3592a) | Manifest | `Cargo.lock`, `conformance/source/Cargo.lock`, `crates/sem-lang-context/Cargo.toml`, `crates/sem-lang-core/Cargo.toml`, `crates/sem-lang-memory/Cargo.toml`, `crates/sem-lang-repository/Cargo.toml`, `crates/sem-lang-runtime/Cargo.toml`, `crates/sem-lang-tooling/Cargo.toml`, `fixtures/source-consumer/Cargo.lock`, `fixtures/source-owner-composition/Cargo.lock` |
| tparty/hat-tpar-decision-reviewer | [`086a6c6c0fe2`](https://github.com/tparty/hat-tpar-decision-reviewer/tree/086a6c6c0fe254d0d87a6e4c65cfa8440ea49b63) | Lockfile | `Cargo.lock` |
| tparty/tpar | [`3427fd617bff`](https://github.com/tparty/tpar/tree/3427fd617bff19d062e140a8ca7c7ea5b020b176) | Lockfile | `Cargo.lock` |
| vpremises/reforge | [`b96289a14de9`](https://github.com/vpremises/reforge/tree/b96289a14de961682dca4b0f2160098ffe775234) | Lockfile | `Cargo.lock` |
| zixcel/devino | [`9dad68b61691`](https://github.com/zixcel/devino/tree/9dad68b61691a441fb5e74cb44d81b83fa5a86c5) | Lockfile | `Cargo.lock` |
| zixcel/zixcel-local-inference | [`5696f49ba32a`](https://github.com/zixcel/zixcel-local-inference/tree/5696f49ba32ac5f84c61725af6b2dd6d2d96b1ad) | Manifest | `Cargo.lock`, `Cargo.toml` |

## Direct source use

The scan read 623 Rust files from the directly dependent repositories and their affected workspaces. These are files containing explicit crate references. Type propagation through re-exports and callers still requires build verification.

| Repository | Files with explicit references | Principal API surface |
| --- | ---: | --- |
| hathq/hat-execution-evidence | 4 | Attestation verification and durable evidence commits |
| hathq/hat-protocol-schema-debugger | 1 | Persistent graph inspection |
| hathq/hat-specifications | 2 | Attestation and verification material |
| hathq/hatter | 80 | Graph transactions, exact dependencies, recovery, retention and receipts |
| neo-erp/nerp-console | 12 | Optional persistent graph projection and bounded graph updates |
| semantic-language/sem-lang | 13 | Commit mechanics, application-owned transactional state, retention and workspace graph |
| zixcel/zixcel-local-inference | 4 | Durable revision cache, in-memory commit processing and receipts |
