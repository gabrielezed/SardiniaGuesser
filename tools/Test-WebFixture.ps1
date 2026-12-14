param(
    [Parameter(Mandatory)] [string] $WebRoot,
    [Parameter(Mandatory)] [string] $GeckoDriver,
    [int] $WebPort = 18773,
    [int] $DriverPort = 18774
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
