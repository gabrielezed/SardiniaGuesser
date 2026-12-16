# Use the generalized municipal intermediate produced by Import-Geography.ps1.
[CmdletBinding()]
param(
    [string] $MunicipalGeometry = '.local/geography/general.json',
    [string] $Assignments = 'data/historical-sardinia-1.json',
    [string] $Atlas = 'data/runtime/sardinia-2026.json',
    [string] $Output = 'data/runtime/historical-sardinia-2026.json'
)

$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
Push-Location (Join-Path $PSScriptRoot '..')
try {
    $container = New-Item -ItemType Directory -Force .local/geography
    $dissolved = Join-Path $container historical-dissolved.json
    $mapshaper = 'tools/geo-import/node_modules/.bin/mapshaper.cmd'
    if ((& $mapshaper -v) -ne '0.8.23') { throw 'Unexpected Mapshaper version' }
    node tools/geo-import/dissolve-historical.cjs $Assignments $Atlas $MunicipalGeometry $dissolved
    cargo run --release --locked -p geo-import -- historical $Assignments $Atlas $MunicipalGeometry $dissolved $Output
} finally { Pop-Location }
