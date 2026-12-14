param(
    [Parameter(Mandatory)] [string] $WebRoot,
    [Parameter(Mandatory)] [string] $GeckoDriver,
    [int] $WebPort = 18773,
    [int] $DriverPort = 18774,
    [switch] $SyntheticOnly,
    [string] $ScreenshotDirectory,
    [string] $ComparisonAsset
)

$ErrorActionPreference = 'Stop'
$root = (Resolve-Path -LiteralPath $WebRoot).Path
$driverPath = (Resolve-Path -LiteralPath $GeckoDriver).Path
if (-not (Test-Path -LiteralPath (Join-Path $root 'index.html') -PathType Leaf)) {
    throw "Missing index.html in $root"
}

$web = "http://127.0.0.1:$WebPort"
$driver = "http://127.0.0.1:$DriverPort"
$run = $null
$server = $null
$session = $null

function Invoke-Driver($Method, $Path, $Body) {
    $args = @{ Method = $Method; Uri = "$driver$Path"; TimeoutSec = 35 }
    if ($null -ne $Body) {
        $args.Body = ConvertTo-Json -InputObject $Body -Depth 10 -Compress
        $args.ContentType = 'application/json'
    }
    (Invoke-RestMethod @args).value
}

try {
    $server = Start-Job -ArgumentList $web, $root -ScriptBlock {
        param($Web, $Root)
        $ErrorActionPreference = 'Stop'
        $listener = [Net.HttpListener]::new()
        $listener.Prefixes.Add("$Web/")
        $listener.Start()
        try {
            $prefix = [IO.Path]::TrimEndingDirectorySeparator($Root) + [IO.Path]::DirectorySeparatorChar
            while ($listener.IsListening) {
                $request = $listener.GetContextAsync()
                while (!$request.IsCompleted) { Start-Sleep -Milliseconds 50 }
                $context = $request.GetAwaiter().GetResult()
                try {
                    $relative = [Uri]::UnescapeDataString($context.Request.Url.AbsolutePath.TrimStart('/'))
                    if (!$relative) { $relative = 'index.html' }
                    $file = [IO.Path]::GetFullPath([IO.Path]::Combine($prefix, $relative))
                    if (!$file.StartsWith($prefix, [StringComparison]::OrdinalIgnoreCase) -or ![IO.File]::Exists($file)) {
                        $context.Response.StatusCode = 404
                        continue
                    }
                    $context.Response.ContentType = switch ([IO.Path]::GetExtension($file)) {
                        '.html' { 'text/html; charset=utf-8' }
                        '.js' { 'text/javascript' }
                        '.wasm' { 'application/wasm' }
                        '.css' { 'text/css' }
                        default { 'application/octet-stream' }
                    }
                    $content = [IO.File]::ReadAllBytes($file)
                    $context.Response.ContentLength64 = $content.Length
                    $context.Response.OutputStream.Write($content)
                }
                finally { $context.Response.Close() }
            }
        }
        finally { $listener.Close() }
    }
    $run = Start-Process $driverPath -ArgumentList '--host', '127.0.0.1', '--port', $DriverPort -WindowStyle Hidden -PassThru
    for ($i = 0; $i -lt 40; $i++) {
        if ($run.HasExited -or $server.State -in 'Failed', 'Stopped', 'Completed') {
            Receive-Job $server
            throw 'The smoke-test server or geckodriver exited during startup'
        }
        try {
            if ((Invoke-RestMethod "$driver/status" -TimeoutSec 1).value.ready) {
                Invoke-WebRequest $web -TimeoutSec 1 | Out-Null
                break
            }
        } catch { Start-Sleep -Milliseconds 250 }
    }
    $start = Invoke-Driver POST '/session' @{
        capabilities = @{ alwaysMatch = @{
            browserName = 'firefox'
            'moz:firefoxOptions' = @{ args = @('-headless') }
        } }
    }
    $session = "/session/$($start.sessionId)"
    "Firefox $($start.capabilities.browserVersion) (headless)"
    Invoke-Driver POST "$session/url" @{ url = $web }
    Invoke-Driver POST "$session/timeouts" @{ implicit = 15000 }
    $elementKey = 'element-6066-11e4-a52e-4f735466cecf'
    function Invoke-Script([string] $Script, [object[]] $Arguments = @()) {
        Invoke-Driver POST "$session/execute/sync" @{ script = $Script; args = $Arguments }
    }

    function Find-Element([string] $Selector) {
        (Invoke-Driver POST "$session/element" @{ using = 'css selector'; value = $Selector }).$elementKey
    }

    function Click-Element([string] $Selector) {
        $element = Find-Element $Selector
        Invoke-Driver POST "$session/element/$element/click" @{} | Out-Null
    }

    function Wait-For([string] $Script, [string] $Failure) {
        for ($i = 0; $i -lt 60; $i++) {
            if (Invoke-Script $Script) { return }
            Start-Sleep -Milliseconds 250
        }
        throw $Failure
    }

    function Enter-PhoneViewport {
        $frame = Find-Element '#phone-viewport'
        Invoke-Driver POST "$session/frame" @{ id = @{ $elementKey = $frame } } | Out-Null
    }

    function Open-PhoneViewport {
        Invoke-Script @"
const frame = document.createElement('iframe');
frame.id = 'phone-viewport';
frame.style.cssText = 'position:fixed;inset:0;width:390px;height:844px;border:0;background:white;z-index:10';
frame.src = location.href;
document.body.append(frame);
"@
        Enter-PhoneViewport
        Wait-For $defaultMap 'The atlas did not load at phone size'
        Wait-For 'return innerWidth === 390 && innerHeight === 844 &&
            document.documentElement.scrollWidth <= innerWidth;' 'Incorrect or overflowing phone viewport'
    }

    function Assert-MapPainted {
        $map = Find-Element '#sardinia-map'
        $png = Invoke-Driver GET "$session/element/$map/screenshot"
        $stream = [IO.MemoryStream]::new([Convert]::FromBase64String($png))
        $bitmap = [Drawing.Bitmap]::new($stream)
        try {
            $painted = 0
            for ($y = 3; $y -lt ($bitmap.Height - 3); $y += 4) {
                for ($x = 3; $x -lt ($bitmap.Width - 3); $x += 4) {
                    $color = $bitmap.GetPixel($x, $y)
                    if ($color.R -lt 100 -and $color.G -lt 100 -and $color.B -lt 100) {
                        $painted++
                    }
                }
            }
            if ($painted -lt 30) { throw 'Atlas SVG exists but its boundary strokes were not painted' }
        } finally {
            $bitmap.Dispose()
            $stream.Dispose()
        }
    }


    function Save-Screenshot([string] $Name) {
        if (!$ScreenshotDirectory) { return }
        $folder = New-Item -ItemType Directory -Force $ScreenshotDirectory
        $size = Invoke-Script 'return window.innerWidth + "x" + window.innerHeight;'
        if ($Name.StartsWith('phone-')) {
            Invoke-Driver POST "$session/frame/parent" @{} | Out-Null
            $frame = Find-Element '#phone-viewport'
            $result = Invoke-Driver GET "$session/element/$frame/screenshot"
            Enter-PhoneViewport
        } else {
            $result = Invoke-Driver GET "$session/screenshot"
        }
        [IO.File]::WriteAllBytes((Join-Path $folder.FullName "$Name.png"), [Convert]::FromBase64String($result))
        "Screenshot $Name ($size)"
    }

    function Show-Comparison {
        $comparisonScript = @"
const profile = JSON.parse(arguments[0]);
const map = document.querySelector('#sardinia-map');
for (const municipality of profile.municipalities) {
    map.querySelector('#municipality-' + municipality.id).setAttribute('d', municipality.geometry.svg_path);
}
const currentBounds = document.querySelector('#sardinia-map').viewBox.baseVal;
const general = JSON.parse(arguments[1]);
const dx = (general.projected_bounds.min_x - profile.projected_bounds.min_x) / 1000;
const dy = (profile.projected_bounds.max_y - general.projected_bounds.max_y) / 1000;
map.setAttribute('viewBox', [currentBounds.x + dx, currentBounds.y + dy, currentBounds.width, currentBounds.height].join(' '));
"@
        Invoke-Script $comparisonScript @($comparison, $defaultBounds)
    }

    if (!$SyntheticOnly) {
        $comparison = if ($ComparisonAsset) { Get-Content -LiteralPath $ComparisonAsset -Raw }
        $defaultBounds = if ($comparison) {
            $asset = Get-Content (Join-Path $PSScriptRoot '../data/runtime/sardinia-2026.json') -Raw | ConvertFrom-Json
            ConvertTo-Json @{projected_bounds = $asset.projected_bounds} -Compress
        }
        $defaultMap = 'return document.querySelectorAll("#sardinia-map path").length === 377;'
        Wait-For $defaultMap 'The embedded atlas did not load 377 municipality paths'
        Invoke-Driver POST "$session/window/rect" @{width = 1440; height = 1000} | Out-Null
        $resetView = Invoke-Script 'return document.querySelector("#sardinia-map").getAttribute("viewBox");'
        Wait-For 'return document.querySelector("#sardinia-map").getBoundingClientRect().height > 0;' 'Atlas SVG is hidden'
        Assert-MapPainted
        Save-Screenshot 'desktop-overview'
        if ($ComparisonAsset) {
            Show-Comparison
            Save-Screenshot 'desktop-overview-detailed'
            Invoke-Driver POST "$session/url" @{ url = $web }
            Wait-For $defaultMap 'The atlas did not reload'
        }

        Open-PhoneViewport
        # These options are chosen through native select controls.
        Click-Element '#geographic-group option[value="7"]'
        Wait-For 'return document.querySelectorAll(".group-member").length === 66 &&
            document.querySelector("#atlas-diagnostics").textContent.includes("Città metropolitana di Sassari");' 'Group highlight did not update'
        Click-Element '#municipality option[value="1"]'
        Wait-For 'const item = document.querySelector("#municipality-1");
            return item.classList.contains("selected") && getComputedStyle(item).fill === "rgb(240, 201, 93)";' 'Alghero did not highlight'
        Click-Element '#center-municipality'
        Wait-For 'const box = document.querySelector("#sardinia-map").viewBox.baseVal;
            const target = document.querySelector("#municipality-1").getBBox();
            return Math.abs(box.x + box.width / 2 - target.x - target.width / 2) < 0.001 &&
                Math.abs(box.y + box.height / 2 - target.y - target.height / 2) < 0.001;' 'Municipality was not framed'
        Invoke-Script 'window.scrollTo(0, 0);'
        Save-Screenshot 'phone-centered'
        if ($ComparisonAsset) {
            Show-Comparison
            Save-Screenshot 'phone-centered-detailed'
            Invoke-Driver POST "$session/frame/parent" @{} | Out-Null
            Invoke-Script 'document.querySelector("#phone-viewport").remove();'
            Open-PhoneViewport
            Click-Element '#geographic-group option[value="7"]'
            Click-Element '#municipality option[value="1"]'
            Click-Element '#center-municipality'
        }

        Click-Element '#reset-map'
        $resetScript = @"
const map = document.querySelector("#sardinia-map");
return map.getAttribute("viewBox") === arguments[0] &&
    document.querySelector('#geographic-group').value === '' &&
    document.querySelector('#municipality').value === '' &&
    !map.querySelector(".selected, .group-member");
"@
        $reset = Invoke-Script $resetScript @($resetView)
        if (!$reset) { throw 'Reset did not restore the full map and clear both controls' }
        $external = Invoke-Script 'return performance.getEntriesByType("resource").filter(entry => new URL(entry.name).origin !== location.origin).length;'
        if ($external -ne 0) { throw 'The preview fetched a resource from outside the local web build' }
        Save-Screenshot 'phone-overview'
        'PASS: 377 visible atlas paths, group and municipality highlights, centering, responsive layout and reset'
        Click-Element '#synthetic-fixture summary'
    }

    $svg = (Invoke-Driver POST "$session/element" @{ using = 'css selector'; value = 'svg[aria-label="Non-geographic fixture"]' }).$elementKey
    if (!(Invoke-Driver GET "$session/element/$svg/displayed")) { throw 'Fixture SVG is hidden' }
    $text = (Invoke-Driver POST "$session/element" @{ using = 'css selector'; value = '#fixture-input' }).$elementKey
    $button = (Invoke-Driver POST "$session/element" @{ using = 'css selector'; value = 'button[type=submit]' }).$elementKey
    Invoke-Driver POST "$session/element/$text/value" @{ text = "  $([char]0xE0) b  " }
    Invoke-Driver POST "$session/element/$button/click" @{}
    $result = (Invoke-Driver POST "$session/element" @{ using = 'css selector'; value = '#fixture-result' }).$elementKey
    for ($i = 0; $i -lt 40; $i++) {
        $actual = Invoke-Driver GET "$session/element/$result/text"
        if ($actual -eq 'Character count (trimmed): 3') {
            "PASS: visible SVG and submitted result '$actual'"
            return
        }
        Start-Sleep -Milliseconds 250
    }
    throw "Unexpected submission result: '$actual'"
}
finally {
    if ($session) { try { Invoke-Driver DELETE $session | Out-Null } catch { Write-Warning $_ } }
    if ($run -and !$run.HasExited) { Stop-Process -InputObject $run }
    if ($server) { Remove-Job -Job $server -Force }
}
