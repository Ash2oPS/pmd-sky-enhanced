# Strictly opt in. No hook or push event runs this code.
function New-SkyVersion($Config, [string]$Version, [switch]$Resume) {
    if ($Version -cnotmatch '\A(0|[1-9][0-9]{0,8})\.(0|[1-9][0-9]{0,8})\.(0|[1-9][0-9]{0,8})\z') {
        throw 'Use X.Y.Z without a prefix, pre-release or leading zero.'
    }
    $next = $Config.PSObject.Copy()
    if ($Resume) {
        if ($Version -cne $Config.version) { throw 'Resume requires the exact committed version.' }
    } else {
        if ([version]$Version -le [version]$Config.version) { throw 'Expected a newer version.' }
        if ($Config.androidVersionCode -ge 2100000000) { throw 'Android version exhausted.' }
        $next.version = $Version
        $next.androidVersionCode++
    }
    $next
}

function Invoke-SkyGit {
    $result = & git @args
    if ($LASTEXITCODE) { throw "Git command failed: $($args[0])" }
    $result
}

function Invoke-SkyApi([string]$Method, [string]$Route, $Payload, [string]$File) {
    $endpoint = if ($File) { 'uploads.github.com' } else { 'api.github.com' }
    $request = @{
        Uri = "https://$endpoint/repos/$repository/$Route".TrimEnd('/')
        Method = $Method
        Headers = $headers
        MaximumRedirection = 0
        TimeoutSec = 300
        ErrorAction = 'Stop'
    }
    if ($File) {
        $request.InFile = $File
        $request.ContentType = 'application/octet-stream'
    } elseif ($Payload) {
        $request.Body = [Text.Encoding]::UTF8.GetBytes(($Payload | ConvertTo-Json -Compress))
        $request.ContentType = 'application/json'
    }
    Invoke-RestMethod @request
}

function Assert-SkyPrivacy([string]$File, [string[]]$Paths) {
    # The APK packager stores the native library and DEX uncompressed.
    $bytes = [IO.File]::ReadAllBytes($File)
    $raw = [Text.Encoding]::Latin1.GetString($bytes)
    foreach ($path in $Paths) {
        foreach ($prefix in $path,$path.Replace('\','/')) {
            foreach ($encoding in [Text.Encoding]::UTF8,[Text.Encoding]::Unicode) {
                $needle = [Text.Encoding]::Latin1.GetString($encoding.GetBytes($prefix))
                if ($raw.Contains($needle,[StringComparison]::OrdinalIgnoreCase)) {
                    throw 'Local path found in release output.'
                }
            }
        }
    }
}

function Assert-SkyAsset($Asset, [string]$Name, [string]$Path) {
    $hash = (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash.ToLowerInvariant()
    if ($Asset.name -cne $Name -or $Asset.state -cne 'uploaded' -or
        $Asset.size -ne (Get-Item -LiteralPath $Path).Length -or $Asset.size -le 0 -or
        $Asset.digest -cne "sha256:$hash") { throw "Invalid upload: $Name" }
}

function Publish-SkyBinaries([string]$Version, [string]$Notes, [string]$Target, [scriptblock]$BeforePublish) {
    $tag = "v$Version"
    $assets = [ordered]@{
        'sky-player.apk' = "$Target/android/sky-player-release.apk"
        'sky-desktop.exe' = "$Target/release/sky-desktop.exe"
        'THIRD-PARTY-NOTICES.txt' = "$Target/THIRD-PARTY-NOTICES.txt"
    }
    foreach ($path in $assets.Values) {
        $item = Get-Item -LiteralPath $path -ErrorAction Stop
        if (!$item.Length -or $item.Length -gt 512MB -or ($item.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
            throw 'Invalid build output.'
        }
    }
    $draft = Invoke-SkyApi POST releases @{
        tag_name = $tag
        name = "Sky Player $Version"
        body = $Notes
        draft = $true
        prerelease = $false
    }
    if (!$draft.draft -or $draft.tag_name -cne $tag -or !$draft.id) { throw 'Invalid draft.' }
    $route = "releases/$([long]$draft.id)"
    Write-Host "Draft $route"
    foreach ($name in $assets.Keys) {
        $uploaded = Invoke-SkyApi POST "$route/assets?name=$name" -File $assets[$name]
        Assert-SkyAsset $uploaded $name $assets[$name]
    }
    $check = Invoke-SkyApi GET $route
    if (!$check.draft -or $check.prerelease -or $check.tag_name -cne $tag -or
        $check.assets.Count -ne $assets.Count) { throw 'Unexpected draft state.' }
    foreach ($name in $assets.Keys) {
        Assert-SkyAsset ($check.assets | Where-Object name -CEQ $name) $name $assets[$name]
    }
    & $BeforePublish
    $final = Invoke-SkyApi PATCH $route @{ draft = $false; make_latest = 'true' }
    if ($final.draft -or $final.prerelease -or $final.tag_name -cne $tag) { throw 'Check publication.' }
    $final.html_url
}
