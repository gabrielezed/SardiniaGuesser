$ErrorActionPreference = 'Stop'
Set-Location "$PSScriptRoot/.."
$version = (Select-String '^version = "(.+)"' Cargo.toml).Matches.Groups[1].Value
$root = New-Item -ItemType Directory -Force ".local/playtest/m5"
$dest = New-Item -ItemType Directory -Force "$root/windows"
$compiler = Get-ChildItem "${env:ProgramFiles(x86)}/Windows Kits/10/bin/*/x64/rc.exe" | Sort-Object FullName -Descending | Select-Object -First 1
@"
1 ICON "branding/windows.ico"
1 VERSIONINFO
FILEVERSION 1,0,0,1
PRODUCTVERSION 1,0,0,1
BEGIN
 BLOCK "StringFileInfo"
 BEGIN
  BLOCK "040904B0"
  BEGIN
   VALUE "ProductName", "SardiniaGuesser\0"
   VALUE "FileVersion", "$version\0"
   VALUE "ProductVersion", "$version\0"
  END
 END
 BLOCK "VarFileInfo"
 BEGIN
 VALUE "Translation", 0x409, 1200
 END
END
"@ | Set-Content "$root/app.rc" -Encoding ascii
& $compiler.FullName /fo "$root/app.res" "$root/app.rc"
if ($LASTEXITCODE) { exit $LASTEXITCODE }
cargo rustc --release --locked --offline -p guesser-app --features desktop -- -C "link-arg=$root/app.res" -C link-arg=/SUBSYSTEM:WINDOWS -C link-arg=/ENTRY:mainCRTStartup
if ($LASTEXITCODE) { exit $LASTEXITCODE }
Copy-Item target/release/guesser-app.exe "$dest/SardiniaGuesser.exe"
Copy-Item docs/privacy.html $dest
$metadata = cargo metadata --format-version 1 --offline --locked --features guesser-app/desktop | ConvertFrom-Json
if ($LASTEXITCODE) { exit $LASTEXITCODE }
$metadata.packages | Where-Object source | Select-Object name,version,license,repository | Export-Csv "$dest/dependencies.csv"
@"
SardiniaGuesser $version | Windows x64, Microsoft Edge WebView2 Runtime
Extract the ZIP and open SardiniaGuesser.exe. Maps and interface are embedded.
Use Settings to export progress. The EXE is unsigned. If SmartScreen warns,
verify the source and SHA-256 with the author. Keep protections enabled.
ISTAT, administrative boundaries and territorial codes, 1 January 2026.
Adapted to Sardinia, simplified and grouped for games and artwork.
https://creativecommons.org/licenses/by/4.0/
"@ | Set-Content "$dest/README.txt"
Compress-Archive -Path "$dest/*" -DestinationPath "$root/SardiniaGuesser-$version-windows-x64.zip" -Force
