# Current implementation state

## RC2 — 2026-12-17

PR #6, codex/m5-rc. RC1 baseline 6d1cc47. All packages built from ec16c33 with the rapid-drag fix. Subsequent 0a9cc08 changes only tests and store captures. Rust 1.100.1, dx 0.7.10, Firefox 162.0.1. PASS commands exited 0.

- PASS — cargo fmt --all -- --check, cargo clippy --workspace --all-targets --locked --offline --features guesser-app/desktop -- -D warnings, cargo test --workspace --locked --offline --features guesser-app/desktop,guesser-app/dev-fixtures (33).
- PASS — README dx web build with web,dev-fixtures --offline and Test-WebFixture.ps1 -Classic, -Learning -Locale en-US, -Expansion -Locale it-IT and extended -Expansion -Locale fr-FR. First guide, fallback, saved override, legacy Classic key and label, five modes, setup origins, results, review, modal cancel, unchanged game DOM after zoom and feedback, abandonment, simulated import/export and recovery. Native Back simulated at the JS entry. Regenerated store screens with tools/store-screens.py.
- PASS — Build-Windows.ps1 and Build-Android.ps1. Sandbox failures accessing NDK, wasm-bindgen and loopback resolved with host reruns. APK v2 certificate matches RC1. aapt and bundletool manifest show code 3, min 24, target 36. ARM64 only. zipalign -c -P 16 4, bundletool validate and dump config (PAGE_ALIGNMENT_16K), jarsigner -verify (unsigned). llvm-readelf -lW shows four 0x4000 LOADs per identical libmain.so. Verified setGameBack in both DEX sets and RC2 strings and rapid-drag guard in all three packages.
- NOT RUN — RC2 native interaction, Android locale and gesture delivery, 16 KB hardware, Play installation and signing. [Acceptance](handoff.md).

SHA-256

~~~text
APK 390BA53F3EBFF7674E161F9E0FEE08790AE5F6C3ADF0414E465463C9D75DF67B
AAB 2EDEA80818B8E64E05E641F2D0059812F941FB407E789908D1DBE53BA4E9B437
ZIP 87AD4AEEB065BBD3AB52DF489EAAB0B09BDA0289ABFA437B2536F70C583086DF
EXE 944AE92751440C414E7E7B629777225B0812050049ACDA16659539B5BE357C87
~~~

## M5 — 2026-12-17

