# M1 verification

Local checks ran on 14 December 2026 on Windows x64, with Rust/Cargo 1.100.1, Dioxus CLI 0.7.10 (57d6794), and the workspace lockfile. The [M0 host record](current-state.md) identifies the retained MSVC, SDK, WebView2 and Android SDK stack. This evidence covers preview code at `e519f16` and tests at `385d597`.

| Status | Command | Result |
| --- | --- | --- |
| PASS | `pwsh -NoProfile -File tools/Import-Geography.ps1` | All three archive SHA-256 values matched. ISTAT codes and geometry joined exactly on all 377 municipalities. Both profiles passed topology validation. |
| PASS | `pwsh -NoProfile -File tools/Import-Geography.ps1 -Output .local/m1/reproduced.json` | Regenerated the checked-in JSON byte for byte with Node 26.13.0, npm 11.20.0 and Mapshaper 0.8.23. |
| PASS | `cargo fmt --all -- --check` | Exit 0. |
| PASS | `cargo clippy --workspace --all-targets --locked --features guesser-app/desktop -- -D warnings` | Exit 0. |
| PASS | `cargo test --locked -p guesser-core -p geo-import` | Exit 0, seven core tests and three importer tests. |
| PASS | `dx build -p guesser-app --platform desktop --no-default-features --features desktop --locked` | Exit 0, PE x86-64 confirmed by `objdump -f`. |
| PASS | `dx build -p guesser-app --platform web --no-default-features --features web --locked` | Exit 0, local web bundle emitted. |
| PASS | `dx build -p guesser-app --platform android --no-default-features --features mobile --locked --target x86_64-linux-android` | Exit 0, x86-64 only in the inspected APK. |
| PASS | Same Android build with `--target aarch64-linux-android` | Exit 0, ARM64 only in the inspected APK. |
| PASS | `aapt dump badging <apk>` and `apksigner verify --verbose --print-certs <apk>` for each APK | Exit 0. Package `io.github.gabrielezed.sardiniaguesser`, min API 24, target API 35, v2 signature, standard Android Debug certificate. |
| PASS | `pwsh -NoProfile -File tools/Test-WebFixture.ps1 -WebRoot target/dx/guesser-app/debug/web/public -GeckoDriver .local/geckodriver/geckodriver.exe -ScreenshotDirectory .local/m1/final-screenshots -ComparisonAsset .local/geography/sardinia-detailed.json -WebPort 18779 -DriverPort 18780` | Exit 0. Firefox 162.0 and geckodriver 0.37.1 verified 377 SVG paths and visible painted boundaries, Sassari grouping, Alghero selection, centering, 390×844 responsive layout, reset, loopback-only resources and the M0 character-count submission. |
| BLOCKED | `emulator -accel-check` | Exit 6, reports unavailable Android Emulator hypervisor driver. Windows configuration untouched. |
| NOT RUN | Native Android launch and keyboard; native Windows visual runtime | No attached devices in `adb devices -l`. Owner playtest pending. |

Archive digests and exact source URLs are in the [data manifest](../../data/istat-2026-sources.json). WGS 84 / UTM zone 32N was verified from the Shapefile `.prj` files. The archive comparison preserved 584 polygon components, zero interior rings and 1,062 shared-edge neighbour pairs. The importer validates holes using a synthetic polygon and checks pairwise polygon interiors for overlaps. Tests cover Cagliari, Sassari, Alghero, Nuoro, Oristano, La Maddalena, Carloforte, small Baradili and multipart Cuglieri.

## Visual evidence

Local PNGs are in `.local/m1/final-screenshots/`. `desktop-overview.png` is the actual application at 1440×915. `phone-overview.png` and `phone-centered.png` show the actual web application in a 390×844 frame. The `*-detailed.png` comparisons swap in the locally generated 5 m geometry at the same camera. The regional silhouette and boundary network are similar at overview scale. At Alghero zoom the detailed profile shows additional coastline bends and fine boundary contours. The generalized profile retains the recognizable outline of the cape, bay and inland municipality at one third of the asset size. The phone page scrolls to reveal the lower map and attribution. An early SVG using millimetres as user units produced blank paths in Firefox despite a populated DOM. Kilometre user units fixed the rendering, and the smoke test now checks the painted SVG pixels.

## Artifacts

The checked-in JSON and the exact embedded bytes in the Windows executable, web Wasm and both Android native libraries were compared locally. Only the data and documentation are tracked.

| Local path relative to the repository | SHA-256 |
| --- | --- |
| `data/runtime/sardinia-2026.json` | `9918762321058b2fddf2b94fb6ac8e8abde5d98717db2dbe6cde7749a0efd315` |
| `.local/geography/sardinia-detailed.json` | `4e08f0b27c813af916c14546b43e3e956a6a0bbc058d59a78ac1e047308acab3` |
| `target/dx/guesser-app/debug/windows/app/guesser-app.exe` | `14a99c036218b582ebbdc540bf308aaf2cd0bb385d2d417fa693cfe6de3d4ca3` |
| `target/dx/guesser-app/debug/web/public/wasm/guesser-app_bg.wasm` | `4cf5b83ce93ced664e0746a18bf2ee94d7471330f22d655c17b79e7903962e09` |
| `.local/m1/sardiniaguesser-x86_64-debug.apk` | `5845cc12507e8887080eba7556963347350758a755ece81f62cd7f3af1f0d9d4` |
| `.local/m1/sardiniaguesser-arm64-v8a-debug.apk` | `7cd96a4697988c6657d35865c3a980819e18985b43c148bd6475800fdef1824e` |

## M0 follow-up

The pre-M1 x86-64 APK was copied to `.local/m1/m0-original-x86_64.apk` with its original SHA-256 `3897a584bfdd76ea98554c51a0a758d0c68b10b01943941897a1dde4dc4ac348`. A separate APK built from `a26a568` with `--target aarch64-linux-android` is at `.local/m1/m0-arm64.apk`. `aapt dump badging` reported `arm64-v8a` and the retained M0 `x86_64` library. Package ID and v2 Android Debug signature verification passed. Its SHA-256 is `d8d15b63a42fa1e77803eb0395983b8467b1fa14858dc3a632e9838f08ca8d6b`. The current M1 APKs were built after moving the stale library outside the generated Android project for each target.

M1 reused the native MSVC Windows and web output paths. Their historical evidence remains in the M0 record. The original GNU Windows and Wasm artifacts still match the digests recorded for M0. The desktop visual and Android runtime gates remain open.
