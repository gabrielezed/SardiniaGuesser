# SardiniaGuesser

SardiniaGuesser is a municipality memorization game about Sardinia, intended for Android and PC. The M0 feasibility fixture displays a synthetic SVG and submits text to a pure Rust character counter. See the [M0 gates](docs/roadmap/active-milestone.md) for verified results.

## Prerequisites

Use Git, Rustup, the Visual Studio 2022 C++ Build Tools with MSVC v143 and a Windows SDK, and Microsoft Edge WebView2 Runtime. The workspace pins Rust 1.100.1, rustfmt, Clippy and the wasm target. Install [Dioxus CLI 0.7.10](https://github.com/DioxusLabs/dioxus/releases/tag/v0.7.10) and put the directory containing `dx.exe` on PATH. The app uses Dioxus 0.7.10.

For the Android SDK, JDK and NDK versions and installation procedure, follow the [Windows environment guide](docs/agents/environment.md). Confirm that Gradle points to the existing owner-supplied debug keystore before running the Android build. Gradle can create a debug key when the standard keystore is missing. [Android signing documentation](https://developer.android.com/studio/publish/app-signing#debug-mode)

## Build and run

Run from the workspace root in PowerShell. Use one renderer feature per build.

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked --features guesser-app/desktop -- -D warnings
cargo test -p guesser-core --locked

dx build -p guesser-app --platform desktop --no-default-features --features desktop --locked
dx serve -p guesser-app --platform desktop --no-default-features --features desktop --locked

dx build -p guesser-app --platform web --no-default-features --features web --locked
dx serve -p guesser-app --platform web --no-default-features --features web --locked --addr 127.0.0.1 --port 8080

dx build -p guesser-app --platform android --no-default-features --features mobile --locked
```

Open the web fixture at [loopback port 8080](http://127.0.0.1:8080). For desktop and Android playtests, submit `  à b  ` and expect a trimmed character count of 3. Check keyboard navigation and SVG scaling at narrow and wide sizes.

With Firefox and [geckodriver](https://github.com/mozilla/geckodriver/releases) available, run the web smoke test against the built bundle. It starts a temporary loopback server and a headless browser session.

```powershell
pwsh -File tools/Test-WebFixture.ps1 -WebRoot target/dx/guesser-app/debug/web/public -GeckoDriver (Get-Command geckodriver).Source
```

For Android, find the generated `app-debug.apk` under `target` and use the exact emulator serial from `adb devices -l`. Once the build and APK have been verified, install and launch them on the isolated emulator.

```powershell
Get-ChildItem target -Recurse -Filter app-debug.apk | Get-FileHash -Algorithm SHA256
adb -s <emulator-serial> install <apk-path>
adb -s <emulator-serial> shell monkey -p io.github.gabrielezed.sardiniaguesser -c android.intent.category.LAUNCHER 1
```

Check portrait and landscape, focus the text field to verify the software keyboard, and submit with both the keyboard and the button. Record physical-device and emulator evidence separately.

[Project vision](PROJECT_VISION.md) · [Current state](docs/agents/current-state.md) · [Geographic data policy](data/README.md)

The source-code license is undecided.
