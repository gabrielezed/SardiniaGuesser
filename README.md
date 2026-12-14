# SardiniaGuesser

SardiniaGuesser is a municipality memorization game about Sardinia for Android and PC. The current build opens a geographic preview of all 377 municipalities using the official ISTAT administrative snapshot for 1 January 2026. Choose one of eight administrative areas to highlight it, select a municipality, and use **Center municipality** or **Reset map**. The expandable M0 synthetic fixture retains the original SVG and character-count form.

The atlas is embedded in the application. Windows, Android and a locally served web build work without external map services. See the [milestone status](docs/roadmap/active-milestone.md), [geographic data and regeneration guide](data/README.md) and [verification record](docs/agents/m1-verification.md).

## Build

Use Git, Rustup, Visual Studio 2022 C++ Build Tools with MSVC v143 and a Windows SDK, and Microsoft Edge WebView2 Runtime. The workspace pins Rust 1.100.1, rustfmt, Clippy and the wasm target. Use [Dioxus CLI 0.7.10](https://github.com/DioxusLabs/dioxus/releases/tag/v0.7.10). See the [Windows environment guide](docs/agents/environment.md) for SDK, NDK, JDK and debug signing setup.

Run these commands from the workspace root in PowerShell.

~~~powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked --features guesser-app/desktop -- -D warnings
cargo test --locked -p guesser-core -p geo-import

dx build -p guesser-app --platform desktop --no-default-features --features desktop --locked
dx build -p guesser-app --platform web --no-default-features --features web --locked
dx build -p guesser-app --platform android --no-default-features --features mobile --locked --target x86_64-linux-android
dx build -p guesser-app --platform android --no-default-features --features mobile --locked --target aarch64-linux-android
~~~

Copy each APK from `target/dx/guesser-app/debug/android/app/app/build/outputs/apk/debug/app-debug.apk` after its build. If switching targets in an existing output tree, the CLI can retain the previous `libmain.so` under `target/dx/guesser-app/debug/android/app/app/src/main/jniLibs/<abi>/`. Isolate your build output trees or move the stale generated library out of `jniLibs` before rebuilding. Confirm the result with `aapt dump badging <apk>`, `apksigner verify --verbose --print-certs <apk>`, and `Get-FileHash <apk>`.

## Preview and playtest

For a web playtest, run `dx serve -p guesser-app --platform web --no-default-features --features web --locked --addr 127.0.0.1 --port 8080` and open [loopback port 8080](http://127.0.0.1:8080). The headless script uses a temporary loopback server and Firefox/geckodriver.

~~~powershell
pwsh -File tools/Test-WebFixture.ps1 -WebRoot target/dx/guesser-app/debug/web/public -GeckoDriver (Get-Command geckodriver).Source -ScreenshotDirectory .local/screenshots
~~~

Run the desktop executable at `target/dx/guesser-app/debug/windows/app/guesser-app.exe`. On an Android ARM64 device with API 24 or later, connect via USB debugging, approve the device prompt, and install the verified ARM64 APK with `adb -s <device-serial> install -r <apk>`. Open SardiniaGuesser from the launcher and try the map with networking disabled. On both platforms, select **Città metropolitana di Sassari**, choose **Alghero**, center it and reset. Try a narrow desktop window, or both portrait and landscape on Android. Open **M0 synthetic fixture**, type `  à b  `, and verify a character count of 3 after submission. On Android check that the software keyboard leaves the input and submit flow usable.

[Project vision](PROJECT_VISION.md) · [Current state](docs/agents/current-state.md) · [Geographic data license](data/README.md)

The source-code license is undecided.
