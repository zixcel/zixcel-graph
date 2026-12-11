# Native dependency audit findings

The Zixcel adoption probe pins the published `lbug` 0.23.1 crate and checks both source and an upstream release artifact. These results are separate from RustSec, which operates on Cargo lockfiles.

| Component | Evidence | Status |
| --- | --- | --- |
| Brotli | The v0.23.1 source declares 1.1.0. Its vendored decoder header lacks the upstream patch marker for CVE-2026-111497. The CI gate checks the exact published Cargo source resolved by Cargo. | Blocks production acceptance until a patched published dependency or equivalent verified remediation is available. |
| Mbed TLS | The v0.23.1 source declares 3.1.0. The build target compiles a selected set of crypto source files. | Map upstream advisories to the files, compile flags and supported product entry points before acceptance. |
| Remaining native components | The v0.23.1 third-party CMake manifest builds additional bundled libraries. It does not identify every upstream version or every linked system library. | Complete the platform-specific dependency and advisory inventory. |

References:

- [CVE-2026-111497](https://nvd.nist.gov/vuln/detail/CVE-2026-111497)
- [Upstream LadybugDB issue #1448](https://github.com/LadybugDB/ladybug/issues/1448)
- [Bundled decoder at LadybugDB v0.23.1](https://github.com/LadybugDB/ladybug/blob/v0.23.1/third_party/brotli/c/include/brotli/decode.h)
- [LadybugDB v0.23.1 native build inputs](https://github.com/LadybugDB/ladybug/blob/v0.23.1/third_party/CMakeLists.txt)
