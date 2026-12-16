# Current implementation state

## Active map-selection iteration

The owner switched the standard game to named-target map selection after the first playtest. Classic and Borders use the embedded 2026 ISTAT atlas and existing adjacency graph. Historical and Subregions are labeled development fixtures. Historical source acquisition was outside this iteration. See the [milestone](../roadmap/active-milestone.md) and [handoff](handoff.md).

- **PASS** — formatting, Clippy on the desktop workspace crates, and 19 core and app tests locally. Windows desktop and web fixture builds completed with Rust 1.100.1 and Dioxus 0.7.10.
- **PASS** — Firefox headless verified the four modes, including mouse and simulated touch, scope framing at desktop and phone sizes, explicit progression, small and multipart paths, and the retained M0 and M1 fixtures.
- **PASS** — BlueStacks and LDPlayer were removed through their registered Windows uninstallers. Uninstall registrations are absent. Android SDK, NDK, JDK, ADB and the official emulator remain installed.
- **BLOCKED** — official Android emulator acceleration check reports status 6. Production historical data remains unavailable.
- **NOT RUN** — latest Windows native playtest, Android device checks and APK builds. The next Windows build is at `.local/playtest/map-selection/windows/guesser-app.exe`.

The earlier typed-name prototype and bootstrap checks are archived in the [expansion verification](gameplay-expansion-verification.md), [M2 verification](m2-verification.md) and [M1 verification](m1-verification.md).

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
