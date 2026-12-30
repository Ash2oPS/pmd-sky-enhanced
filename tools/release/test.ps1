# Offline tests. Intercept GitHub calls and use existing text as stand-ins.
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
. "$PSScriptRoot/common.ps1"
$config = [pscustomobject]@{ version = '0.1.9'; androidVersionCode = 26 }
function Assert-Rejected([scriptblock]$Action) {
    try { & $Action } catch { return }
    throw "Accepted unexpected input: $Action"
}
foreach ($invalid in '0.1.9','0.1.8','v0.1.10','0.01.10','0.1.10-beta','0.1','0.1.9.9','main','') {
    Assert-Rejected { New-SkyVersion $config $invalid }
}
$next = New-SkyVersion $config '0.1.10'
if ($next.androidVersionCode -ne 27 -or $next.version -cne '0.1.10' -or
    $config.androidVersionCode -ne 26 -or $config.version -cne '0.1.9') { throw 'Incorrect increment.' }
Assert-Rejected { New-SkyVersion $config '0.1.10' -Resume }
if ((New-SkyVersion $config '0.1.9' -Resume).androidVersionCode -ne 26) { throw 'Unwanted bump.' }
function Test-SkyDraft([bool]$Corrupt) {
    $fixture = "$PSScriptRoot/common.ps1"
    $events = [Collections.Generic.List[string]]::new()
    $draft = [pscustomobject]@{ id=7; draft=$true; prerelease=$false; tag_name='v0.1.10'; assets=@(); html_url='test' }
    function Get-Item([string]$LiteralPath) {
        if ($LiteralPath -notin 'test/android/sky-player-release.apk','test/release/sky-desktop.exe','test/THIRD-PARTY-NOTICES.txt') { throw 'Unexpected file.' }
        Microsoft.PowerShell.Management\Get-Item -LiteralPath $fixture
    }
    function Get-FileHash([string]$LiteralPath, [string]$Algorithm) {
        Microsoft.PowerShell.Utility\Get-FileHash -LiteralPath $fixture -Algorithm $Algorithm
    }
    function Invoke-SkyApi($Method,$Route,$Payload,$File) {
        $events.Add("$Method $Route")
        if ($File) {
            $name = $Route.Split('=')[1]
            $digest = (Get-FileHash $File SHA256).Hash.ToLowerInvariant()
            if ($Corrupt -and $name -eq 'sky-desktop.exe') { $digest = 'wrong' }
            $asset = [pscustomobject]@{name=$name; digest="sha256:$digest"; size=(Get-Item $File).Length; state='uploaded'}
            $draft.assets += $asset
            return $asset
        }
        if ($Method -eq 'POST' -and (!$Payload.draft -or $Payload.prerelease -or $Payload.tag_name -cne $draft.tag_name)) {
            throw 'Not a draft.'
        }
        if ($Method -eq 'PATCH') { $draft.draft = $Payload.draft }
        return $draft
    }
    try {
        Publish-SkyBinaries '0.1.10' 'Essai' 'test' { $events.Add('push') } | Out-Null
        if ($Corrupt) { throw 'Accepted modified payload.' }
    } catch {
        if (!$Corrupt -or $_.Exception.Message -cne 'Invalid upload: sky-desktop.exe') { throw }
    }
    $expected = 'POST releases,POST releases/7/assets?name=sky-player.apk,POST releases/7/assets?name=sky-desktop.exe'
    if (!$Corrupt) { $expected += ',POST releases/7/assets?name=THIRD-PARTY-NOTICES.txt,GET releases/7,push,PATCH releases/7' }
    if (($events -join ',') -cne $expected -or $draft.draft -ne $Corrupt) { throw "Wrong publication order: $events" }
}
Test-SkyDraft $true
Test-SkyDraft $false
Assert-Rejected { Assert-SkyPrivacy "$PSScriptRoot/common.ps1" @('sky-desktop.exe') }
Assert-SkyPrivacy "$PSScriptRoot/common.ps1" @('synthetic-placeholder-dir')
'Release tests passed.'
