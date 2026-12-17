param(
    [Parameter(Mandatory)] [string] $WebRoot,
    [Parameter(Mandatory)] [string] $GeckoDriver,
    [int] $WebPort = 18773,
    [int] $DriverPort = 18774,
    [switch] $SyntheticOnly,
    [switch] $Classic,
    [switch] $Learning,
    [string] $Locale = 'it-IT',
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
            'moz:firefoxOptions' = @{ args = @('-headless'); prefs = @{ 'intl.accept_languages' = $Locale } }
        } }
    }
    $session = "/session/$($start.sessionId)"
    "Firefox $($start.capabilities.browserVersion) (headless)"
    $entry = if ($ReviewAtlas) { 'atlas.html' } elseif ($Classic) { '?dev=seeded' } elseif ($Expansion -or $Learning) { '' } elseif ($SyntheticOnly) { '?dev=m0' } else { '?dev=m1' }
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
        if ($Selector.StartsWith("#area-")) { Invoke-Script 'document.querySelector(arguments[0]).scrollIntoView({block:"center"})' @($Selector) }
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

    if ($Expansion -or $Learning) {
        $expected = if ($Locale -like 'en-*') { 'en' } else { 'it' }
        Wait-For "return document.querySelector('#skip') && document.querySelector('.shell').lang==='$expected'" 'Wrong first guide locale'
        Click-Element '#skip'
        Wait-For 'return JSON.parse(localStorage.getItem("sardiniaguesser.player"))?.settings.tutorial_seen' 'Tutorial dismissal lost'
    }
    if ($Classic -or $Expansion -or $Learning) {
        $atlas = Get-Content (Join-Path $PSScriptRoot '../data/runtime/sardinia-2026.json') -Raw | ConvertFrom-Json
    }

    if ($Learning) {
        function Set-Control([string] $Selector, [string] $Value, [string] $Event = 'change') {
            Invoke-Script 'const e=document.querySelector(arguments[0]);e.value=arguments[1];e.dispatchEvent(new Event(arguments[2],{bubbles:true}))' @($Selector,$Value,$Event)
        }
        function Assert-Layout {
            Wait-For 'return document.documentElement.scrollWidth <= innerWidth && document.documentElement.scrollHeight <= innerHeight' 'Study layout overflow'
        }
        $menu = 'return !!document.querySelector("#mode-study")'
        Wait-For $menu 'Menu unavailable'
        $history = Get-Content (Join-Path $PSScriptRoot '../data/runtime/historical-sardinia-2026.json') -Raw | ConvertFrom-Json
        # A schema 1 fixture with no language field. Only test-origin storage is used.
        Invoke-Script @"
const ids=arguments[0],dataset=arguments[1];
const games=[0,1,2].map(n=>({
 id:'test-'+n,key:{scope:{mode:'Classic',historical:false,areas:[1,2,3,4,5,6,7,8]},dataset,rules:1},
 review:false,date:'2026-12-1'+n,millis:51000,
 answers:ids.filter((id,i)=>n===2 || i%3===0).map((id,i)=>[{origin:null,id},i%5!==0])
}));
localStorage.setItem('sardiniaguesser.player',JSON.stringify({schema:1,settings:{motion:false,sound:false,volume:22},games}));
"@ @(@($atlas.municipalities | Select-Object -First 270 -ExpandProperty id), "$($atlas.provenance.reference_date) / $($history.version)")
        foreach ($lang in 'it','en') {
            Open-GameViewport 390 780 ''
            Wait-For $menu 'Mobile menu unavailable'
            Click-Element '#settings'
            Set-Control '#language' $lang
            Wait-For "return document.querySelector('.shell').lang==='$lang' && JSON.parse(localStorage.getItem('sardiniaguesser.player')).settings.language==='$lang'" 'Language not saved'
            Save-Screenshot "phone-settings-$lang"
            Click-Element '#about'
            Save-Screenshot "phone-about-$lang"
            Click-Element '.back'
            Click-Element '#guide'
            Save-Screenshot "phone-guide-$lang"
            Click-Element '#ready'
            Wait-For 'return JSON.parse(localStorage.getItem("sardiniaguesser.player")).games.length===3' 'Guide changed the ledger'

            Invoke-Driver POST "$session/frame/parent" @{} | Out-Null
            Open-GameViewport 390 780 ''
            Wait-For "return document.querySelector('.shell')?.lang==='$lang'" 'Language did not persist'
            Wait-For 'return [...document.querySelectorAll(".mode-list button")].map(b=>b.id).join() === "mode-historical,mode-classic,mode-subregions,mode-borders,mode-study"' 'Mode order'
            $label = if ($lang -eq 'it') { 'Istituzionale' } else { 'Administrative' }
            Wait-For "return document.querySelector('#mode-classic strong').textContent==='$label'" 'Mode name'
            Invoke-Driver POST "$session/actions" @{ actions = @(@{
                type = 'pointer'; id = 'menu-mouse'; parameters = @{ pointerType = 'mouse' }
                actions = @(@{type='pointerMove';x=10;y=10;duration=0;origin='viewport'})
            }) } | Out-Null
            Save-Screenshot "phone-menu-$lang"
            $before = Invoke-Script 'return localStorage.getItem("sardiniaguesser.player")'
            Click-Element '#mode-study'
            Wait-For 'return document.querySelectorAll(".map-names text").length>1' 'Labels missing'
            Assert-Layout
            Save-Screenshot "phone-island-$lang"
            Click-Element '#labels'
            Wait-For 'return !document.querySelector(".map-names text")' 'Label toggle failed'
            Click-Element '#labels'
            $polygon = Find-Element '#study-map path[role=button]'
            Invoke-Driver POST "$session/element/$polygon/value" @{ text = [string][char]0xE007 } | Out-Null
            Wait-For 'return !!document.querySelector(".card h1")' 'Study keyboard selection failed'
            Set-Control '#search' 'cAGLiari' 'input'
            Wait-For 'return document.querySelectorAll(".matches button").length>=2' 'Multi-layer lookup failed'
            Click-Element '.matches button'
            Wait-For 'return document.querySelector(".card h1")?.textContent==="Cagliari" && !document.querySelector("#study-map g").getAttribute("transform").includes("scale(1)")' 'Search framing failed'
            Wait-For 'return Array.from(document.querySelectorAll(".map-names text")).some(t=>t.textContent==="Cagliari") && Array.from(document.querySelectorAll(".map-names text")).every(t=>{
                const path=document.getElementById(t.dataset.place);
                const xy=new DOMPoint(+t.getAttribute("x"),+t.getAttribute("y")).matrixTransform(t.getScreenCTM()).matrixTransform(path.getScreenCTM().inverse());
                return path.isPointInFill(xy);
            })' 'Misplaced map label'
            Save-Screenshot "phone-study-$lang"
            Click-Element '.members button'
            Wait-For 'return document.querySelector(".card h1")?.textContent!=="Cagliari"' 'Neighbour did not change'
            Set-Control '#layer' '1'
            Wait-For 'return document.querySelectorAll("#study-map path").length===8' 'Province outlines missing'
            Save-Screenshot "phone-provinces-$lang"
            Set-Control '#search' 'romangia' 'input'
            Click-Element '.matches button'
            Wait-For 'return document.querySelectorAll(".members button").length===2' 'Region membership incorrect'
            Click-Element '#area-borders'
            Wait-For 'return document.querySelector("#area-34")?.checked' 'Scope not preserved'
            if ($before -ne (Invoke-Script 'return localStorage.getItem("sardiniaguesser.player")')) {throw 'Study changed player data'}
            Invoke-Script 'player.back()'
            Wait-For 'return !!document.querySelector("#search")' 'Study origin lost'
            Click-Element '.back'
            Click-Element '#records'
            Wait-For "return document.querySelector('.records').textContent.includes('$label') && JSON.parse(localStorage.getItem('sardiniaguesser.player')).games[0].key.scope.mode==='Classic'" 'Legacy record label'
            Save-Screenshot "phone-progress-$lang"
            Click-Element '#goals'
            Wait-For 'return document.querySelectorAll(".earned").length>0' 'No migrated goals'
            Save-Screenshot "phone-goals-$lang"
            Click-Element '.categories button:nth-child(5)'
            Wait-For 'return document.querySelectorAll(".goal").length===84' 'Missing area goals'
            Set-Control '#goal-area' '34'
            Wait-For 'return document.querySelectorAll(".goal").length===2' 'Goal filter failed'
            Click-Element '.back'
            Click-Element '#mastery'
            Wait-For 'return ["Mastered","Recognized","Review","Unseen"].every(c=>document.querySelector("path."+c))' 'Missing mastery levels'
            Assert-Layout
            Save-Screenshot "phone-mastery-$lang"
            Set-Control '#layer' '3'
            Wait-For 'return document.querySelectorAll("#study-map path").length===42' 'Historical aggregates missing'
            Click-Element '#practice'
            Wait-For 'return !!document.querySelector("#target") && /Review|Ripasso/.test(document.querySelector(".counter").textContent)' 'Targeted practice failed'
            Save-Screenshot "phone-practice-$lang"
            Invoke-Script 'player.back()'
            Click-Element '#abandon'
            Wait-For 'return !!document.querySelector("#layer")' 'Mastery origin lost'
            Invoke-Script 'player.back()'
            Wait-For 'return !!document.querySelector("#goals")' 'Progress origin lost'
            if ($before -ne (Invoke-Script 'return localStorage.getItem("sardiniaguesser.player")')) {throw 'Abandon changed profile'}
            Wait-For 'return performance.getEntriesByType("resource").every(r=>new URL(r.name).origin===location.origin)' 'Unexpected external resource'
            Invoke-Driver POST "$session/frame/parent" @{} | Out-Null
        }
        foreach ($size in @(@(1440,900),@(844,390))) {
            Open-GameViewport $size[0] $size[1] ''
            Click-Element '#mode-study'
            Set-Control '#search' 'CITTA METROPOLITANA' 'input'
            Wait-For 'return document.querySelectorAll(".matches button").length===2' 'Accent folding failed'
            Click-Element '.matches button'
            Wait-For 'return !!document.querySelector(".card h1")' 'Missing territory card'
            Assert-Layout
            Save-Screenshot "phone-wide-$($size[0])"
            Invoke-Driver POST "$session/frame/parent" @{} | Out-Null
        }
        'PASS: offline study, locale switch, legacy profile, mastery, goals and review'
        return
    }
    if ($Expansion) {
        $menu = 'return document.querySelectorAll(".mode-list button").length === 5;'
        Wait-For $menu 'Menu unavailable'
        $history = Get-Content (Join-Path $PSScriptRoot '../data/runtime/historical-sardinia-2026.json') -Raw | ConvertFrom-Json
        Open-GameViewport 390 780 ''
        Wait-For $menu 'Phone menu unavailable'
        Save-Screenshot 'phone-menu'
        Invoke-Script 'window.notes=0;const start=OscillatorNode.prototype.start;OscillatorNode.prototype.start=function(...args){window.notes++;return start.apply(this,args)};'
        Click-Element '#settings'
        Wait-For 'return window.notes>0' 'No audio synthesis after first gesture'
        Click-Element '#motion'
        Click-Element '.back'
        Click-Element '#mode-historical'
        Click-Element '#area-34'
        Click-Element '#start-game'
        $members = @($history.memberships | Where-Object region -eq 34 | ForEach-Object municipality)
        Wait-For 'return document.querySelectorAll(".active[role=button]").length===2;' 'Historical pool incorrect'
        $name = Invoke-Script 'return document.querySelector("#target").textContent'
        $other = $atlas.municipalities | Where-Object { $_.id -in $members -and $_.name -ne $name }
        Click-MapPath "municipality-$($other.id)" 'touch'
        Wait-For 'return !!document.querySelector(".wrong") && !!document.querySelector(".revealed");' 'Wrong answer missing'
        Click-Element '#next-question'
        Click-MapPath "municipality-$($other.id)" 'touch'
        Wait-For 'return !!document.querySelector(".correct");' 'Correct answer missing'
        Click-Element '#next-question'
        Wait-For 'return !!document.querySelector(".record") && document.querySelector(".points").textContent.includes("100");' 'Summary or record incorrect'
        Wait-For 'return !!document.querySelector(".notice")' 'First game goal not announced'
        Invoke-Script 'player.back()'
        Wait-For 'return document.querySelector("#area-34")?.checked' 'Results lost scope'
        Click-Element '#start-game'
        $name = Invoke-Script 'return document.querySelector("#target").textContent'
        $other = $atlas.municipalities | Where-Object { $_.id -in $members -and $_.name -ne $name }
        Click-MapPath "municipality-$($other.id)" 'touch'
        Click-Element '#next-question'
        Click-MapPath "municipality-$($other.id)" 'touch'
        Click-Element '#next-question'
        Click-Element '#review'
        Wait-For 'return document.querySelector(".counter")?.textContent.match(/Ripasso|Review/)' 'Review failed'
        if ((Invoke-Script 'return document.querySelector("#target").textContent') -ne $name) {throw 'Review target changed'}
        Invoke-Script 'player.back()'
        Click-Element '#continue'
        Wait-For 'return !document.querySelector("#leave[open]") && !!document.querySelector("#target")' 'Review not preserved'
        Invoke-Script 'player.back()'
        Click-Element '#abandon'
        Wait-For 'return document.querySelector("#area-34")?.checked && JSON.parse(localStorage.getItem("sardiniaguesser.player")).games.length===2' 'Review abandonment wrote history'
        Invoke-Driver POST "$session/frame/parent" @{} | Out-Null
        Open-GameViewport 390 780 ''
        Click-Element '#records'
        Wait-For 'return document.querySelector(".records article")?.textContent.includes("Romangia") && document.querySelector("[data-motion=false]")!==null;' 'Profile lost across reopen'
        Save-Screenshot 'phone-records'
        Click-Element '.back'
        Click-Element '#mode-borders'
        Click-Element 'nav button:nth-child(2)'
        Click-Element '#area-13'
        Click-Element '#area-34'
        Click-Element '#start-game'
        Wait-For 'return !!document.querySelector(".origin") && document.documentElement.scrollHeight <= innerHeight;' 'Borders setup or viewport incorrect'
        Save-Screenshot 'phone-game'
        $target = Invoke-Script 'return document.querySelector("#target").textContent'
        $item = $atlas.municipalities | Where-Object name -eq $target
        $pos = Invoke-Script 'return document.querySelector(".map").getBoundingClientRect().height'
        Click-MapPath "municipality-$($item.id)" 'touch'
        Wait-For 'return !!document.querySelector(".correct")' 'Neighbour not found'
        if ($pos -ne (Invoke-Script 'return document.querySelector(".map").getBoundingClientRect().height')) {throw 'Map moved after answer'}
        Invoke-Script 'player.step(1.5);window.beforeLeave=document.querySelector(".game").innerHTML'
        Click-Element '.back'
        Wait-For 'return !!document.querySelector("#leave[open]")' 'No confirmation'
        Invoke-Script 'player.back()'
        Wait-For 'return document.querySelector(".game").innerHTML===beforeLeave' 'Game or camera changed'
        Invoke-Script 'player.back()'
        Click-Element '#abandon'
        Click-Element '.back'
        Click-Element '#mode-subregions'
        Click-Element '#start-game'
        Wait-For 'return document.querySelectorAll("#historical-map [role=button]").length===42' 'Subregion count'
        $target = Invoke-Script 'return document.querySelector("#target").textContent'
        $item = $history.regions | Where-Object name -eq $target
        Click-MapPath "region-$($item.id)" 'touch'
        Wait-For 'return !!document.querySelector(".correct")' 'Region not found'
        Invoke-Script 'player.step(1.5);window.beforeLeave=document.querySelector(".game").innerHTML'
        Click-Element '.back'
        Wait-For 'return !!document.querySelector("#leave[open]")' 'No confirmation'
        Invoke-Script 'player.back()'
        Wait-For 'return document.querySelector(".game").innerHTML===beforeLeave' 'Game or camera changed'
        Invoke-Script 'player.back()'
        Click-Element '#abandon'
        Click-Element '.back'
        Click-Element '#settings'
        Click-Element '#guide'
        Save-Screenshot 'phone-guide'
        Invoke-Script 'player.back()'
        Click-Element '#about'
        Save-Screenshot 'phone-about'
        Click-Element '.back'
        # Simulate the file picker boundary, including the actual Blob and JSON.
        Invoke-Script 'HTMLAnchorElement.prototype.click = async function(){window.backup=await (await fetch(this.href)).text()};
        HTMLInputElement.prototype.click = function(){
            const files=new DataTransfer();
            files.items.add(new File([window.selected],"test.json",{type:"application/json"}));
            this.files=files.files;
            this.onchange();
        };'
        Click-Element '#export'
        Wait-For 'return window.backup && JSON.parse(backup).profile.games.length===2' 'Export failed'
        Invoke-Script 'window.selected="{"'
        Click-Element '#import'
        Wait-For 'return !document.querySelector("#import").disabled && !document.querySelector("#replace") && JSON.parse(localStorage.getItem("sardiniaguesser.player")).games.length===2' 'Invalid import wrote data'
        Click-Element '#reset'
        Click-Element '#confirm'
        Wait-For 'return JSON.parse(localStorage.getItem("sardiniaguesser.player")).games.length===0' 'Explicit reset failed'
        Invoke-Script 'window.selected=backup'
        Click-Element '#import'
        Wait-For 'return !!document.querySelector("#replace") && JSON.parse(localStorage.getItem("sardiniaguesser.player")).games.length===0' 'Import before confirmation'
        Save-Screenshot 'phone-confirm'
        Click-Element '#replace'
        Wait-For 'return JSON.parse(localStorage.getItem("sardiniaguesser.player")).games.length===2' 'Restore failed'
        Click-Element '#undo'
        Click-Element '#replace'
        Wait-For 'return JSON.parse(localStorage.getItem("sardiniaguesser.player")).games.length===0' 'Recovery failed'
        'PASS: phone touch, history, review, persistence, cross-scope Borders and Subregions'
        return
    }
    if ($Classic) {
        $ready = 'return document.querySelectorAll(".areas .area").length === 8 &&
            document.querySelector("#start-game") !== null;'
        $expected = @($atlas.municipalities | Where-Object administrative_group -in @(1,7))
        $first = $atlas.municipalities | Where-Object id -eq 4
        $second = $atlas.municipalities | Where-Object id -eq 28
        foreach ($size in @(@(1440, 900, 'desktop'), @(390, 844, 'portrait'), @(844, 390, 'landscape'))) {
            Open-GameViewport $size[0] $size[1] '?dev=seeded'
            Wait-For $ready 'Classic area selection or atlas did not load'
            if (!(Invoke-Script 'return document.querySelector("#start-game").disabled;')) { throw 'An empty scope allowed start' }
            Click-Element '#all-areas'
            Wait-For 'return document.querySelectorAll(".areas .area input:checked").length === 8;' 'All-Sardinia selection did not choose eight groups'
            Click-Element '#all-areas'
            Click-Element '#area-1'
            Click-Element '#area-7'
            Click-Element '#start-game'
            Wait-For "return document.querySelectorAll('#sardinia-map .active[role=button]').length === $($expected.Count) &&
                !document.querySelector('#sardinia-map :is(.correct,.wrong,.revealed,.selected),input[type=text]') &&
                document.documentElement.scrollWidth <= innerWidth;" 'Classic scope, clean map or viewport is incorrect'
            $prompt = Invoke-Script 'return document.querySelector("#target").textContent;'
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
            if (!(Invoke-Script 'return document.documentElement.scrollHeight<=innerHeight')) {throw 'Gameplay requires scrolling'}
            $zoomed = 'return !document.querySelector("#answer-feedback") && document.querySelector(".quiz-map g").getCTM().a>1.3*document.querySelector(".quiz-map").getCTM().a'
            if ($size[2] -eq 'desktop') {
                Click-Element '[aria-label="Ingrandisci"],[aria-label="Zoom in"]'
                Wait-For $zoomed 'Explicit zoom failed'
                if (!(Invoke-Script 'const map=document.querySelector(".quiz-map"),g=map.querySelector("g"),before=g.getCTM().a;map.dispatchEvent(new WheelEvent("wheel",{deltaY:-100,clientX:230,clientY:270,bubbles:true}));return g.getCTM().a>before;')) {throw 'Wheel zoom failed'}
                Click-Element '[aria-label="Ripristina inquadratura"],[aria-label="Reset view"]'
                $drag = @(
                    @{type='pointerMove';x=300;y=350;duration=0;origin='viewport'},
                    @{type='pointerDown';button=0},
                    @{type='pointerMove';x=370;y=320;duration=120;origin='viewport'},
                    @{type='pointerUp';button=0})
                Invoke-Driver POST "$session/actions" @{actions=@(@{type='pointer';id='drag';parameters=@{pointerType='mouse'};actions=$drag})}|Out-Null
                Wait-For 'return !document.querySelector("#answer-feedback") && document.querySelector(".quiz-map g").getCTM().e!==document.querySelector(".quiz-map").getCTM().e' 'Drag failed or submitted an answer'
                Click-Element '[aria-label="Ripristina inquadratura"],[aria-label="Reset view"]'
            }
            if ($size[2] -eq 'portrait') {
                $touches = foreach ($x in 140,250) {
                    @{type='pointer';id="finger$x";parameters=@{pointerType='touch'};actions=@(
                        @{type='pointerMove';x=$x;y=360;duration=0;origin='viewport'},
                        @{type='pointerDown';button=0},
                        @{type='pointerMove';x=(2*$x-195);y=360;duration=180;origin='viewport'},
                        @{type='pointerUp';button=0})}
                }
                Invoke-Driver POST "$session/actions" @{actions=$touches}|Out-Null
                Wait-For $zoomed 'Pinch failed or submitted an answer'
                Click-Element '[aria-label="Ripristina inquadratura"],[aria-label="Reset view"]'
            }
            Save-Screenshot "classic-$($size[2])-question"
            $pointer = if ($size[2] -eq 'portrait') { 'touch' } else { 'mouse' }
            Click-MapPath "municipality-$($first.id)" $pointer
            Wait-For "return !!document.querySelector('#municipality-$($first.id).correct') &&
                !document.querySelector('#sardinia-map [role=button]') &&
                document.querySelector('.counter').textContent.includes('1 /');" 'Correct choice did not lock without advancing'
            if ($size[2] -eq 'desktop') {
                Assert-MapPainted
                $next = Find-Element '#next-question'
                Invoke-Driver POST "$session/element/$next/value" @{ text = [string][char]0xE007 } | Out-Null
                Wait-For 'return document.querySelector(".counter")?.textContent.includes("2 /") &&
                    document.activeElement.id === "target";' 'Explicit keyboard progression failed'
                if ((Invoke-Script 'return document.querySelector("#sardinia-map").getAttribute("viewBox");') -ne $frame) { throw 'Classic camera followed the question' }
                if ((Invoke-Script 'return document.querySelector("#target").textContent;') -ne $second.name) { throw 'Unexpected second target' }
                Click-Element '#frame'
                if ((Invoke-Script 'return document.querySelector("#sardinia-map").getAttribute("viewBox");') -eq $frame) { throw 'Whole-island view did not toggle' }
                $inactive = Invoke-Script 'return document.querySelector("#sardinia-map .inactive").getAttribute("role");'
                if ($inactive) { throw 'Whole-island view enabled inactive municipalities' }
                Click-Element '#frame'
                Click-MapPath "municipality-$($first.id)"
                Wait-For "return !!document.querySelector('#municipality-$($first.id).wrong') &&
                    !!document.querySelector('#municipality-$($second.id).revealed');" 'Incorrect choice did not reveal the correct polygon'
                Save-Screenshot 'classic-desktop-feedback'
                Click-Element '.back'
                Click-Element '#continue'
                Wait-For 'return !!document.querySelector("#answer-feedback")' 'Lost feedback'
                Click-Element '.back'
                Click-Element '#abandon'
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
        $defaultMap = 'return document.querySelectorAll("#sardinia-map path[id^=municipality-]").length === 377;'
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
