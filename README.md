# SardiniaGuesser

SardiniaGuesser is an offline geography memorization game for Windows and Android, with a web build for development and tests. The home screen offers four modes. Classic identifies municipalities from one or more administrative areas. Borders asks players to locate and name the municipalities that share a boundary with a given starting municipality. Historical and Subregions are available as synthetic development fixtures while production data is under review.

The 377 municipalities use the official ISTAT snapshot for 1 January 2026. The atlas and application assets ship locally. See the [milestone status](docs/roadmap/active-milestone.md), [geographic data and license](data/README.md), and [history research](docs/specifications/historical-geography.md).

## Build

Use Git, Rustup, Visual Studio 2022 C++ Build Tools with MSVC v143 and a Windows SDK, and Microsoft Edge WebView2 Runtime. The workspace pins Rust 1.100.1, rustfmt, Clippy and the wasm target. Use [Dioxus CLI 0.7.10](https://github.com/DioxusLabs/dioxus/releases/tag/v0.7.10). See the [Windows environment guide](docs/agents/environment.md) for SDK, NDK, JDK and debug signing setup.

Run from the workspace root in PowerShell.

~~~powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked --features guesser-app/desktop -- -D warnings
cargo test --locked -p guesser-core -p geo-import
cargo test --locked -p guesser-app --features desktop

dx build -p guesser-app --platform desktop --no-default-features --features desktop --locked
dx build -p guesser-app --platform web --no-default-features --features web --locked
dx build -p guesser-app --platform android --no-default-features --features mobile --locked --target x86_64-linux-android
dx build -p guesser-app --platform android --no-default-features --features mobile --locked --target aarch64-linux-android
~~~

Copy each APK from the generated Android project's `app/build/outputs/apk/debug/app-debug.apk` after its build. If switching targets in an existing output tree, the CLI can retain the previous `libmain.so` under `app/src/main/jniLibs/<abi>/`. Isolate the Android output trees or move the stale generated library outside the project before switching targets. Confirm the result with `aapt dump badging <apk>`, `apksigner verify --verbose --print-certs <apk>`, and `Get-FileHash <apk>`. Keep the complete Windows `windows/app` directory together.

## Playtest

Look for the local playtest bundle in `.local/playtest/gameplay-expansion/`. On Windows, run the executable from its bundled directory with WebView2 installed. On Android ARM64, copy the APK to the phone and open it from Files, or use `adb -s <device-serial> install -r <apk>` with USB debugging enabled and the device connection approved. Open SardiniaGuesser and try selecting multiple areas, answering by keyboard or touch, continuing, and changing areas. Check Android portrait and landscape with the keyboard open. Test offline on both native platforms.

## Development fixtures

Serve the web build on loopback with `dx serve -p guesser-app --platform web --no-default-features --features web --locked --addr 127.0.0.1 --port 8080`. Add `dev-fixtures` to the build features to use `?dev=m1` for the atlas, `?dev=m0` for the synthetic form, `?dev=seeded` for a reproducible Classic session, `?dev=borders` for seeded Borders, or `?dev=historical` and `?dev=subregions` for synthetic historical geography. For a native development build with the feature, set `SARDINIA_DEV=m0` or `m1` at build time, or in the Windows launch environment. The feature is omitted from the playtest binaries.

For headless checks, first build with `--features web,dev-fixtures`. Use Firefox and [geckodriver](https://github.com/mozilla/geckodriver/releases).

~~~powershell
$params = @{
    WebRoot = 'target/dx/guesser-app/debug/web/public'
    GeckoDriver = (Get-Command geckodriver).Source
}
./tools/Test-WebFixture.ps1 @params -Expansion -ScreenshotDirectory .local/playtest/gameplay-expansion/screenshots
./tools/Test-WebFixture.ps1 @params -Classic -ScreenshotDirectory .local/playtest/gameplay-expansion/screenshots
./tools/Test-WebFixture.ps1 @params
./tools/Test-WebFixture.ps1 @params -SyntheticOnly
~~~

[Project vision](PROJECT_VISION.md) · [Current state](docs/agents/current-state.md) · [Geographic data license](data/README.md)

The source-code license is undecided.
