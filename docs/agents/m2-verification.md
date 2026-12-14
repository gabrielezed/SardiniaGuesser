# M2 verification

The application artifacts and screenshots are from source revision `0d4e150f30ac3a061961bea629fc011cadaef999`. Verification ran on Windows x64 with Rust/Cargo 1.100.1, MSVC 14.44, Dioxus CLI 0.7.10 (57d6794), Android Build Tools 34.0.0, NDK 27.0.12077973, API 35 and Temurin JDK 17.0.21.1+2. Headless checks used Firefox 162.0 and geckodriver 0.37.1.

| Result | Check | Evidence |
| --- | --- | --- |
| PASS | `cargo fmt --all -- --check` | Exit 0 |
| PASS | `cargo clippy --workspace --all-targets --locked --features guesser-app/desktop,guesser-app/dev-fixtures -- -D warnings` | Exit 0 |
| PASS | Same Clippy workspace command with `--target wasm32-unknown-unknown` and `guesser-app/web,guesser-app/dev-fixtures` | Exit 0 on retry using the alternate build volume. Initial execution failed when the original volume ran out of space. |
| PASS | `cargo test --locked -p guesser-core -p geo-import` | Exit 0. 13 core and three importer tests, including a complete 377-municipality session. |
| PASS | `cargo test --locked -p guesser-app --features desktop` | Exit 0. Camera coverage includes all 377 complete bounds and compares Classic with the M1 view cap. |
| PASS | Source SHA-256 checks and `cargo run --release --locked -p geo-import -- general .local/geography/reference.json .local/geography/general.json .local/geography/codes.json .local/m2/reproduced-atlas.json` | Exit 0. Verified all three raw archives. The prepared M1 inputs reproduced the tracked atlas byte for byte with 377 municipalities, 584 polygons and 1,062 shared-edge neighbour pairs. |
| PASS | `dx build -p guesser-app --platform desktop --no-default-features --features desktop --locked` | Exit 0. Windows GUI PE x86-64. The complete app directory was copied. The host provides WebView2 and the Microsoft VC runtime. |
| PASS | `dx build -p guesser-app --platform web --no-default-features --features web --locked` | Exit 0. Embedded atlas verified in Wasm. |
| PASS | Same web build with `web,dev-fixtures`, then `tools/Test-WebFixture.ps1` with `-Classic`, default M1 route, and `-SyntheticOnly` | All exit 0. Correct answer with Enter, keyboard progression, wrong-answer reveal, return to areas, painted geometry, no external map requests, and retained M1/M0 behavior. |
| PASS | `dx build -p guesser-app --platform android --no-default-features --features mobile --locked --target aarch64-linux-android` | Exit 0. Copied and verified ARM64 APK. |
| PASS | Same Android build with `--target x86_64-linux-android` | Exit 0. Moved the generated ARM64 library outside the project before switching targets. Copied and verified the x86-64-only APK. |
| PASS | `aapt dump badging`, `aapt dump xmltree <apk> AndroidManifest.xml`, ZIP entry inspection, `apksigner verify --verbose --print-certs` | Exit 0 for both. One intended ABI per APK, package `io.github.gabrielezed.sardiniaguesser`, label SardiniaGuesser, min API 24, target API 35, adjustResize and v2 Android Debug signature. Certificate SHA-256 `20539f801dc4443e55c3095fa056d8011ab437080c679649f6d74ec76442b531`. |
| BLOCKED | `emulator -accel-check` | Acceleration status 6. The hypervisor driver is unavailable. No system settings changed. |
| NOT RUN | Native Windows visual and physical Android playtests | Owner confirmation pending. ADB enumerated no devices. |
| BLOCKED | Historical overlap calculations and production assignments | Exact AS03_A1 vectors and layer-specific metadata missing. See the [source review](../specifications/historical-geography.md). |

Actual Firefox screenshots were reviewed after capture. In the 390 × 844 portrait and 844 × 390 landscape viewports, the target, island inset and answer field are visible and the page has no horizontal overflow. These are web viewport checks. The Android IME, system insets and physical-device rendering remain part of native acceptance.

- [Desktop 1440 × 900](evidence/m2/classic-desktop-question.png)
- [Portrait 390 × 844](evidence/m2/classic-portrait-question.png)
- [Landscape 844 × 390](evidence/m2/classic-landscape-question.png)

## Local artifacts

The ignored `.local/playtest/m2/` directory contains the complete Windows output, both APKs, five screenshots, Italian instructions and the nine-file SHA-256 manifest. The same 953,498 atlas bytes (SHA-256 `9918762321058b2fddf2b94fb6ac8e8abde5d98717db2dbe6cde7749a0efd315`) were found inside the Windows executable, web Wasm and native libraries of both APKs. The build used an alternate local target directory to preserve the preceding native build outputs and recover from local disk pressure.

| Path | SHA-256 |
| --- | --- |
| `.local/playtest/m2/windows/guesser-app.exe` | `69bc802e96eac15a5a213be315797a594afa197ad0a477214eedb4ea962441bc` |
| `.local/playtest/m2/sardiniaguesser-arm64-v8a-debug.apk` | `8ed1d42742db62ddfbc562e02aac84aadaa40d30fe7652ceff1139df0c56bb3b` |
| `.local/playtest/m2/sardiniaguesser-x86_64-debug.apk` | `2178bc1b2080f4cdabb51a5e6300080b35ccb0c9da5a09ca1af5aa24cebb0972` |
| `<target>/dx/guesser-app/debug/web/public/wasm/guesser-app_bg.wasm` | `c69c62b89b7dc8d18d7f3ca7ec1eea36c203af4a9c5563b31965258ce55c55b9` |
