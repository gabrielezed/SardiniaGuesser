param(
    [Parameter(Mandatory)] [string] $WebRoot,
    [Parameter(Mandatory)] [string] $GeckoDriver,
    [int] $WebPort = 18773,
    [int] $DriverPort = 18774,
    [switch] $SyntheticOnly,
    [switch] $Classic,
    [switch] $Expansion,
    [switch] $ReviewAtlas,
    [string] $ScreenshotDirectory,
    [string] $ComparisonAsset
)

$ErrorActionPreference = 'Stop'
$root = (Resolve-Path -LiteralPath $WebRoot).Path
$driverPath = (Resolve-Path -LiteralPath $GeckoDriver).Path
$index = if ($ReviewAtlas) { 'atlas.html' } else { 'index.html' }
if (-not (Test-Path -LiteralPath (Join-Path $root $index) -PathType Leaf)) {
    throw "Missing $index in $root"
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
    $entry = if ($ReviewAtlas) { 'atlas.html' } elseif ($Classic) { '?dev=seeded' } elseif ($Expansion) { '' } elseif ($SyntheticOnly) { '?dev=m0' } else { '?dev=m1' }
    Invoke-Driver POST "$session/url" @{ url = "$web/$entry" } | Out-Null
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
        if ($Name.StartsWith('phone-') -or $Name.StartsWith('classic-') -or $Name.StartsWith('borders-')) {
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

    if ($ReviewAtlas) {
        Wait-For 'return document.querySelectorAll("#regions path").length === 35 &&
            document.querySelectorAll("#municipalities path").length === 377 &&
            document.querySelectorAll("#results tr").length > 0;' 'Atlas review geometry or evidence table did not load'
        $map = Find-Element '#map'
        Invoke-Driver GET "$session/element/$map/screenshot" | Out-Null
        Invoke-Script 'const select = document.querySelector("#choice"); select.value = "Romangia"; select.dispatchEvent(new Event("change"));'
        Wait-For 'return document.querySelector("#results")?.textContent.includes("Sorso");' 'Selecting a polygon did not show municipality intersections'
        Save-Screenshot 'atlas-mori-romangia'
        Invoke-Script 'const select = document.querySelector("#layer"); select.value = "comparison"; select.dispatchEvent(new Event("change"));'
        Wait-For 'return document.querySelectorAll("#results tr").length === 12 &&
            document.querySelectorAll("#municipalities path.active").length === 12;' 'Coros administrative footprint or source list is missing'
        Save-Screenshot 'atlas-coros-comparison'
        'PASS: historical review atlas, candidate intersections and documented Coros footprint'
        return
    }

    if ($Expansion) {
        $atlas = Get-Content (Join-Path $PSScriptRoot '../data/runtime/sardinia-2026.json') -Raw | ConvertFrom-Json
        $menu = 'return !!document.querySelector("#mode-classic:not(:disabled)") &&
            !!document.querySelector("#mode-borders:not(:disabled)") &&
            document.querySelectorAll("#mode-historical:disabled,#mode-subregions:disabled").length === 2;'
        Wait-For $menu 'Ordinary mode menu availability is incorrect'
        Save-Screenshot 'mode-selection'
        Click-Element '#mode-classic'
        Wait-For 'return !!document.querySelector("#all-areas");' 'Classic navigation failed'
        Click-Element '.mode-navigation button'
        Wait-For $menu 'Failed to return to the mode menu'

        function Set-Answer([string] $Selector, [string] $Value) {
            $field = Find-Element $Selector
            Invoke-Driver POST "$session/element/$field/clear" @{} | Out-Null
            Invoke-Driver POST "$session/element/$field/value" @{ text = $Value } | Out-Null
            Click-Element 'button[type=submit]'
        }

        function Get-TargetId([string] $Selector) {
            Invoke-Script 'return Number(document.querySelector(arguments[0]).id.split("-")[1]);' @($Selector)
        }

        function Click-MapPath([int] $Id, [string] $PointerType = 'mouse') {
            # Find an interior pixel whose hit target is the actual SVG path. Bounding-box centers
            # can fall in a bay, hole, neighbouring municipality or between disconnected parts.
            $point = Invoke-Script @"
const el = document.getElementById('municipality-' + arguments[0]);
const box = el.getBoundingClientRect();
for (let stride of [3, 1]) {
    for (let y = Math.max(0, Math.ceil(box.top)); y < Math.min(innerHeight, box.bottom); y += stride) {
        for (let x = Math.max(0, Math.ceil(box.left)); x < Math.min(innerWidth, box.right); x += stride) {
            if (document.elementFromPoint(x, y) === el) return { x, y };
        }
    }
}
return null;
"@ @($Id)
            if (!$point) { return $false }
            Invoke-Driver POST "$session/actions" @{ actions = @(@{
                type = 'pointer'; id = "map-$PointerType"; parameters = @{ pointerType = $PointerType }
                actions = @(
                    @{ type = 'pointerMove'; x = $point.x; y = $point.y; duration = 0; origin = 'viewport' },
                    @{ type = 'pointerDown'; button = 0 },
                    @{ type = 'pointerUp'; button = 0 }
                )
            }) } | Out-Null
            return $true
        }

        foreach ($size in @(@(1440, 900, 'desktop'), @(390, 844, 'portrait'), @(844, 390, 'landscape'))) {
            Invoke-Driver POST "$session/window/rect" @{width = $size[0] + 80; height = $size[1] + 140} | Out-Null
            Invoke-Script @"
document.querySelector('#phone-viewport')?.remove();
const frame = document.createElement('iframe');
frame.id = 'phone-viewport';
frame.style.cssText = 'position:fixed;inset:0;border:0;background:white;z-index:10';
frame.width = arguments[0];
frame.height = arguments[1];
frame.src = location.origin + (arguments[2] ? '/?dev=borders' : '/');
document.body.append(frame);
"@ @($size[0], $size[1], ($size[2] -eq 'desktop'))
            Enter-PhoneViewport
            if ($size[2] -ne 'desktop') {
                Wait-For $menu 'Mode selection did not load at phone size'
                Click-Element '#mode-borders'
            }
            Wait-For 'return !!document.querySelector("#borders-start:disabled");' 'Borders allowed an empty scope'
            Click-Element '#borders-area-1'
            Click-Element '#borders-start'
            Wait-For 'return !!document.querySelector("#sardinia-map .origin") &&
                !document.querySelector("#border-answer,#borders-revealed") &&
                document.documentElement.scrollWidth <= innerWidth;' 'Borders origin or viewport is incorrect'
            Save-Screenshot "borders-$($size[2])-question"

            if ($size[2] -eq 'desktop') {
                Assert-MapPainted
                $origin = Get-TargetId '#sardinia-map .origin'
                $neighbors = @($atlas.adjacency | Where-Object { $_ -contains $origin } | ForEach-Object { $_ | Where-Object { $_ -ne $origin } })
                $labels = @($atlas.municipalities | Where-Object id -in $neighbors)
                if (!(Invoke-Script 'return arguments[0].every(name => !document.body.innerText.includes(name));' (, @($labels.name)))) {
                    throw 'Borders leaked neighbouring municipality names'
                }
                $clicked = $null
                foreach ($id in $neighbors) {
                    if (Click-MapPath $id) { $clicked = $id; break }
                }
                if (!$clicked) { throw 'No neighbouring municipality was selectable in the framed map' }
                Wait-For 'return !!document.querySelector("#border-answer,#sardinia-map .selected");' 'SVG pointer selection failed'
                Set-Answer '#border-answer' 'Roma'
                Wait-For 'return document.querySelector("#borders-feedback")?.textContent.includes("non corrisponde");' 'Incorrect name was not rejected'
                Set-Answer '#border-answer' ($atlas.municipalities | Where-Object id -eq $clicked).name
                Wait-For 'return !!document.querySelector("#sardinia-map .found") &&
                    document.querySelector("#borders-progress")?.textContent.startsWith("1 di");' 'Correct neighbour did not update progress'
                Click-Element '#borders-reveal'
                Wait-For 'return !!document.querySelector("#borders-revealed li") &&
                    !!document.querySelector("#sardinia-map .revealed");' 'Early termination did not reveal the missing neighbours'
                Click-Element '#borders-next'
                Wait-For 'return document.querySelector(".question-progress")?.textContent.includes("Comune 2 di");' 'Borders did not advance'
            }
            if ($size[2] -eq 'portrait') {
                $origin = Get-TargetId '#sardinia-map .origin'
                $neighbors = @($atlas.adjacency | Where-Object { $_ -contains $origin } | ForEach-Object { $_ | Where-Object { $_ -ne $origin } })
                $tapped = $false
                foreach ($id in $neighbors) {
                    if (Click-MapPath $id 'touch') {
                        Wait-For "return !!document.querySelector('#municipality-$id.selected');" 'Touch did not select the tapped municipality'
                        $tapped = $true
                        break
                    }
                }
                if (!$tapped) { throw 'No neighbouring municipality was tappable in portrait' }
            }
            Invoke-Driver POST "$session/frame/parent" @{} | Out-Null
        }

        Invoke-Driver POST "$session/url" @{ url = "$web/?dev=historical" } | Out-Null
        Click-Element '#historical-area-1'
        Click-Element '#historical-area-2'
        Click-Element '#start-game'
        Wait-For 'return !!document.querySelector("#sardinia-map .selected") &&
            document.querySelector(".question-progress")?.textContent.includes("Comune 1 di 3");' 'Historical union did not deduplicate'
        $historical = Get-TargetId '#sardinia-map .selected'
        if ($historical -notin @(1,2,3)) { throw 'Historical target is outside the fixture union' }
        Set-Answer '#answer' ($atlas.municipalities | Where-Object id -eq $historical).name
        Wait-For 'return document.querySelector("#answer-feedback")?.textContent.includes("Risposta corretta");' 'Historical answer did not reach Classic core'
        Click-Element '#next-question'
        Wait-For 'return document.querySelector(".question-progress")?.textContent.includes("Comune 2 di 3");' 'Historical question did not advance'

        Invoke-Driver POST "$session/url" @{ url = "$web/?dev=subregions" } | Out-Null
        Click-Element '#region-start'
        Wait-For 'return document.querySelector("#historical-map .selected")?.getTotalLength() > 0 &&
            !document.body.innerText.includes("Area Campione");' 'Region geometry missing or name leaked'
        $region = Get-TargetId '#historical-map .selected'
        $wide = Invoke-Script 'return document.querySelector("#historical-map").viewBox.baseVal.width;'
        Click-Element '#region-center'
        $narrow = Invoke-Script 'return document.querySelector("#historical-map").viewBox.baseVal.width;'
        if ($narrow -ge $wide) { throw 'Subregion did not center' }
        $regionName = if ($region -eq 1) { 'AreaCampioneNord' } else { 'AreaCampioneSud' }
        Set-Answer '#region-answer' $regionName
        Wait-For 'return document.querySelector("#region-feedback")?.textContent.includes("Risposta corretta");' 'Subregion name did not reach the core'
        Click-Element '#region-next'
        Wait-For 'return document.querySelector(".classic-panel p")?.textContent.includes("Subregione 2 di 2");' 'Subregions did not advance'
        'PASS: mode menu, playable Borders and fixture-driven Historical/Subregions'
        return
    }

    if ($Classic) {
        $atlas = Get-Content (Join-Path $PSScriptRoot '../data/runtime/sardinia-2026.json') -Raw | ConvertFrom-Json
        $ready = 'return document.querySelectorAll(".area:not(.area-all)").length === 8 &&
            document.querySelectorAll("#sardinia-map path").length === 377;'
        Wait-For $ready 'Classic area selection or atlas did not load'
        $framed = @'
const map = document.querySelector("#sardinia-map");
const target = map.querySelector(".selected");
if (!target || map.querySelectorAll("path").length !== 377) return false;
const view = map.viewBox.baseVal;
const box = target.getBBox();
return target.getTotalLength() > 0 && box.width > 0 && box.height > 0 &&
    view.width >= box.width && view.height >= box.height &&
    Math.abs(view.x + view.width / 2 - box.x - box.width / 2) < 0.001 &&
    Math.abs(view.y + view.height / 2 - box.y - box.height / 2) < 0.001 &&
    parseFloat(getComputedStyle(target).strokeWidth) > 2 &&
    !!document.querySelector(".atlas-overview circle");
'@
        function Show-ClassicViewport([int] $Width, [int] $Height) {
            # An iframe gives exact CSS dimensions independent of the Firefox window chrome.
            Invoke-Driver POST "$session/window/rect" @{width = $Width + 80; height = $Height + 140} | Out-Null
            Invoke-Script @'
document.querySelector("#phone-viewport")?.remove();
const frame = document.createElement("iframe");
frame.id = "phone-viewport";
frame.style.cssText = "position:fixed;inset:0;border:0;background:white;z-index:10";
frame.width = arguments[0];
frame.height = arguments[1];
frame.src = location.href;
document.body.append(frame);
'@ @($Width, $Height)
            Enter-PhoneViewport
            Wait-For $ready 'Classic menu did not load in the viewport'
            $fits = Invoke-Script 'return innerWidth === arguments[0] && innerHeight === arguments[1] &&
                document.documentElement.scrollWidth <= innerWidth;' @($Width, $Height)
            if (!$fits) { throw "Incorrect or overflowing Classic viewport ${Width}x${Height}" }
            if (!(Invoke-Script 'return document.querySelector("#start-game").disabled;')) {
                throw 'An empty scope allowed start'
            }
            Click-Element '#all-areas'
            Wait-For 'return document.querySelectorAll(".area:not(.area-all) input:checked").length === 8;' 'All-Sardinia selection did not choose eight groups'
            Click-Element '#all-areas'
            Click-Element '#area-1'
            Click-Element '#area-7'
            Click-Element '#start-game'
            Wait-For $framed 'Target is missing, unpaintable or incorrectly centered'
            Wait-For 'return document.activeElement.id === "answer" &&
                document.documentElement.scrollWidth <= innerWidth;' 'Answer focus or horizontal layout is incorrect'
        }

        Show-ClassicViewport 1440 900
        Save-Screenshot 'classic-desktop-question'
        Assert-MapPainted
        $firstId = Invoke-Script 'return Number(document.querySelector("#sardinia-map .selected").id.split("-")[1]);'
        $first = $atlas.municipalities | Where-Object id -eq $firstId
        if ($firstId -ne 4 -or $first.administrative_group -notin @(1, 7)) { throw 'Unexpected first target for the seeded scope' }
        $hidden = Invoke-Script 'return !document.body.innerText.includes(arguments[0]) &&
            !document.querySelector("#answer-feedback, #atlas-diagnostics, #synthetic-fixture, #next-question");' @($first.name)
        if (!$hidden) { throw 'Classic leaked a target name, feedback or diagnostics before submission' }
        $field = Find-Element '#answer'
        Invoke-Driver POST "$session/element/$field/value" @{ text = "  $($first.name)  " } | Out-Null
        Wait-For 'return !document.querySelector("button[type=submit]").disabled;' 'Typed answer did not enable submission'
        Invoke-Driver POST "$session/element/$field/value" @{ text = [string][char]0xE007 } | Out-Null
        Wait-For 'return document.querySelector("#answer-feedback")?.textContent.includes("Risposta corretta!") &&
            document.activeElement.id === "next-question";' 'Enter submission or feedback focus failed'
        $next = Find-Element '#next-question'
        Invoke-Driver POST "$session/element/$next/value" @{ text = [string][char]0xE007 } | Out-Null
        Wait-For 'return document.querySelector(".question-progress")?.textContent.includes("Comune 2 di") &&
            document.activeElement.id === "answer" && document.activeElement.value === "";' 'Next did not advance to a fresh focused answer'
        Wait-For $framed 'Second target is missing or incorrectly framed'
        $secondId = Invoke-Script 'return Number(document.querySelector("#sardinia-map .selected").id.split("-")[1]);'
        $second = $atlas.municipalities | Where-Object id -eq $secondId
        if ($secondId -ne 28 -or $second.administrative_group -notin @(1, 7)) {
            throw 'Unexpected second target for the seeded scope'
        }
        $field = Find-Element '#answer'
        Invoke-Driver POST "$session/element/$field/value" @{ text = 'Roma' } | Out-Null
        Click-Element 'button[type=submit]'
        $revealed = Invoke-Script 'return document.querySelector("#answer-feedback strong")?.textContent === arguments[0];' @($second.name)
        if (!$revealed) { throw 'Incorrect response did not reveal the official name' }
        Save-Screenshot 'classic-desktop-feedback'
        Click-Element '#back-to-areas'
        Wait-For 'return document.querySelector("#area-1")?.checked && document.querySelector("#area-7")?.checked &&
            !document.querySelector("#sardinia-map .selected, #answer");' 'Return did not preserve the areas or clear the question'
        Save-Screenshot 'classic-desktop-areas'
        $external = Invoke-Script 'return performance.getEntriesByType("resource").some(entry => new URL(entry.name).origin !== location.origin);'
        if ($external) { throw 'Classic fetched a resource from outside the local build' }
        Invoke-Driver POST "$session/frame/parent" @{} | Out-Null

        foreach ($size in @(@(390, 844, 'portrait'), @(844, 390, 'landscape'))) {
            Show-ClassicViewport $size[0] $size[1]
            $id = Invoke-Script 'return Number(document.querySelector("#sardinia-map .selected").id.split("-")[1]);'
            if ($id -ne $firstId) { throw 'Seeded question differed across viewports' }
            Save-Screenshot "classic-$($size[2])-question"
            Assert-MapPainted
            Invoke-Driver POST "$session/frame/parent" @{} | Out-Null
        }
        "PASS: seeded Classic, painted and centered targets, scope union, correct and incorrect feedback, keyboard progression and responsive layout ($firstId, $secondId)"
        return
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
            Invoke-Driver POST "$session/url" @{ url = "$web/?dev=m1" } | Out-Null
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