Branch codex/m5-rc based on 75031ea (PR #5 on #4). Source through 328108e. Rust 1.100.1, dx 0.7.10, Firefox 162.0.1, WebView2 159.0.4402.55 installed. No geographic regeneration. [Build workflow](../release.md). PASS commands exited 0.

- PASS — cargo fmt --all -- --check, cargo clippy --workspace --all-targets --locked --offline --features guesser-app/desktop -- -D warnings, cargo test --workspace --locked --offline --features guesser-app/desktop,guesser-app/dev-fixtures (33 tests).
- PASS — README web build with web,dev-fixtures --offline and Classic, Expansion, Learning. Five modes, IT/EN, legacy ledger, keyboard, touch, pinch, tutorial, about, Blob round trip with simulated picker, rejection, confirmation and recovery. Learning checked same-origin resources. Inspected portrait and landscape screens. Early timeout and missing recovery control superseded by passing reruns.
- PASS — Build-Windows.ps1 and ZIP. Confirmed all seven ICO payloads inside PE and product version. dx defaults to its own icon and conflicts with a second resource, so the ZIP uses Cargo and the Windows SDK.
- PASS — optimized dx ARM64 APK and Gradle bundleRelease with AGP 8.9.2, Gradle 9.1.0, JDK 17, NDK 27.0.12077973. Code 2, min 24, compile/target 36. APK signer v2 matches M4. Build Tools 36.0.0 zipalign -c -P 16 -v 4 passed. Both extracted libmain.so files have four LOADs with alignment 0x4000. bundletool 1.18.3 validate exited 0 and dump config reports PAGE_ALIGNMENT_16K. Inspected merged manifest and launcher resources. jarsigner confirms unsigned AAB. Initial Gradle hook compilation failure resolved. Generated template warns about extractNativeLibs, BuildConfig default and WebView database API.
- Android packages precede the final change restoring drag suppression for click detail above one. Windows and Firefox include it. No second APK built. Android artifact staging was done manually before adding equivalent Copy-Item steps to the script.
- NOT RUN — interactive Windows, Android runtime, 16 KB hardware, actual native pickers, packet capture, Play signing and installation. [Checklist](handoff.md).

SHA-256 for local artifacts

~~~text
EXE E92701B8B1C1FCC4897076F7F5247E33283385D4B0BE1A0AE0CBFA2A241BD899
ZIP 5702EC3FC9A210579FCCBFE99ECC760CD58819DAC748054A713DCA206C2D59E6
APK DC615932D4C23944562EA53089066A6F850C5A0FEDD64F8B875C67CB67F08A92
AAB 377653A83A98A737322AE74DBD084A637E7B42240056541F91F008D420C6C681
~~~

## M4 playtest — 2026-12-17

Branch `codex/m4-study` on M3 `cddd290`, app code `b08b9f0`, final Firefox checks `200d206`. Rust 1.100.1, Dioxus 0.7.10 and Firefox 162.0.1. Assets unchanged. Commands exited 0 except where noted.

- PASS — `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked --offline --features guesser-app/desktop -- -D warnings`, `cargo test --workspace --locked --offline --features guesser-app/desktop,guesser-app/dev-fixtures` (32 tests).
- PASS — `dx build -p guesser-app --platform web --no-default-features --features web,dev-fixtures --locked --offline`. [README](../../README.md) Firefox checks `-Classic`, `-Expansion`, `-Learning` using local geckodriver. Verified mouse, keyboard, touch, pinch, wheel, drag, reset, records, review, unlock notice, both languages across reload, schema 1 import, inert Study, search, labels, area setup, mastery and goal filters. Inspected screenshots at 390 × 844, 844 × 390 and 1440 × 900. Fixed double application of the SVG viewport transform and verified zoomed label anchors against path interiors.
- PASS — `dx build -p guesser-app --platform desktop --no-default-features --features desktop --locked --offline`. EXE SHA-256 `39112e10fb8c352a6a358f31abae9fb00ccc32e11aa171f616d7b5be8c7f7046`.
- PASS — one [optimized ARM64 build](android-apk-size-audit.md#experiment) with fresh Gradle output. Dioxus logged success in 56.78 s. Wrapper exit unavailable. `apksigner verify --verbose --print-certs` and `aapt dump badging` on M3 and M4 confirmed identical certificate, signature v2, package ID, version code 1, min API 24, target API 35 and ARM64 only. APK 15,200,596 bytes, SHA-256 `89f4be7935c55f206af80a49d1e2f8bbca92f0b0d442a1d00fd5d7c5eca03946`.
- NOT RUN — native Windows interaction, Android installation or update, hardware performance, software keyboard, system insets and audible output. See [handoff](handoff.md).

## M3 playtest — 2026-12-17

Branch `feat/m3-player-experience` from `0564d13`, code `2b01f13`. Rust 1.100.1, Dioxus 0.7.10, Firefox 162.0.1. Assets unchanged. Commands below exited 0 unless marked otherwise. See [handoff](handoff.md) for paths.

| Status | Local evidence |
| --- | --- |
| PASS | `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked --offline --features guesser-app/desktop -- -D warnings` and `cargo test --locked --offline -p guesser-core -p guesser-app --features guesser-app/desktop,guesser-app/dev-fixtures` (22 tests). |
| PASS | `dx build -p guesser-app --platform web --no-default-features --features web,dev-fixtures --locked --offline`. Both [README](../../README.md) Firefox checks `-Classic` and `-Expansion` passed. Desktop 1440 × 900, portrait 390 × 844 and landscape 844 × 390. Mouse, keyboard, touch, wheel, drag, pinch, reset, scope framing, all four modes, oscillator start, feedback stability, review, profile and settings across iframe recreation, confirmed reset. Inspected three portrait screenshots. |
| PASS | `dx build -p guesser-app --platform desktop --no-default-features --features desktop --locked --offline`. EXE SHA-256 `ddc66ac493de429248dbed8346c76f96340a1c1a15c14fcd00f80ff13e171875`. |
| PASS | [Optimized workflow](android-apk-size-audit.md#experiment) with fresh Gradle build output. One `dx build -p guesser-app --platform android --no-default-features --features mobile --locked --offline --target aarch64-linux-android --release`. Release emitted an unused map_key warning. `apksigner verify --verbose` passed v2. APK SHA-256 `c5c2ce8f676e04395a331dad2ca892e21a25d9280e56f5082af8d1168d819009`. |
| NOT RUN | Native Windows runtime, physical Android, audible output, native storage and background timing. No emulator attempt. |

Earlier failed checks were superseded by the runs above. Clippy flagged an unnecessary mutable binding. Firefox initially used stale output and later hit the sticky setup footer. The final check uses the offline build and centers offscreen choices before clicking them.

## Previous historical geography iteration

The owner approved an indicative municipal aggregation for historical gameplay on 2026-12-16. Storica and Subregioni now ship in ordinary builds with a shared versioned classification of all 377 municipalities into 42 subregions. Classic and Borders use the same embedded ISTAT municipal atlas and adjacency graph. See the [milestone](../roadmap/active-milestone.md), [handoff](handoff.md) and [geography specification](../specifications/historical-geography.md).

Local evidence on `codex/gameplay-expansion`, starting from `9ff1b97`. Rust 1.100.1, Dioxus 0.7.10, Node 26.13.0, Mapshaper 0.8.23 and Firefox 162.0.1.

| Status | Command | Result |
| --- | --- | --- |
| PASS | `pwsh -NoProfile -File tools/Import-Historical.ps1 -Output .local/geography/historical-reproduced.json` | Exit 0. 42 subregions, 377 unique primary memberships, 227 polygon components. SHA-256 of the regenerated asset matches the checked-in asset. |
| PASS | `cargo test --locked -p guesser-core -p geo-import` and `cargo test --locked -p guesser-app --features desktop,dev-fixtures` | Exit 0. 22 core/importer tests and 2 app tests, including source/runtime IDs, coverage and bounds. |
| PASS | `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets --locked --features guesser-app/desktop -- -D warnings` | Exit 0. |
| PASS | `dx build -p guesser-app --platform desktop --no-default-features --features desktop --locked` | Exit 0. Windows playtest bundle copied to `.local/playtest/historical/windows/`. |
| PASS | `dx build -p guesser-app --platform web --no-default-features --features web --locked` and `tools/Test-WebFixture.ps1 -Expansion` | Exit 0 for each. Firefox headless exercised ordinary navigation, Classic and Borders desktop clicks, Historical scope and touch selection, and Subregions touch selection and feedback at 390 × 844. |
| PASS | `dx build -p guesser-app --platform android --no-default-features --features mobile --locked --target aarch64-linux-android` | Exit 0 on `efb9880`, Rust 1.100.1 and Dioxus 0.7.10. `apksigner verify --verbose` and `aapt dump badging` passed. Signature v2, ABI arm64-v8a only, min API 24, target API 35. APK SHA-256 `89e22845a1b9d3b96e274a114d99b81f2e03ed673a04a1dd4667d9df0900381e`. |
| NOT RUN | Native Windows and physical Android playtests | Owner playtests pending. |

The optimized ARM64 playtest APK is 14.91 MB and uses the same debug signer and package ID as the first APK. The [APK size audit](android-apk-size-audit.md) records the release-profile build, packaging overhead, measurements and SHA-256.

The Windows executable SHA-256 is `fc8ea6bed375ea2c5cf3c4a4ac624b153819618a873de64f4a88a65a114e346d`. The earlier map-selection and typed-name evidence is archived in the [expansion verification](gameplay-expansion-verification.md), [M2 verification](m2-verification.md) and [M1 verification](m1-verification.md).

## Windows host evidence

Recorded on 2026-12-14 for the initial M0 baseline on Windows x64, PowerShell 7.7.0. Git 2.56.0.windows.4, WinGet 1.30.320, Rustup 1.29.3, Rust/Cargo 1.100.1, rustfmt 1.11.0, Clippy 0.1.100, Dioxus and CLI 0.7.10 (CLI revision 57d6794), WebView2 158.0.4370.61, GitHub CLI 2.106.1 and Temurin JDK 17.0.21.1+2 were observed. Rustup also detected a pre-existing MSVC nightly and retained it. The 1.100.1 MSVC host, wasm and four Android standard-library targets are installed. A separate GNU toolchain 1.100.1 was installed for supplemental tests.

| Status | Command | Exit and result |
| --- | --- | --- |
| PASS | `cargo fmt --all -- --check` | 0 |
| PASS | `cargo check -p guesser-core --locked` | 0, MSVC metadata and type check |
| FAIL | `cargo test -p guesser-core --locked` | 101, MSVC `link.exe` missing |
| FAIL | Same core test with `CARGO_ENCODED_RUSTFLAGS=-Clinker=rust-lld.exe` | 101, the Rust-bundled linker started but could not find `kernel32.lib`, `ntdll.lib` and other Windows SDK import libraries |
| PASS | `cargo +1.100.1-x86_64-pc-windows-gnu test -p guesser-core --locked` | 0, two unit tests passed |
| FAIL | `cargo clippy --workspace --all-targets --locked --features guesser-app/desktop -- -D warnings` | 101, MSVC `link.exe` missing |
| PASS | `cargo clippy --workspace --all-targets --target wasm32-unknown-unknown --locked --features guesser-app/web -- -D warnings` with the GNU host | 0 |
| FAIL | `dx build -p guesser-app --platform desktop --no-default-features --features desktop --locked` | 1, MSVC `link.exe` missing |
| PASS | `cargo build -p guesser-app --no-default-features --features desktop --locked` with `RUSTUP_TOOLCHAIN=1.100.1-x86_64-pc-windows-gnu` and `CARGO_TARGET_DIR=.local/gnu-target` | 0, directly linked a Windows debug executable. `objdump -f` confirmed PE x86-64. |
| FAIL | `dx build -p guesser-app --platform web --no-default-features --features web --locked` | 1 with MSVC host, `link.exe` missing |
| PASS | Same web build with `RUSTUP_TOOLCHAIN=1.100.1-x86_64-pc-windows-gnu` and `CARGO_TARGET_DIR=.local/gnu-target` | 0, generated HTML, JavaScript and Wasm |
| PASS | `pwsh -NoProfile -File tools/Test-WebFixture.ps1 -WebRoot .local/gnu-target/dx/guesser-app/debug/web/public -GeckoDriver .local/geckodriver/geckodriver.exe -WebPort 18777 -DriverPort 18778` | 0, Firefox 162.0 and geckodriver 0.37.1 confirmed the visible SVG and submitted character count of 3 |
| FAIL | `dx build -p guesser-app --platform android --no-default-features --features mobile --locked` | 1, Android SDK/NDK missing |
| PASS | `dx doctor` | 0; Rust and targets detected. SDK, NDK, ADB and emulator reported missing. |
| BLOCKED | `adb version`, `adb devices -l`, Android device check | Platform Tools, APK and emulator unavailable |
| NOT RUN | Desktop visual playtest | Owner session pending |
| PASS | `gh auth status` and `gh api user --jq .login` | 0, authenticated as `gabrielezed` |
| PASS | `gh repo create gabrielezed/SardiniaGuesser --public --source=. --remote=origin`, `git push -u origin main` | 0. Public visibility and default branch `main` verified. First remote head matched local revision `a2a8324491979bc02c8b9c5577cdb363f56e8591`. |
| PASS | `gh run watch 49259642819 --repo gabrielezed/SardiniaGuesser --interval 20 --exit-status` | 0. Hosted Windows static/core, desktop build and web build jobs passed on the first pushed revision. Hosted builds ran without an app playtest. |

[Public repository](https://github.com/gabrielezed/SardiniaGuesser) · [First CI run](https://github.com/gabrielezed/SardiniaGuesser/actions/runs/49259642819)

## Local MSVC verification after Build Tools setup

On 2026-12-14, the owner completed Visual Studio Build Tools 2022 17.14.46 setup. `vswhere` confirmed a complete installation with MSVC linker 14.44.35230.0 and Windows SDK 10.0.26100.0. Checks ran against revision `a4c35e5`.

| Status | Command | Exit and result |
| --- | --- | --- |
| PASS | `cargo fmt --all -- --check` | 0 |
| PASS | `cargo test -p guesser-core --locked` | 0, two unit tests linked and passed under MSVC |
| PASS | `cargo clippy --workspace --all-targets --locked --features guesser-app/desktop -- -D warnings` | 0 |
| PASS | `dx build -p guesser-app --platform desktop --no-default-features --features desktop --locked` | 0, PE x86-64 executable confirmed by `objdump -f` |
| PASS | `dx build -p guesser-app --platform web --no-default-features --features web --locked` | 0, MSVC host |
| PASS | `pwsh -NoProfile -File tools/Test-WebFixture.ps1 -WebRoot target/dx/guesser-app/debug/web/public -GeckoDriver .local/geckodriver/geckodriver.exe -WebPort 18779 -DriverPort 18780` | 0 on retry, Firefox verified the SVG and count of 3. The first attempt timed out with the other builds still running. |

- `target/dx/guesser-app/debug/windows/app/guesser-app.exe` — SHA-256 `c95a466303168397867bc543de477a4e0999e5a4a3316122ed53cecb0bf7df8c`
- `target/dx/guesser-app/debug/web/public/wasm/guesser-app_bg.wasm` — SHA-256 `6221e514388de16454f405ccb5ef0c893c671f2858aead99c7e3f39ff8503ed6`

## Local artifacts

The local Android build on revision `8811348` used API 35, Build Tools 34.0.0, NDK 27.0.12077973, Gradle 9.1.0 and Temurin JDK 17.0.21.1+2. ADB 37.0.3 listed no devices. A dedicated emulator session was blocked by the acceleration check.

| Status | Command | Exit and result |
| --- | --- | --- |
| PASS | `dx build -p guesser-app --platform android --no-default-features --features mobile --locked --target x86_64-linux-android` | 0, assembled the debug APK. Gradle generated the local Android Debug keystore with owner approval. |
| PASS | `apksigner verify --verbose --print-certs app-debug.apk` and `aapt dump badging app-debug.apk` | 0, APK Signature Scheme v2 verified, package `io.github.gabrielezed.sardiniaguesser`, x86-64 ABI, min API 24 and target API 35. |
| BLOCKED | `emulator -accel-check` | Emulator reports acceleration status 6 and an unavailable hypervisor driver. Android runtime and keyboard checks remain pending. |

The APK at `target/dx/guesser-app/debug/android/app/app/build/outputs/apk/debug/app-debug.apk` has SHA-256 `3897a584bfdd76ea98554c51a0a758d0c68b10b01943941897a1dde4dc4ac348`.

In `.local/gnu-target/dx/guesser-app/debug/web/public/`, `index.html` has SHA-256 `f4e8bc31e3ee7447cbe0fc72c6be6c1eb2f8fac50572b49dd4cbd062709ff693` and `wasm/guesser-app_bg.wasm` has SHA-256 `fb082a56b5303ea3354b0797cd4295b8dc1329dd0b06137a8b3a0188095c4fa2`. Build and smoke logs are in `.local/`.

The supplemental GNU desktop executable at `.local/gnu-target/debug/guesser-app.exe` has SHA-256 `4c44efcfebb800599846f8754a37d2e036b4abf65c5f2c064fd93adaf949ba10`. Desktop runtime remains untested.
