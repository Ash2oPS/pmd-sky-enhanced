# Local development only. Provision through a binary pipe straight into the
# player's sandbox. Never put a user image in an APK or shared phone storage.
#Requires -Version 7.2
param(
    [Parameter(Mandatory)][string]$Serial,
    [switch]$Install,
    [string]$Image,
    [string]$ExpectedSha256,
    [string]$TrialSave,
    [string]$ExpectedSaveSha256,
    [string[]]$Art,
    [switch]$Main,
    [switch]$Run
)
. "$PSScriptRoot/common.ps1"
$package = 'org.skyfoundation.player'
$apk = Join-Path $target 'android/sky-player.apk'
Assert-SkyDevice $Serial
function Invoke-PlayerShell([string[]]$Command) {
    Invoke-SkyCommand $adb (@('-s',$Serial,'shell') + $Command)
}
function Invoke-Private([string[]]$Command) {
    Invoke-PlayerShell (@('run-as',$package) + $Command)
}
function Assert-Available {
    & "$PSScriptRoot/display.ps1" -Serial $Serial -Storage -CheckIdle
    if (Invoke-PlayerShell @("pidof $package || true")) { throw 'The player is running. Leave its session intact.' }
}
function Send-PlayerStream([IO.Stream]$Source,[string]$Name,[bool]$IsArt) {
    if ($Name -cnotmatch '^files/input-[a-f0-9]{32}\.tmp$') { throw 'Invalid temporary name.' }
    $start = [Diagnostics.ProcessStartInfo]::new($adb)
    $start.UseShellExecute = $false
    $start.CreateNoWindow = $true
    $start.RedirectStandardInput = $true
    $start.RedirectStandardOutput = $true
    $start.RedirectStandardError = $true
    # adb shell on Windows may treat byte 0x1a as EOF. exec-in is binary.
    # Some adb versions close exec-in before a tiny payload is consumed.
    # The digest and local packs use an explicit EOF handshake. Armor
    # binary art in transit so a byte 0x1a cannot terminate a Windows pipe.
    $transport = if ($IsArt -or $Source -is [IO.MemoryStream]) {
        @('shell','-T','-e','none')
    } else { @('exec-in') }
    $remote = if ($IsArt) {
        "run-as $package sh -c 'base64 -d > $Name'"
    } else { "run-as $package dd of=$Name bs=65536" }
    foreach ($arg in (@('-s',$Serial) + $transport + @($remote))) {
        $start.ArgumentList.Add($arg)
    }
    $proc = [Diagnostics.Process]::Start($start)
    try {
        $out = $proc.StandardOutput.ReadToEndAsync()
        $errors = $proc.StandardError.ReadToEndAsync()
        try {
            if ($IsArt) {
                $base64 = [Security.Cryptography.ToBase64Transform]::new()
                $pipe = [Security.Cryptography.CryptoStream]::new(
                    $proc.StandardInput.BaseStream, $base64, [Security.Cryptography.CryptoStreamMode]::Write, $true)
                try { $Source.CopyTo($pipe); $pipe.FlushFinalBlock() }
                finally { $pipe.Dispose(); $base64.Dispose() }
            } else { $Source.CopyTo($proc.StandardInput.BaseStream) }
        } finally { $proc.StandardInput.Close() }
        if (!$proc.WaitForExit(30000)) { $proc.Kill(); throw 'ADB stream timeout.' }
        $null = $out.GetAwaiter().GetResult()
        $null = $errors.GetAwaiter().GetResult()
        if ($proc.ExitCode -ne 0) { throw 'ADB stream failed.' }
    } finally { $proc.Dispose() }
}
function Publish-Private([IO.Stream]$Source,[string]$Name,[string]$Hash) {
    $folder = 'files'
    if ($Name -cmatch '^files/art/(faces|motions)\.sky(\.credits\.txt)?$') {
        $folder = 'files/art'
    } elseif ($Name -cnotin @('files/game.nds','files/game.sha256','files/trial-origin.sav')) {
        throw 'Unexpected destination.'
    }
    $status = @(Invoke-Private @('ls','-A',$folder))
    if ($status -ccontains (Split-Path -Leaf $Name)) {
        if (((Invoke-Private @('sha256sum',$Name)) -split '\s+')[0] -ne $Hash) {
            throw 'Different player input already present. No replacement authorized.'
        }
        return
    }
    $temp = 'files/input-' + [guid]::NewGuid().ToString('N') + '.tmp'
    try {
        Send-PlayerStream $Source $temp ($folder -ceq 'files/art')
        if (((Invoke-Private @('sha256sum',$temp)) -split '\s+')[0] -ne $Hash) { throw 'Staged stream mismatch.' }
        Invoke-Private @('chmod','400',$temp)
        Invoke-Private @('sync',$temp)
        # A hard link publishes a complete file exclusively. Never replace a racing writer.
        Invoke-Private @('ln',$temp,$Name)
        if (((Invoke-Private @('sha256sum',$Name)) -split '\s+')[0] -ne $Hash) { throw 'Installed stream mismatch.' }
    } finally {
        if ($temp -cmatch '^files/input-[a-f0-9]{32}\.tmp$') { Invoke-Private @('rm','-f',$temp) }
    }
}
if ($TrialSave -or $ExpectedSaveSha256) {
    if ($Main -or !$TrialSave -or $ExpectedSaveSha256 -notmatch '^[A-Fa-f0-9]{64}$') {
        throw 'Trial selection requires a distinct local save and its SHA-256.'
    }
    $seed = Get-Item -LiteralPath $TrialSave -ErrorAction Stop
    if ($seed.Length -ne 131072 -or (Get-FileHash -LiteralPath $seed.FullName).Hash -ne $ExpectedSaveSha256) {
        throw 'Save length or digest mismatch.'
    }
    # Verify both normal records, the optional interruption record and the
    # last control page using the same Rust parser before activating a slot.
    Invoke-SkyCommand cargo @('run','--locked','--offline','--quiet','-p','sky-nds',
        '--bin','sky-run','--','--check-trial',$seed.FullName)
}
if ($Image -or $ExpectedSha256) {
    if (!$Image -or $ExpectedSha256 -notmatch '^[A-Fa-f0-9]{64}$') { throw 'Supply a local image and its expected SHA-256.' }
    $item = Get-Item -LiteralPath $Image -ErrorAction Stop
    if ($item.Length -ne 134217728 -or (Get-FileHash -LiteralPath $item.FullName).Hash -ne $ExpectedSha256) {
        throw 'Image length or digest mismatch.'
    }
}
# Local art stays separate from the distributable package. Refuse incomplete
# pairs before any install. The Rust player validates each record on load.
$inputs = @()
foreach ($bundle in $Art) {
    $file = Get-Item -LiteralPath $bundle -ErrorAction Stop
    $credit = Get-Item -LiteralPath ($file.FullName + '.credits.txt') -ErrorAction Stop
    if ($file.Name -cnotin @('faces.sky','motions.sky') -or $file.Length -le 12 -or
            $file.Length -gt 128MB -or $credit.Length -lt 8 -or $credit.Length -gt 64MB -or
            $file.LinkType -eq 'SymbolicLink' -or $credit.LinkType -eq 'SymbolicLink' -or
            $file.Name -cin $inputs.Name) { throw 'Unsupported local art bundle.' }
    $magic = if ($file.Name -ceq 'faces.sky') { 'SKYFACE1' } else { 'SKYMOTN1' }
    foreach ($asset in @($credit, $file)) {
        $stream = [IO.File]::OpenRead($asset.FullName)
        try {
            $head = [byte[]]::new(8)
            $stream.ReadExactly($head, 0, 8)
            if ([Text.Encoding]::ASCII.GetString($head) -cne $magic) { throw 'Invalid local art header.' }
        } finally { $stream.Dispose() }
        $inputs += $asset
    }
}
$null = Invoke-SkyCommand "$buildTools/apksigner.bat" @('verify',$apk)
$meta = Invoke-SkyCommand "$buildTools/aapt.exe" @('dump','badging',$apk)
if (-not ($meta -like "package: name='$package' versionCode='5' versionName='0.3.0-local'*") -or
    -not ($meta -eq "native-code: 'arm64-v8a'") -or ($meta -like 'uses-permission*')) {
    throw 'Wrong player package, ABI or permission.'
}
if ($Install) {
    Assert-Available
    Invoke-SkyCommand $adb @('-s',$Serial,'install','-r',$apk)
}
$installed = Invoke-PlayerShell @('pm','path',$package)
if ($installed -notmatch '^package:(/data/app/[A-Za-z0-9._~=/+-]+/base.apk)$') { throw 'Expected a single player APK.' }
$digest = ((Invoke-PlayerShell @('sha256sum',$Matches[1])) -split '\s+')[0]
if ($digest -ne (Get-FileHash -LiteralPath $apk).Hash) { throw 'Installed player differs from local APK.' }
$info = Invoke-PlayerShell @('dumpsys','package',$package)
if (-not ($info -match 'versionName=0\.3\.0-local(?:\s|$)')) { throw 'Wrong player version.' }
'Verified installed Sky Player 0.3.0-local (arm64-v8a).'
if ($Image) {
    Assert-Available
    Invoke-Private @('mkdir','-p','files')
    Invoke-Private @('chmod','700','files')
    $source = [IO.File]::Open($item.FullName,'Open','Read','Read')
    $bytes = [Text.Encoding]::ASCII.GetBytes($ExpectedSha256.ToLowerInvariant())
    $tag = [IO.MemoryStream]::new($bytes)
    try {
        Publish-Private $source 'files/game.nds' $ExpectedSha256
        Publish-Private $tag 'files/game.sha256' ([Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($bytes)))
    } finally {
        $source.Dispose()
        $tag.Dispose()
    }
    'Verified private input and local identity. No save touched.'
}
if ($TrialSave -or $Main) {
    Assert-Available
    $names = @(Invoke-Private @('ls','-A','files'))
    if ($names -cnotcontains 'game.nds' -or $names -cnotcontains 'game.sha256') {
        throw 'Set up the cartridge before selecting a save.'
    }
    if ($TrialSave) {
        $source = [IO.File]::Open($seed.FullName,'Open','Read','Read')
        try { Publish-Private $source 'files/trial-origin.sav' $ExpectedSaveSha256 }
        finally { $source.Dispose() }
        if ($names -cnotcontains 'trial.sav') {
            Assert-Available
            Invoke-Private @('ln','files/trial-origin.sav','files/trial.sav')
            Invoke-Private @('sync','files')
        }
        if (((Invoke-Private @('sha256sum','files/trial.sav')) -split '\s+')[0] -ne $ExpectedSaveSha256) {
            throw 'Unexpected active trial. No replacement authorized.'
        }
        'Trial selected. Separate saved games will retain their own histories.'
    } elseif ($names -ccontains 'trial.sav') {
        $active = Invoke-Private @('stat','-c','%d:%i','files/trial.sav')
        $retained = Invoke-Private @('stat','-c','%d:%i','files/trial-origin.sav')
        if ($active -notmatch '^\d+:\d+$' -or $active -cne $retained) { throw 'Unsafe trial selector.' }
        # Remove only the selector. The read-only seed and both histories stay.
        Assert-Available
        Invoke-Private @('rm','files/trial.sav')
        Invoke-Private @('sync','files')
        'Main selected. Trial history preserved.'
    }
}
if ($inputs.Count -gt 0) {
    Assert-Available
    Invoke-Private @('mkdir','-p','files/art')
    Invoke-Private @('test','!','-L','files/art')
    Invoke-Private @('chmod','700','files/art')
    foreach ($asset in $inputs) {
        $source = [IO.File]::Open($asset.FullName,'Open','Read','Read')
        try {
            $digest = [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($source))
            $source.Position = 0
            Publish-Private $source ('files/art/' + $asset.Name) $digest
        } finally { $source.Dispose() }
    }
    Invoke-Private @('sync','files/art')
    'Verified private art and credits. No existing files replaced.'
}
if ($Run) {
    & "$PSScriptRoot/display.ps1" -Serial $Serial -CheckIdle
    Invoke-PlayerShell @('am','start','-W','-n',"$package/.PlayerActivity")
}
