# M2 expansion verification

Windows x64, Rust/Cargo 1.100.1, Dioxus CLI 0.7.10 (57d6794), Firefox 162.0.1, Mapshaper 0.8.23. The binaries were compiled from the gameplay code captured in `f56f6f5`. The branch is stacked on draft PR #2, `feat/m2-classic-mode` at `5e443a0`.

| Status | Check | Evidence |
| --- | --- | --- |
| PASS | `cargo fmt --all -- --check` | Exit 0. |
| PASS | Workspace Clippy with desktop and development fixtures, and wasm32 with web and development fixtures, each `--all-targets --locked -- -D warnings` | Exit 0 on both targets. |
| PASS | `cargo test --locked -p guesser-core -p geo-import` | Exit 0, 22 tests. Includes previous M0–M2 coverage, atlas-wide name uniqueness, shared-edge integrity and all Borders transitions. |
| PASS | `cargo test --locked -p guesser-app --features desktop,dev-fixtures` | Exit 0, administrative camera test. |
| PASS | `tools/Import-Geography.ps1` and repeat with `-Profile general -Output .local/geography/reproduced-gameplay.json` | Exit 0, both profiles retain 1,062 edges. Generalized output reproduced byte-for-byte, SHA-256 `3396ff9c80dfb76fcbfeeed6005b398ebdab786180908383cb10b768b229fe90`. |
| PASS | `tools/Test-WebFixture.ps1` with `-Expansion`, `-Classic`, default M1 route and `-SyntheticOnly` | Real state and SVG verified. Cases include touch simulation at portrait size, mouse hit testing on small Baradili and multipart La Maddalena, a rejected non-neighbour, wrong name, progress and reveal. Recovered from an intermittent geckodriver startup timeout. |
| PASS | `dx build -p guesser-app --platform desktop --no-default-features --features desktop --locked` | Exit 0, complete Windows app copied. |
| PASS | `dx build -p guesser-app --platform web --no-default-features --features web --locked`, also with `web,dev-fixtures` | Exit 0 on both builds. |
| PASS | `dx build -p guesser-app --platform android --no-default-features --features mobile --locked --target <target>` | Exit 0 for `aarch64-linux-android` and `x86_64-linux-android` in separate target trees. Debug v2 signatures, package ID, API levels and one intended ABI per APK verified. |
| PASS | `tools/Test-WebFixture.ps1 -ReviewAtlas` | Firefox displayed 35 vector features and 377 municipalities, showed Romangia intersections and marked all 12 Coros footprints. The historical comparison required matching the official 2026 spelling Codrongianos. |
| PASS | Embedded atlas bytes and local manifest | Exact atlas found in the Windows executable, production Wasm and native libraries of both APKs. Manifest hashes checked for all 13 packaged files. |
| BLOCKED | AS03_A1 and production historical modes | Exact dataset release and terms unavailable from the checked public sources. The owner closed Geoportal outreach. Candidate review uses a separate Mori vector and contextual sources. |
| BLOCKED | Android emulator | Acceleration status 6, hypervisor driver unavailable. ADB lists no physical device. |
| NOT RUN | Native Windows and physical Android playtests | Owner acceptance gates are still open. Web viewport screenshots cover 1440 × 900, 390 × 844 and 844 × 390. |

The ignored playtest bundle is `.local/playtest/gameplay-expansion/`. It contains instructions in Italian, screenshots and `manifest.json`.

| Artifact | SHA-256 |
| --- | --- |
| `windows/guesser-app.exe` | `1d6434cf6e90c2b34b38271de54aa25a665cb8e7648c7a4d70cbd644a439848a` |
| `sardiniaguesser-arm64-v8a-debug.apk` | `673f01bb5fd7867a5b3a5e410e8ea5a55106bb9995c645834ba87810b9602714` |
| `sardiniaguesser-x86_64-debug.apk` | `653336bd828a341a0dedcab0ee0171f302c0fd5278f7966cf4bc747cce8c8775` |
| Production `guesser-app_bg.wasm` | `63dc72904622a5d3fea86bf679770a3575c66468b75b89409b359782d95517b1` |
| `manifest.json` | `6a4ad2b0c0a96d078886cc67677c7a97a6f16b2067a6fcf335feb35ca7137a7e` |
