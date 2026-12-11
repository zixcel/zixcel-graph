# Initial resource baseline

[GitHub Actions job](https://github.com/zixcel/zixcel-graph/actions/runs/48682697505/job/149637400888)

Source: `26fc14c25f5aa1f7c8c622e4e8e3efb86c5db104`, redb 4.4.0, Ubuntu 24.04 x86-64 runner.
Build: `cargo +1.97 build --locked --release --features graph,redb --example resource-budget`.
Fixture: chain-v1, four spaces, each with 1,000 nodes and 999 edges, 128-byte payloads, seed 0.
The example emits a hard-coded debug profile label. The invoked command and binary path identify the release build.

| Measurement | Observed |
| --- | ---: |
| Import | 105.309 ms |
| Read p50, 20 samples | 7.508 ms |
| Read p95, 20 samples | 7.736 ms |
| Single update | 59.305 ms |
| Reopen and read | 8.579 ms |
| Peak RSS | 33,576 KiB |
| Database | 16,781,312 bytes |
| OS write bytes for one update | 2,138,112 bytes |
| Example executable | 3,288,904 bytes |

This initial run establishes the resource fixture baseline. Comparative results require both products on the same runner with matching configuration and additional traversal, isolated startup and concurrency cases.
