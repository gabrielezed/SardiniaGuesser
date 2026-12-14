# Run from any directory. Intermediates and the comparison asset stay ignored.
[CmdletBinding()]
param(
    [ValidateSet('general', 'detailed', 'both')] [string] $Profile = 'both',
    [string] $Output = 'data/runtime/sardinia-2026.json'
)

$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
Push-Location (Join-Path $PSScriptRoot '..')
try {
    $raw = New-Item -ItemType Directory -Force data/raw
    $work = New-Item -ItemType Directory -Force .local/geography
    $manifest = Get-Content data/istat-2026-sources.json -Raw | ConvertFrom-Json
    $archives = @()
    foreach ($source in $manifest.sources) {
        $zip = Join-Path $raw $source.filename
        if (!(Test-Path -LiteralPath $zip)) {
            curl.exe -fLsS --retry 2 --max-time 180 $source.url -o "$zip.partial"
            if ((Get-FileHash -LiteralPath "$zip.partial").Hash -ne $source.sha256) {
                throw "SHA-256 mismatch for $($source.filename)"
            }
            Move-Item -LiteralPath "$zip.partial" -Destination $zip
        }
        if ((Get-FileHash -LiteralPath $zip).Hash -ne $source.sha256) {
            throw "SHA-256 mismatch for $($source.filename)"
        }
        $directory = Join-Path $work $source.filename
        Expand-Archive -LiteralPath $zip -DestinationPath $directory -Force
        $archives += $directory
    }

    npm.cmd ci --prefix tools/geo-import --ignore-scripts --no-audit --no-fund
    $mapshaper = 'tools/geo-import/node_modules/.bin/mapshaper.cmd'
    if ((& $mapshaper -v) -ne '0.8.23') { throw 'Unexpected Mapshaper version' }
    $full = Join-Path $work reference.json
    $general = Join-Path $work general.json
    $detailed = Join-Path $work detailed.json
    $shapeFull = Join-Path $archives[0] 'Com01012026/Com01012026_WGS84.shp'
    $shapeGeneral = Join-Path $archives[1] 'Com01012026_g/Com01012026_g_WGS84.shp'
    foreach ($shape in @($shapeFull, $shapeGeneral)) {
        if ((Get-Content ([IO.Path]::ChangeExtension($shape, '.prj')) -Raw) -notmatch 'WGS_1984_UTM_Zone_32N') {
            throw "Unexpected source CRS for $shape"
        }
    }
    # The source is already projected in EPSG:32632. Keep its metric coordinates.
    # These GeoJSON-shaped intermediates are local planar data, outside RFC 7946.
    & $mapshaper -i $shapeFull -filter 'COD_REG == 20' -filter-fields PRO_COM_T,COD_UTS,COMUNE -o format=geojson $full force
    if ($Profile -ne 'detailed') {
        & $mapshaper -i $shapeGeneral -filter 'COD_REG == 20' -filter-fields PRO_COM_T,COD_UTS,COMUNE -o format=geojson $general force
    }
    if ($Profile -ne 'general') {
        & $mapshaper -i $full -simplify dp interval=5 keep-shapes planar -o format=geojson $detailed force
    }

    # The archive contains a CP1252, semicolon-delimited CSV with a multiline header.
    [Text.Encoding]::RegisterProvider([Text.CodePagesEncodingProvider]::Instance)
    $csv = Get-ChildItem -LiteralPath $archives[2] -Recurse -Filter *.csv
    if (@($csv).Count -ne 1) { throw 'Expected one official code CSV' }
    $parser = [Microsoft.VisualBasic.FileIO.TextFieldParser]::new(
        $csv.FullName, [Text.Encoding]::GetEncoding(1252))
    $rows = try {
        $parser.SetDelimiters(';')
        if ($parser.ReadFields()[0] -notlike '*1° gennaio 2026*') { throw 'Unexpected codes vintage' }
        $header = $parser.ReadFields()
        if ($header[2] -ne 'Codice Comune' -or $header[3] -ne 'Denominazione Comune') {
            throw 'Unexpected code table columns'
        }
        while (!$parser.EndOfData) {
            $fields = $parser.ReadFields()
            if ($fields.Length -ne 7) { throw 'Unexpected code row width' }
            @{ GroupName = $fields[0]; GroupCode = $fields[1]; Code = $fields[2]; Name = $fields[3] }
        }
    } finally { $parser.Dispose() }
    $codes = Join-Path $work codes.json
    ConvertTo-Json -InputObject @($rows) -Compress | Set-Content -LiteralPath $codes -Encoding utf8NoBOM

    $outputPath = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Output)
    New-Item -ItemType Directory -Force (Split-Path $outputPath) | Out-Null
    if ($Profile -ne 'general') {
        $detailOutput = if ($Profile -eq 'detailed') { $outputPath } else { Join-Path $work sardinia-detailed.json }
        cargo run --release --locked -p geo-import -- detailed $full $detailed $codes $detailOutput
    }
    if ($Profile -ne 'detailed') {
        cargo run --release --locked -p geo-import -- general $full $general $codes $outputPath
    }
} finally { Pop-Location }
