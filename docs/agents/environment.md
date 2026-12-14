# Windows development environment

The M0 host is Windows x64. See [current state](current-state.md) for verified versions and missing components.

## Prerequisites

- Git for Windows and GitHub CLI (`gh`); use existing installs or official WinGet packages.
- Rust via rustup (Cargo and rustc are included); stable MSVC toolchain, rustfmt and clippy. Pin the verified stable release in `rust-toolchain.toml`. Preserve unrelated installed toolchains and existing default settings where possible.
- Visual Studio C++ Build Tools, MSVC and Windows SDK (Desktop development with C++ workload); reuse an existing compatible installation. Verify by compiling and linking Rust, not by checking a folder alone.
- Microsoft Edge WebView2 Runtime for Windows desktop.
- Dioxus CLI `dx`, matching the stable Dioxus 0.7 release chosen at bootstrap. Prefer official prebuilt binaries or `cargo-binstall` from trusted sources; source installation via `cargo install dioxus-cli --version <verified-version> --locked` is a fallback. Verify availability and version rather than assuming exact patch alignment exists.
- WebAssembly Rust target `wasm32-unknown-unknown`.
- Android Studio (or official command-line SDK tooling if sufficient), a Gradle-compatible JDK (prefer Studio's bundled JBR if compatible), SDK platform/build tools, platform-tools/ADB, command-line tools, side-by-side NDK and CMake compatible with the generated Dioxus project. Emulator and matching system image are optional unless needed for runtime acceptance.

## Installation approach

Use `Get-Command`, `winget list`, `rustup show`, and actual version checks before installing. Resolve WinGet IDs through `winget search` and `winget show` before executing. `Git.Git` and `GitHub.cli` are common package IDs. Use official Rust installation instructions. Do not download Cargo separately. If an installer needs elevation or a license decision, report the exact step and obtain owner action. Do not disable security features.

After installing, refresh process PATH without overwriting existing entries; reopen a terminal only if necessary. Use `rustup toolchain install <verified-stable>`, `rustup component add --toolchain <verified-toolchain> rustfmt clippy` and `rustup target add --toolchain <verified-toolchain> wasm32-unknown-unknown aarch64-linux-android x86_64-linux-android`. Add `armv7-linux-androideabi` / `i686-linux-android` if the pinned Android bundle requires them. Use the same toolchain for checks and CI.

On the bootstrap host, the verified Microsoft Build Tools 2022 bootstrapper is in `.local/vs_BuildTools.exe`. Run the following in elevated PowerShell after reviewing the Microsoft terms. The installer will report if a restart is required.

```powershell
Start-Process .\.local\vs_BuildTools.exe -ArgumentList '--wait --passive --norestart --add Microsoft.VisualStudio.Workload.VCTools --add Microsoft.VisualStudio.Component.VC.Tools.x86.x64 --add Microsoft.VisualStudio.Component.Windows11SDK.26100' -Wait -PassThru
& "${env:ProgramFiles(x86)}/Microsoft Visual Studio/Installer/vswhere.exe" -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationVersion
```

For Android, inspect the installed SDK and the pinned Dioxus template/Gradle configuration. Install compatible concrete SDK, build-tools, NDK and CMake versions; do not blindly use the latest or a stale tutorial version. Set user and process `JAVA_HOME`, `ANDROID_HOME`, and `NDK_HOME` to verified paths. Add platform-tools, emulator (when installed) and command-line tools bin to PATH without destroying entries. Keep deprecated `ANDROID_SDK_ROOT` consistent if already present; only add aliases such as `ANDROID_NDK_HOME` if required. Do not commit paths or `local.properties`. Use official SDK manager/CLI and request owner acceptance of any outstanding licenses.

## Diagnostics

```powershell
 git --version
 gh --version
 gh auth status
 rustup show
 rustc -Vv
 cargo -V
 cargo fmt --version
 cargo clippy --version
 dx --version
 dx doctor
 java -version
 adb version
 adb devices -l
```

Validate linker, WebView2 presence, target list and SDK package versions independently. Use `dx build --help`, `dx serve --help` and `dx bundle --help` to determine the exact pinned CLI commands. Typical Dioxus 0.7 builds use `dx build --platform desktop`, `dx build --platform web` and `dx build --platform android`; select the app crate explicitly where necessary. Android build and APK packaging are different checks; find the actual generated APK and hash it rather than guessing the path.

## Official references

- Rust: https://rust-lang.org/install
- Windows MSVC: https://rust-lang.github.io/rustup/installation/windows-msvc.html
- Dioxus setup: https://dioxuslabs.com/learn/0.7/getting_started/
- Dioxus mobile: https://dioxuslabs.com/learn/0.7/guides/platforms/mobile/
- Android tooling: https://developer.android.com/tools
- Android SDK manager: https://developer.android.com/tools/sdkmanager
- GitHub CLI: https://cli.github.com/manual/gh_repo_create

## M0 Android package selection

The [pinned CLI template](https://github.com/DioxusLabs/dioxus/tree/v0.7.10/packages/cli/assets/android/gen) uses Android Gradle Plugin 8.7.0, Gradle 9.1.0 and Java 17. This workspace sets API 35 for compilation and targeting and API 24 as the minimum. The [AGP compatibility table](https://developer.android.com/build/releases/agp-8-7-0-release-notes) specifies Build Tools 34.0.0 and defaults to NDK 27.0.12077973. The template invokes no CMake project. CMake 3.22.1 is an optional side-by-side SDK package if native tooling requests it.

Obtain Windows command-line tools from the [Android Studio download page](https://developer.android.com/studio#command-tools) after reviewing the SDK terms. Extract them so `sdkmanager.bat` is under `$env:ANDROID_HOME/cmdline-tools/latest/bin`. Set `JAVA_HOME` to a JDK 17 home and `ANDROID_HOME` to the SDK root. Run the SDK Manager license prompts yourself before installing packages.

```powershell
$sdkmanager = Join-Path $env:ANDROID_HOME 'cmdline-tools/latest/bin/sdkmanager.bat'
& $sdkmanager "--sdk_root=$env:ANDROID_HOME" --licenses
& $sdkmanager "--sdk_root=$env:ANDROID_HOME" 'platform-tools' 'platforms;android-35' 'build-tools;34.0.0' 'ndk;27.0.12077973'
& $sdkmanager "--sdk_root=$env:ANDROID_HOME" --list_installed
$env:NDK_HOME = Join-Path $env:ANDROID_HOME 'ndk/27.0.12077973'
rustup target add aarch64-linux-android x86_64-linux-android armv7-linux-androideabi i686-linux-android
& "$env:ANDROID_HOME/platform-tools/adb.exe" version
& "$env:ANDROID_HOME/platform-tools/adb.exe" devices -l
```

Verify the SDK and NDK paths before persisting them in user scope. The pinned CLI reads `NDK_HOME`. For an isolated AVD, use SDK Manager to install `emulator` and `system-images;android-35;google_apis;x86_64` after license review. Check `emulator -accel-check` before creating a dedicated AVD. Launch it with `-no-window -no-snapshot -no-audio`; use its explicit ADB serial for all runtime commands.

Android CI is pending a local APK build on this package set. The current workflow runs static and core checks and both Windows and web builds.
