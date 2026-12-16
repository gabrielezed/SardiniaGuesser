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

    function Open-GameViewport([int] $Width, [int] $Height, [string] $Route) {
        Invoke-Driver POST "$session/window/rect" @{width = $Width + 80; height = $Height + 140} | Out-Null
        Invoke-Script @"
document.querySelector('#phone-viewport')?.remove();
const frame = document.createElement('iframe');
frame.id = 'phone-viewport';
frame.style.cssText = 'position:fixed;inset:0;border:0;background:white;z-index:10';
frame.width = arguments[0];
frame.height = arguments[1];
frame.src = location.origin + '/' + arguments[2];
document.body.append(frame);
"@ @($Width, $Height, $Route)
        Enter-PhoneViewport
    }

    function Click-MapPath([string] $Id, [string] $PointerType = 'mouse') {
        # Use an interior pixel hit by the SVG path, including small and multipart municipalities.
        $point = Invoke-Script @"
const el = document.getElementById(arguments[0]);
el.ownerSVGElement.scrollIntoView({block: 'nearest'});
const box = el.getBoundingClientRect();
for (const stride of [3, 1]) {
    for (let y = Math.max(0, Math.ceil(box.top)); y < Math.min(innerHeight, box.bottom); y += stride) {
        for (let x = Math.max(0, Math.ceil(box.left)); x < Math.min(innerWidth, box.right); x += stride) {
            if (document.elementFromPoint(x, y) === el) return { x, y };
        }
    }
}
return null;
"@ @($Id)
        if (!$point) { throw "$Id had no selectable interior pixel" }
        Invoke-Driver POST "$session/actions" @{ actions = @(@{
            type = 'pointer'; id = "map-$PointerType"; parameters = @{ pointerType = $PointerType }
            actions = @(
                @{ type = 'pointerMove'; x = $point.x; y = $point.y; duration = 0; origin = 'viewport' },
                @{ type = 'pointerDown'; button = 0 },
                @{ type = 'pointerUp'; button = 0 }
            )
        }) } | Out-Null
    }

    if ($Classic -or $Expansion) {
        $atlas = Get-Content (Join-Path $PSScriptRoot '../data/runtime/sardinia-2026.json') -Raw | ConvertFrom-Json
    }

    if ($Expansion) {
        $menu = 'return document.querySelectorAll(".mode-list button:not(:disabled)").length === 4;'
        $historicalData = Get-Content (Join-Path $PSScriptRoot '../data/runtime/historical-sardinia-2026.json') -Raw | ConvertFrom-Json
        Wait-For $menu 'Ordinary mode menu availability is incorrect'
        Click-Element '#mode-classic'
        Wait-For 'return !!document.querySelector("#all-areas");' 'Classic navigation failed'
        Click-Element '#all-areas'
        Click-Element '#start-game'
        foreach ($name in @('Baradili', 'La Maddalena')) {
            $item = $atlas.municipalities | Where-Object name -eq $name
            Click-MapPath "municipality-$($item.id)"
            Wait-For "return !!document.querySelector('#municipality-$($item.id):is(.correct,.wrong)');" "$name hit testing selected the wrong polygon"
            Click-Element '#next-question'
        }
        Click-Element '.mode-navigation button'
        Wait-For $menu 'Failed to return to the mode menu'

        Open-GameViewport 1440 900 ''
        Click-Element '#mode-borders'
        Wait-For 'return !!document.querySelector("#borders-start:disabled");' 'Borders allowed an empty scope'
        Click-Element '#borders-area-1'
        Click-Element '#borders-start'
        Wait-For 'return !!document.querySelector("#sardinia-map .origin") &&
            !!document.querySelector("#borders-prompt") &&
            !document.querySelector("input[type=text],#borders-feedback");' 'Borders did not show a clean map prompt'
        Save-Screenshot 'borders-desktop-question'
        Assert-MapPainted
        $origin = Invoke-Script 'return Number(document.querySelector("#sardinia-map .origin").id.split("-")[1]);'
        $neighbors = @($atlas.adjacency | Where-Object { $_ -contains $origin } | ForEach-Object { $_ | Where-Object { $_ -ne $origin } })
        $choices = @(Invoke-Script 'return [...document.querySelectorAll("#sardinia-map [role=button]")].map(el => Number(el.id.split("-")[1]));')
        if (@(Compare-Object @($neighbors | Sort-Object) @($choices | Sort-Object)).Count) { throw 'Borders choices differ from the graph' }
        $wanted = Invoke-Script 'return document.querySelector("#borders-prompt").textContent;'
        $correct = $atlas.municipalities | Where-Object name -eq $wanted
        $wrong = $neighbors | Where-Object { $_ -ne $correct.id } | Select-Object -First 1
        if ($wrong) {
            Click-MapPath "municipality-$wrong"
            Wait-For "return !!document.querySelector('#municipality-$wrong.wrong') &&
                !!document.querySelector('#municipality-$($correct.id).revealed') &&
                !document.querySelector('#sardinia-map [role=button]');" 'Borders wrong choice did not reveal the solution and lock the map'
            Click-Element '#borders-continue'
            Wait-For 'return !document.querySelector("#sardinia-map .revealed") && !!document.querySelector("#sardinia-map [role=button]");' 'Borders retry did not clear feedback'
        }
        $picked = @()
        foreach ($index in 1..$neighbors.Count) {
            $name = Invoke-Script 'return document.querySelector("#borders-prompt").textContent;'
            $target = $atlas.municipalities | Where-Object name -eq $name
            if ($target.id -notin $neighbors -or $target.id -in $picked) { throw 'Borders repeated or left the neighbour pool' }
            $picked += $target.id
            Click-MapPath "municipality-$($target.id)"
            Wait-For "return document.querySelectorAll('#sardinia-map .correct').length === $index &&
                document.querySelector('#borders-progress').textContent.startsWith('$index di');" 'Borders correct choice did not persist and update progress'
            Click-Element '#borders-continue'
        }
        Wait-For 'return document.querySelector(".question-progress")?.textContent.includes("Partenza 2 di");' 'Borders did not advance to the next origin'
        Invoke-Driver POST "$session/frame/parent" @{} | Out-Null

        Open-GameViewport 390 844 ''
        Click-Element '#mode-historical'
        Wait-For 'return !!document.querySelector("#start-game:disabled") &&
            !!document.querySelector(".historical-note") && document.documentElement.scrollWidth <= innerWidth;' 'Historical configuration or its note failed on mobile'
        $scopes = @($historicalData.regions | Where-Object { $_.name -in @('Coros', 'Figulinas') } | ForEach-Object id)
        if ($scopes.Count -ne 2) { throw 'Coros and Figulinas must be separate scopes' }
        foreach ($scope in $scopes) { Click-Element "#historical-area-$scope" }
        $members = @($historicalData.memberships | Where-Object region -in $scopes | ForEach-Object municipality)
        Click-Element '#start-game'
        Wait-For "return document.querySelectorAll('#sardinia-map .active[role=button]').length === $($members.Count);" 'Historical pool count is incorrect'
        $choices = @(Invoke-Script 'return [...document.querySelectorAll("#sardinia-map [role=button]")].map(el => Number(el.id.split("-")[1]));')
        if (@(Compare-Object @($members | Sort-Object) @($choices | Sort-Object)).Count) { throw 'Historical choices differ from the selected memberships' }
        $historicalName = Invoke-Script 'return document.querySelector("#classic-heading").textContent;'
        $historical = $atlas.municipalities | Where-Object name -eq $historicalName
        if ($historical.id -notin $members) { throw 'Historical target is outside the selected scopes' }
        Click-MapPath "municipality-$($historical.id)" 'touch'
        Wait-For 'return document.querySelector("#answer-feedback")?.textContent.includes("Risposta corretta");' 'Historical selection did not reach Classic core'
        Click-Element '#next-question'
        Wait-For 'return document.querySelector(".question-progress")?.textContent.startsWith("Comune 2 di");' 'Historical question did not advance'

        Click-Element '.mode-navigation button'
        Click-Element '#mode-subregions'
        Click-Element '#region-start'
        $regionCount = $historicalData.regions.Count
        Wait-For "return document.querySelectorAll('#historical-map path').length === $regionCount &&
            document.querySelectorAll('#historical-map .active[role=button]').length === $regionCount &&
            !!document.querySelector('.historical-note') &&
            !document.querySelector('#historical-map :is(.correct,.wrong,.revealed)');" 'Regional map did not present only the dissolved choices'
        $regionFrame = Invoke-Script 'return document.querySelector("#historical-map").getAttribute("viewBox");'
        $regionName = Invoke-Script 'return document.querySelector("#region-prompt").textContent;'
        $region = $historicalData.regions | Where-Object name -eq $regionName
        $wrongRegion = $historicalData.regions | Where-Object { $_.name -in @('Gallura', 'Sulcis') -and $_.id -ne $region.id } | Select-Object -First 1
        Click-MapPath "region-$($wrongRegion.id)" 'touch'
        Wait-For "return !!document.querySelector('#region-$($region.id).revealed') &&
            !!document.querySelector('#region-$($wrongRegion.id).wrong') &&
            !document.querySelector('#historical-map [role=button]');" 'Subregions did not reveal the correct territory or lock the map'
        Click-Element '#region-next'
        Wait-For 'return document.querySelector(".question-progress")?.textContent.startsWith("Subregione 2 di");' 'Subregions did not advance'
        $regionName = Invoke-Script 'return document.querySelector("#region-prompt").textContent;'
        $region = $historicalData.regions | Where-Object name -eq $regionName
        Click-MapPath "region-$($region.id)" 'touch'
        Wait-For "return !!document.querySelector('#region-$($region.id).correct');" 'Subregions did not score the correct dissolved territory'
        if ((Invoke-Script 'return document.querySelector("#historical-map").getAttribute("viewBox");') -ne $regionFrame) { throw 'Subregions recentered on the solution' }
        'PASS: all four ordinary modes, including desktop mouse and mobile touch'
        return
    }

    if ($Classic) {
        $ready = 'return document.querySelectorAll(".area:not(.area-all)").length === 8 &&
            document.querySelectorAll("#sardinia-map path").length === 377;'
        $expected = @($atlas.municipalities | Where-Object administrative_group -in @(1,7))
        $first = $atlas.municipalities | Where-Object id -eq 4
        $second = $atlas.municipalities | Where-Object id -eq 28
        foreach ($size in @(@(1440, 900, 'desktop'), @(390, 844, 'portrait'), @(844, 390, 'landscape'))) {
            Open-GameViewport $size[0] $size[1] '?dev=seeded'
            Wait-For $ready 'Classic area selection or atlas did not load'
            if (!(Invoke-Script 'return document.querySelector("#start-game").disabled;')) { throw 'An empty scope allowed start' }
            Click-Element '#all-areas'
            Wait-For 'return document.querySelectorAll(".area:not(.area-all) input:checked").length === 8;' 'All-Sardinia selection did not choose eight groups'
            Click-Element '#all-areas'
            Click-Element '#area-1'
            Click-Element '#area-7'
            Click-Element '#start-game'
            Wait-For "return document.querySelectorAll('#sardinia-map .active[role=button]').length === $($expected.Count) &&
                !document.querySelector('#sardinia-map :is(.correct,.wrong,.revealed,.selected),input[type=text]') &&
                document.documentElement.scrollWidth <= innerWidth;" 'Classic scope, clean map or viewport is incorrect'
            $prompt = Invoke-Script 'return document.querySelector("#classic-heading").textContent;'
            if ($prompt -ne $first.name) { throw 'Unexpected first named municipality' }
            $frame = Invoke-Script 'return document.querySelector("#sardinia-map").getAttribute("viewBox");'
            if (!(Invoke-Script @"
const map = document.querySelector('#sardinia-map');
const view = map.viewBox.baseVal;
return [...map.querySelectorAll('.active')].every(path => {
    const b = path.getBBox();
    return b.x >= view.x && b.y >= view.y && b.x + b.width <= view.x + view.width && b.y + b.height <= view.y + view.height;
}) && [...map.querySelectorAll('.inactive')].every(path => !path.hasAttribute('role') && getComputedStyle(path).pointerEvents === 'none');
"@)) { throw 'The combined scope was clipped or out-of-scope paths were interactive' }
            Save-Screenshot "classic-$($size[2])-question"
            $pointer = if ($size[2] -eq 'portrait') { 'touch' } else { 'mouse' }
            Click-MapPath "municipality-$($first.id)" $pointer
            Wait-For "return !!document.querySelector('#municipality-$($first.id).correct') &&
                !document.querySelector('#sardinia-map [role=button]') &&
                document.querySelector('.question-progress').textContent.includes('Comune 1 di');" 'Correct choice did not lock without advancing'
            if ($size[2] -eq 'desktop') {
                Assert-MapPainted
                $next = Find-Element '#next-question'
                Invoke-Driver POST "$session/element/$next/value" @{ text = [string][char]0xE007 } | Out-Null
                Wait-For 'return document.querySelector(".question-progress")?.textContent.includes("Comune 2 di") &&
                    document.activeElement.id === "classic-heading";' 'Explicit keyboard progression failed'
                if ((Invoke-Script 'return document.querySelector("#sardinia-map").getAttribute("viewBox");') -ne $frame) { throw 'Classic camera followed the question' }
                if ((Invoke-Script 'return document.querySelector("#classic-heading").textContent;') -ne $second.name) { throw 'Unexpected second target' }
                Click-Element '.map-zoom'
                if ((Invoke-Script 'return document.querySelector("#sardinia-map").getAttribute("viewBox");') -eq $frame) { throw 'Whole-island view did not toggle' }
                $inactive = Invoke-Script 'return document.querySelector("#sardinia-map .inactive").getAttribute("role");'
                if ($inactive) { throw 'Whole-island view enabled inactive municipalities' }
                Click-Element '.map-zoom'
                Click-MapPath "municipality-$($first.id)"
                Wait-For "return !!document.querySelector('#municipality-$($first.id).wrong') &&
                    !!document.querySelector('#municipality-$($second.id).revealed');" 'Incorrect choice did not reveal the correct polygon'
                Save-Screenshot 'classic-desktop-feedback'
                Click-Element '#back-to-areas'
                Wait-For 'return document.querySelector("#area-1")?.checked && document.querySelector("#area-7")?.checked &&
                    !document.querySelector("#sardinia-map :is(.correct,.wrong,.revealed)");' 'Return did not preserve the areas or clear the feedback'
                Save-Screenshot 'classic-desktop-areas'
                $external = Invoke-Script 'return performance.getEntriesByType("resource").some(entry => new URL(entry.name).origin !== location.origin);'
                if ($external) { throw 'Classic fetched a resource from outside the local build' }
            }
            Invoke-Driver POST "$session/frame/parent" @{} | Out-Null
        }
        'PASS: seeded Classic, stable multi-area camera, mouse and touch selections, feedback and keyboard progression'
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
