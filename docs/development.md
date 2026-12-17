# SardiniaGuesser development

## Build

Use Git, Rustup, Visual Studio 2022 C++ Build Tools with MSVC v143 and a Windows SDK, and Microsoft Edge WebView2 Runtime. The workspace pins Rust 1.100.1, rustfmt, Clippy and the wasm target. Use [Dioxus CLI 0.7.10](https://github.com/DioxusLabs/dioxus/releases/tag/v0.7.10). See the [Windows environment guide](agents/environment.md) for SDK, NDK, JDK and debug signing setup.

Run from the workspace root in PowerShell.

~~~powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked --features guesser-app/desktop -- -D warnings
cargo test --locked -p guesser-core -p geo-import
cargo test --locked -p guesser-app --features desktop

dx build -p guesser-app --platform desktop --no-default-features --features desktop --locked
dx build -p guesser-app --platform web --no-default-features --features web --locked
~~~

Windows is the primary prototype target. Keep the complete Windows `windows/app` directory together. Build an ARM64 Android package when needed for a specific playtest, using the existing Android SDK and an isolated output directory.

## Playtest

Open the Windows executable from its bundled directory with WebView2 installed. In Administrative, select multiple areas, select the named municipality and advance after feedback. In Borders, choose administrative or historical origins and find each neighbour. Finish a short Historical game, review errors and check that records and settings survive reopening. See the [handoff](agents/handoff.md) for Android.

## Development fixtures

Serve the web build on loopback with `dx serve -p guesser-app --platform web --no-default-features --features web --locked --addr 127.0.0.1 --port 8080`. Add `dev-fixtures` to the build features to use `?dev=m1` for the atlas, `?dev=m0` for the synthetic form, `?dev=seeded` for a reproducible Administrative session, `?dev=borders` for seeded Borders, or `?dev=historical` and `?dev=subregions` for synthetic historical geography. For a native development build with the feature, set `SARDINIA_DEV=m0` or `m1` at build time, or in the Windows launch environment. The feature is omitted from the playtest binaries.

For headless checks, first build with `--features web,dev-fixtures`. Use Firefox and [geckodriver](https://github.com/mozilla/geckodriver/releases).

~~~powershell
$params = @{
    WebRoot = 'target/dx/guesser-app/debug/web/public'
    GeckoDriver = (Get-Command geckodriver).Source
}
./tools/Test-WebFixture.ps1 @params -Learning -ScreenshotDirectory .local/playtest/m5/screens
./tools/Test-WebFixture.ps1 @params -Expansion -ScreenshotDirectory .local/playtest/m5/screens
./tools/Test-WebFixture.ps1 @params -Classic -ScreenshotDirectory .local/playtest/m5/screens
./tools/Test-WebFixture.ps1 @params
./tools/Test-WebFixture.ps1 @params -SyntheticOnly
~~~
