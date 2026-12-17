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

## Desktop packages

For a Windows x64 ZIP, run `cargo fetch --locked` and then `pwsh -NoProfile -File tools/Build-Windows.ps1`. The script embeds the icon and version metadata and writes the archive under `.local/playtest/m5/`.

For Linux x86_64, open [Linux AppImage](https://github.com/gabrielezed/SardiniaGuesser/actions/workflows/linux.yml) in GitHub Actions, choose **Run workflow** and select the release branch or tag. The workflow builds on Ubuntu 24.04 and launches the packaged game under Xvfb. Check the preview image in the workflow artifact before distributing the AppImage. The workflow has read-only repository permissions and never publishes a release.

To reproduce the build on Ubuntu 24.04 with Rustup, Git, curl, jq and build-essential available, install the desktop dependencies listed in [the workflow](../.github/workflows/linux.yml), then run from the repository root.

~~~bash
bash tools/build-appimage.sh
~~~

The script uses the locked desktop dependencies, embeds the game data in the executable and packages it with appimagetool and the AppImage runtime. It checks both downloads against pinned SHA-256 digests. If the upstream continuous builds change, verify the new releases before updating the digests. The AppImage uses the host's GTK 3, libxdo3 and WebKitGTK 4.1 libraries.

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
