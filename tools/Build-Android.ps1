$ErrorActionPreference = 'Stop'
$env:SG_ROOT = (Resolve-Path "$PSScriptRoot/..").Path
Set-Location $env:SG_ROOT
$env:CARGO_TARGET_DIR = "$env:SG_ROOT/.local/build-gameplay-arm64"
$env:SG_PROJECT = "$env:CARGO_TARGET_DIR/dx/guesser-app/release/android/app"
$env:GRADLE_USER_HOME = "$env:SG_ROOT/.local/gradle-rc"
New-Item -ItemType Directory -Force $env:GRADLE_USER_HOME | Out-Null
Copy-Item tools/android/init.gradle $env:GRADLE_USER_HOME
$env:CARGO_PROFILE_RELEASE_STRIP = 'debuginfo'
$env:CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS = '-C link-arg=-Wl,-z,max-page-size=16384'
if (Test-Path "$env:SG_PROJECT/app/build") {
    Rename-Item -LiteralPath "$env:SG_PROJECT/app/build" -NewName "previous-$([guid]::NewGuid())"
}
dx build -p guesser-app --platform android --no-default-features --features mobile --locked --offline --target aarch64-linux-android --release
if ($LASTEXITCODE) { exit $LASTEXITCODE }
Set-Location $env:SG_PROJECT
./gradlew.bat :app:bundleRelease
if ($LASTEXITCODE) { exit $LASTEXITCODE }
$version = (Select-String '^version = "(.+)"' "$env:SG_ROOT/Cargo.toml").Matches.Groups[1].Value
$dest = New-Item -ItemType Directory -Force "$env:SG_ROOT/.local/playtest/m5"
Copy-Item app/build/outputs/apk/debug/app-debug.apk "$dest/SardiniaGuesser-$version-arm64.apk"
Copy-Item app/build/outputs/bundle/release/app-release.aab "$dest/SardiniaGuesser-$version-unsigned.aab"
