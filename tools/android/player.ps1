# Local development only. Provision through a binary pipe straight into the
# player's sandbox. Never put a user image in an APK or shared phone storage.
#Requires -Version 7.2
param(
    [Parameter(Mandatory)][string]$Serial,
    [switch]$Preview,
    [switch]$Install,
    [string]$Image,
    [string]$ExpectedSha256,
    [string]$TrialSave,
    [string]$ExpectedSaveSha256,
    [string[]]$Art,
    [switch]$Main,
    [switch]$Run,
    [string]$TeamArt,
    [ValidateSet('Original', 'Families')][string]$Roster
)
if ($Roster -eq 'Families' -and ($Main -or $TrialSave -or $ExpectedSaveSha256)) {
    throw 'Trial and main selection apply only to the original roster.'
}
. "$PSScriptRoot/common.ps1"
. "$PSScriptRoot/release.ps1"
$package = if ($Preview) { 'org.skyfoundation.player.preview' } else { 'org.skyfoundation.player' }
$apk = Join-Path $target $(if ($Preview) { 'android/sky-player-preview.apk' } else { 'android/sky-player.apk' })
Assert-SkyDevice $Serial
function Invoke-PlayerShell([string[]]$Command) {
    Invoke-SkyCommand $adb (@('-s',$Serial,'shell') + $Command)
}
function Invoke-Private([string[]]$Command) {
    Invoke-PlayerShell (@('run-as',$package) + $Command)
}
function Assert-Available {
    Assert-PlayerTarget
    & "$PSScriptRoot/display.ps1" -Serial $Serial -CheckIdle
    if (Invoke-PlayerShell @("pidof $package || true")) { throw 'The player is running. Leave its session intact.' }
}
function Assert-PlayerTarget {
    $models = @(Invoke-PlayerShell @('getprop','ro.product.model'))
    if ($models.Count -ne 1 -or $models[0] -cne 'AYN Thor') {
        throw 'Player deployment is restricted to the AYN Thor.'
    }
    $users = @(Invoke-PlayerShell @('am','get-current-user'))
    if ($users.Count -ne 1 -or $users[0] -cne '0') {
        throw 'Expected the primary Android user for run-as.'
    }
}
function Get-PlayerSigner([string]$File) {
    $report = @(Invoke-SkyCommand "$buildTools/apksigner.bat" @('verify','--print-certs',$File))
    $certs = @($report -cmatch '^Signer #[0-9]+ certificate SHA-256 digest:')
    if ($certs.Count -ne 1 -or $certs[0] -cnotmatch '^Signer #1 certificate SHA-256 digest: ([0-9a-fA-F]{64})$') {
        throw 'Expected exactly one verified player signing certificate.'
    }
    return $Matches[1]
}
function Get-PlayerBase {
    $paths = @(Invoke-PlayerShell @('pm','path',$package))
    if ($paths.Count -ne 1 -or $paths[0] -cnotmatch '^package:(/data/app/[A-Za-z0-9._~=/+-]+/base\.apk)$') {
        throw 'Expected a single installed base. Retained or split package data will not be changed.'
    }
    return $Matches[1]
}
function Get-PlayerVersion {
    $report = @(Invoke-PlayerShell @('dumpsys','package',$package))
    $codes = @($report -cmatch '^\s*versionCode=')
    $versions = @($report -cmatch '^\s*versionName=')
    $users = @($report -cmatch '^\s*User [0-9]+:.*\binstalled=true\b')
    if ($users.Count -ne 1 -or $users[0] -cnotmatch '^\s*User 0:' -or
        $codes.Count -ne 1 -or $versions.Count -ne 1 -or
        $codes[0] -cnotmatch '^\s*versionCode=([0-9]+)\b') { throw 'Ambiguous installed version or Android users.' }
    $code = [long]$Matches[1]
    if ($code -lt 1 -or $code -gt $playerCode -or
        ($code -eq $playerCode -and $versions[0].Trim() -cne "versionName=$playerVersion") -or
        ($code -gt 16 -and $versions[0] -cnotmatch '^\s*versionName=[0-9]+\.[0-9]+\.[0-9]+\s*$') -or
        ($code -le 16 -and $versions[0] -cnotmatch '^\s*versionName=0\.[0-9]+\.[0-9]+-local\s*$') -or
        ($code -eq 16 -and $versions[0] -cnotmatch '^\s*versionName=0\.4\.1-local\s*$') -or
        ($code -eq 15 -and $versions[0] -cnotmatch '^\s*versionName=0\.4\.0-local\s*$') -or
        ($code -eq 14 -and $versions[0] -cnotmatch '^\s*versionName=0\.3\.9-local\s*$') -or
        ($code -eq 13 -and $versions[0] -cnotmatch '^\s*versionName=0\.3\.8-local\s*$') -or
        ($code -eq 12 -and $versions[0] -cnotmatch '^\s*versionName=0\.3\.7-local\s*$') -or
        ($code -eq 11 -and $versions[0] -cnotmatch '^\s*versionName=0\.3\.6-local\s*$') -or
        ($code -eq 10 -and $versions[0] -cnotmatch '^\s*versionName=0\.3\.5-local\s*$')) {
        throw 'Refusing downgrade or conflicting player version.'
    }
    return $code
}
function Get-CartridgeLayout([string[]]$Names) {
    if ($Names -ccontains '.cartridge-pending') { throw 'Recover the interrupted import before provisioning or updating.' }
    $imagePresent = $Names -ccontains 'game.nds'
    $digestPresent = $Names -ccontains 'game.sha256'
    $child = $Names -ccontains 'cartridge'
    if ($imagePresent -ne $digestPresent -or ($child -and $imagePresent)) {
        throw 'Ambiguous or partial cartridge. No overwrite authorized.'
    }
    if ($child) { return 'files/cartridge' }
    if ($imagePresent) { return 'files' }
    if ($Names -cmatch '^(profiles|trial(-origin)?\.sav)$') {
        throw 'Unpaired save data. No automatic import or update.'
    }
    return ''
}
function Confirm-PlayerData {
    $top = @(Invoke-Private @('ls','-A','.'))
    if ($top -cnotcontains 'files') { return '' }
    $null = Invoke-Private @('test','!','-L','files')
    $names = @(Invoke-Private @('ls','-A','files'))
    $folder = Get-CartridgeLayout $names
    if (!$folder) { return '' }
    if ($folder -ceq 'files/cartridge') {
        $null = Invoke-Private @('test','!','-L',$folder)
        $pair = @(Invoke-Private @('ls','-A',$folder))
        if ($pair.Count -ne 2 -or $pair -cnotcontains 'game.nds' -or $pair -cnotcontains 'game.sha256') {
            throw 'Unexpected cartridge directory.'
        }
    }
    foreach ($name in 'game.nds','game.sha256') {
        $null = Invoke-Private @('test','!','-L',"$folder/$name")
        $null = Invoke-Private @('test','-f',"$folder/$name")
    }
    if ((Invoke-Private @('stat','-c','%s',"$folder/game.nds")) -ne '134217728' -or
        (Invoke-Private @('stat','-c','%s',"$folder/game.sha256")) -notmatch '^(64|65|66)$') {
        throw 'Incorrect installed cartridge length.'
    }
    $identity = @(Invoke-Private @('cat',"$folder/game.sha256"))
    if ($identity.Count -ne 1 -or $identity[0] -notmatch '^[a-fA-F0-9]{64}$' -or
        ((Invoke-Private @('sha256sum',"$folder/game.nds")) -split '\s+')[0] -ne $identity[0] -or
        ($Image -and $ExpectedSha256 -ne $identity[0])) {
        throw 'Installed cartridge identity mismatch. Existing files are preserved.'
    }
    return $folder
}
function Install-Player([string]$Signer) {
    Assert-Available
    $packages = @(Invoke-PlayerShell @('pm','list','packages','-u',$package))
    if ($packages -cnotmatch '^package:[a-zA-Z0-9._]+$') { throw 'Unexpected package inventory.' }
    $exact = @($packages -ceq "package:$package")
    if ($exact.Count -gt 1) { throw 'Ambiguous package inventory.' }
    $option = '-R'
    if ($exact.Count -eq 1) {
        $remote = Get-PlayerBase
        $null = Get-PlayerVersion
        # Compare the installed signed archive, not abbreviated dumpsys hashes.
        $temporary = Join-Path (Split-Path -Parent $apk) ('verify-' + [guid]::NewGuid().ToString('N') + '.apk')
        try {
            $null = Invoke-SkyCommand $adb @('-s',$Serial,'pull',$remote,$temporary)
            if ((Get-PlayerSigner $temporary) -ne $Signer) { throw 'Installed signing certificate differs. No update.' }
            $null = Confirm-PlayerData
            if ((Get-FileHash -LiteralPath $temporary).Hash -eq (Get-FileHash -LiteralPath $apk).Hash) { return }
        } finally {
            if (Test-Path -LiteralPath $temporary -PathType Leaf) { Remove-Item -LiteralPath $temporary }
        }
        if ((Get-PlayerBase) -cne $remote) { throw 'Installed package changed during preflight.' }
        $option = '-r'
    }
    Assert-Available
    Invoke-SkyCommand $adb @('-s',$Serial,'install','--user','0',$option,$apk)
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
    if ($Name -cmatch '^(files/(?:families/)?art)/((faces|motions)\.sky(\.credits\.txt)?|team\.tsv)$') {
        $folder = $Matches[1]
    } elseif ($Name -cnotin @('files/game.nds','files/game.sha256','files/trial-origin.sav')) {
        throw 'Unexpected destination.'
    }
    $status = @(Invoke-Private @('ls','-A',$folder))
    if ($Name -cin @('files/game.nds','files/game.sha256') -and $status -ccontains 'cartridge') {
        throw 'An imported cartridge is already present.'
    }
    if ($status -ccontains (Split-Path -Leaf $Name)) {
        if (((Invoke-Private @('sha256sum',$Name)) -split '\s+')[0] -ne $Hash) {
            throw 'Different player input already present. No replacement authorized.'
        }
        return
    }
    $temp = 'files/input-' + [guid]::NewGuid().ToString('N') + '.tmp'
    try {
        Send-PlayerStream $Source $temp ($folder -cne 'files')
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
Assert-PlayerTarget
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
if ($TeamArt) {
    if ($Art) { throw 'Supply either a team art directory or individual packs.' }
    $dir = Get-Item -LiteralPath $TeamArt -ErrorAction Stop
    if (!$dir.PSIsContainer -or $dir.LinkType) { throw 'Expected a local team art directory.' }
    $team = Get-Item -LiteralPath (Join-Path $dir.FullName 'team.tsv') -ErrorAction Stop
    if ($team.LinkType -or $team -isnot [IO.FileInfo] -or $team.Length -notin 1..64) {
        throw 'Invalid team selection.'
    }
    $members = @{}
    $slots = @{}
    foreach ($line in [IO.File]::ReadAllLines($team.FullName,[Text.UTF8Encoding]::new($false,$true))) {
        if ($line -cnotmatch '\A([1-4])\t([1-9][0-9]{2,3})\t([1-9][0-9]{2})\z') {
            throw 'Invalid team selection.'
        }
        $position,$number,$primary = [int]$Matches[1],[int]$Matches[2],[int]$Matches[3]
        if ($members.ContainsKey($position) -or $number -notin 493..1025 -or $primary -notin 537..551 -or
            ($slots.ContainsKey($primary) -and $slots[$primary] -ne $number)) {
            throw 'Conflicting team selection.'
        }
        $members[$position] = $number
        $slots[$primary] = $number
    }
    $Art = 'faces.sky','motions.sky' | ForEach-Object { Join-Path $dir.FullName $_ }
}
foreach ($bundle in $Art) {
    $file = Get-Item -LiteralPath $bundle -ErrorAction Stop
    $credit = Get-Item -LiteralPath ($file.FullName + '.credits.txt') -ErrorAction Stop
    if ($file.Name -cnotin @('faces.sky','motions.sky') -or $file.Length -le 12 -or
            $file.Length -gt 128MB -or $credit.Length -lt 8 -or $credit.Length -gt 64MB -or
            $file.LinkType -or $credit.LinkType -or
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
if ($TeamArt) { $inputs += $team } # Publish the opt-in only after both packs and their credits.
$signer = Get-PlayerSigner $apk
$meta = Invoke-SkyCommand "$buildTools/aapt.exe" @('dump','badging',$apk)
$permissions = @($meta -clike 'uses-permission*')
if (-not ($meta -clike "package: name='$package' versionCode='$playerCode' versionName='$playerVersion'*") -or
    -not ($meta -clike "launchable-activity: name='org.skyfoundation.player.ImportActivity'*") -or
    -not ($meta -eq "native-code: 'arm64-v8a'") -or $permissions.Count -ne 2 -or
    $permissions[0] -cne "uses-permission: name='android.permission.INTERNET'" -or
    $permissions[1] -cne "uses-permission: name='android.permission.REQUEST_INSTALL_PACKAGES'") {
    throw 'Wrong player package, ABI or permission.'
}
if ($Install) { Install-Player $signer }
$installed = Get-PlayerBase
$digest = ((Invoke-PlayerShell @('sha256sum',$installed)) -split '\s+')[0]
if ($digest -ne (Get-FileHash -LiteralPath $apk).Hash) { throw 'Installed player differs from local APK.' }
if ((Get-PlayerVersion) -ne $playerCode) { throw 'Wrong installed version.' }
"Verified installed $package $playerVersion (arm64-v8a)."
if ($Image -and !(Confirm-PlayerData)) {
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
    if (!(Confirm-PlayerData)) { throw 'Set up the cartridge before selecting a save.' }
    $names = @(Invoke-Private @('ls','-A','files'))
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
    Invoke-Private @('mkdir','-p','files')
    Invoke-Private @('test','!','-L','files/use-families')
    $artFolder = 'files/art'
    if ($Roster -eq 'Families' -or
        (!$Roster -and @(Invoke-Private @('ls','-A','files')) -ccontains 'use-families')) {
        Invoke-Private @('test','!','-L','files/families')
        Invoke-Private @('mkdir','-p','files/families')
        $artFolder = 'files/families/art'
    }
    Invoke-Private @('test','!','-L',$artFolder)
    Invoke-Private @('mkdir','-p',$artFolder)
    Invoke-Private @('chmod','700',$artFolder)
    foreach ($asset in $inputs) {
        $source = [IO.File]::Open($asset.FullName,'Open','Read','Read')
        try {
            $digest = [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($source))
            $source.Position = 0
            Publish-Private $source ($artFolder + '/' + $asset.Name) $digest
        } finally { $source.Dispose() }
    }
    Invoke-Private @('sync',$artFolder)
    'Verified private art and credits. No existing files replaced.'
}
if ($Roster) {
    # Only an empty marker is toggled. Neither slot directory is renamed,
    # copied or cleared. Keep the installed cartridge and art unchanged.
    Assert-Available
    Invoke-Private @('mkdir','-p','files')
    Invoke-Private @('test','!','-L','files/use-families')
    if ($Roster -eq 'Families') {
        Invoke-Private @('mkdir','-p','files/use-families')
        Invoke-Private @('test','-d','files/use-families')
    } elseif (@(Invoke-Private @('ls','-A','files')) -ccontains 'use-families') {
        Invoke-Private @('rmdir','files/use-families')
        Invoke-Private @('test','!','-e','files/use-families')
    }
    Invoke-Private @('sync','files')
    "Selected $Roster. Both playthrough collections preserved."
}
if ($Run) {
    Assert-PlayerTarget
    & "$PSScriptRoot/display.ps1" -Serial $Serial -CheckIdle
    Invoke-PlayerShell @('am','start','-W','-n',"$package/org.skyfoundation.player.ImportActivity")
}
