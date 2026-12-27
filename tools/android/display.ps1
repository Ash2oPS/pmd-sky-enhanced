param(
    [Parameter(Mandatory)][string]$Serial,
    [switch]$Install,
    [switch]$Run,
    [switch]$Single,
    [switch]$Cycle,
    [switch]$Recreate,
    [switch]$IfIdle,
    [switch]$CheckIdle,
    [switch]$SampleMemory,
    [ValidateSet(60,120)][int]$PrimaryHz = 60,
    [ValidateSet(60,120)][int]$SecondaryHz = 60,
    [ValidateRange(6,1800)][int]$Seconds = 10
)
. "$PSScriptRoot/common.ps1"
Assert-SkyDevice $Serial
if ($Single -and $Cycle) { throw 'A secondary lifecycle test needs two displays.' }
function Invoke-LabShell([string[]]$Arguments) {
    Invoke-SkyCommand $adb (@('-s',$Serial,'shell') + $Arguments)
}
function Assert-LabIdle {
    $state = Invoke-LabShell @('dumpsys power | grep mWakefulness=')
    if ($state -match 'mWakefulness=Asleep') { return }
    $resolvedHome = (Invoke-LabShell @('cmd package resolve-activity --brief -a android.intent.action.MAIN -c android.intent.category.HOME') | Select-Object -Last 1)
    if ($resolvedHome -notmatch '^([a-zA-Z0-9._]+)/') { throw 'Cannot identify home package.' }
    $launcher = [regex]::Escape($Matches[1])
    $windows = @(Invoke-LabShell @('dumpsys window displays | grep mCurrentFocus'))
    if (-not $windows.Count -or ($windows -notmatch ("\s(" + $launcher + '|com\.android\.launcher3)/'))) {
        throw 'Waiting for the launcher or sleep. No Activity started.'
    }
}
if ($CheckIdle) {
    Assert-LabIdle
    'Ready for measurement.'
    return
}
if (-not $Install -and -not $Run) { throw 'Specify -Install, -Run or both.' }
if (-not (Test-Path -LiteralPath $apk)) { throw 'Build the lab first.' }
$null = Invoke-SkyCommand "$buildTools/apksigner.bat" @('verify',$apk)
$identity = Invoke-SkyCommand "$buildTools/aapt.exe" @('dump','badging',$apk)
if (-not ($identity -like "package: name='$package' versionCode='1'*") -or
    -not ($identity -eq "native-code: 'arm64-v8a'") -or ($identity -like 'uses-permission*')) {
    throw 'Unexpected lab package.'
}
if ($Install) {
    if ($IfIdle) { Assert-LabIdle }
    Invoke-SkyCommand $adb @('-s',$Serial,'install','-r',$apk)
}
$installed = Invoke-LabShell @('pm','path',$package)
if ($installed -notmatch '^package:(/data/app/[A-Za-z0-9._~=/+-]+/base.apk)$') { throw 'Expected a single installed lab APK.' }
$remotePath = $Matches[1]
$remoteHash = ((Invoke-LabShell @('sha256sum',$remotePath)) -split '\s+')[0]
if ($remoteHash -ne (Get-FileHash -LiteralPath $apk).Hash) { throw 'Installed lab differs from local APK.' }
$info = Invoke-LabShell @('dumpsys','package',$package)
if (-not ($info -match 'versionName=0.1.0-lab')) { throw 'Wrong installed version.' }
Write-Host "Verified $package 0.1.0-lab SHA-256 $remoteHash"
if (-not $Run) { return }
$runId = [guid]::NewGuid().ToString('N').Substring(0,12)
$tag = "SkyLab$runId"
if ($IfIdle) { Assert-LabIdle }
# The Activity handles only synthetic input and removes its own task at the end.
Invoke-LabShell @('am','start','-W','-n',"$package/.LabActivity",
    '--es','run',$runId,'--ei','seconds',"$Seconds",'--ei','primaryHz',"$PrimaryHz",'--ei','secondaryHz',"$SecondaryHz",
    '--ez','cycle',$Cycle.ToString().ToLowerInvariant(),'--ez','single',$Single.ToString().ToLowerInvariant(),
    '--ez','recreate',$Recreate.ToString().ToLowerInvariant(),'--ez','inputs','true')
$seen = @{}
$limit = [DateTime]::UtcNow.AddSeconds($Seconds + 14)
$nextMemory = [DateTime]::UtcNow.AddSeconds(3)
$maxGap = 0
$lastPoll = [DateTime]::UtcNow
do {
    Start-Sleep -Milliseconds 375
    $log = @(Invoke-SkyCommand $adb @('-s',$Serial,'logcat','-d','-v','epoch',"${tag}:I",'*:S') | Where-Object { $_ -match $tag })
    if (($log -match 'end ticks=').Count -and ($log[-1] -match 'destroy')) { break }
    if ($SampleMemory -and [DateTime]::UtcNow -gt $nextMemory) {
        $nextMemory = [DateTime]::UtcNow.AddSeconds(10)
        $mem = Invoke-LabShell @("dumpsys meminfo -s $package")
        $mem | Where-Object { $_ -match 'TOTAL PSS:|^\s*Graphics:|^\s*Native Heap:' }
    }
    $maxGap = [Math]::Max([double]$maxGap, ([DateTime]::UtcNow-$lastPoll).TotalMilliseconds)
    $lastPoll = [DateTime]::UtcNow
    $layers = Invoke-LabShell @('dumpsys','SurfaceFlinger','--list')
    foreach ($layer in $layers) {
        if ($layer -notlike "*SurfaceView*$package*" -or $layer.Contains("'")) { continue }
        $timings = Invoke-LabShell @("dumpsys SurfaceFlinger --latency '$layer'")
        if (-not $seen.ContainsKey($layer)) { $seen[$layer] = [Collections.Generic.HashSet[long]]::new() }
        foreach ($row in $timings) {
            if ($row -match '^\s*\d+\s+(\d+)\s+\d+\s*$') {
                $ns = [long]$Matches[1]
                if ($ns -gt 0 -and $ns -lt [long]::MaxValue) { $null = $seen[$layer].Add($ns) }
            }
        }
    }
} while ([DateTime]::UtcNow -lt $limit)
$log
"max_poll_ms=$([Math]::Round($maxGap))"
foreach ($layer in $seen.Keys) {
    $samples=@($seen[$layer] | Sort-Object)
    if ($samples.Count -gt 1) {
        $fps = ($samples.Count-1)*1e9/($samples[-1]-$samples[0])
        $intervals = @(for ($n=1; $n -lt $samples.Count; $n++) { $samples[$n]-$samples[$n-1] }) | Sort-Object
        $quantiles = foreach ($q in @(0.5,0.95,0.99,0.999,1.0)) {
            [Math]::Round($intervals[[Math]::Ceiling($intervals.Count*$q)-1]/1000)
        }
        "compositor layer=$layer samples=$($samples.Count) observed_fps=$([Math]::Round($fps,3)) period_us=$($quantiles -join '/')"
    }
}
if (-not ($log -match 'end ticks=') -or -not ($log -match 'destroy') -or
    ($log -match ' E SkyLab|errors=[1-9]') -or -not ($log -match 'primary result submitted=[1-9]')) {
    throw 'Lab session incomplete or surface failure. Inspect SkyLab messages.'
}
if (-not $Single -and -not ($log -match 'secondary result submitted=[1-9]')) {
    throw 'No secondary presentation recorded. Check panel state and launch display.'
}
if ($Single -and ($log -match 'secondary result')) { throw 'Unexpected secondary presentation.' }
if (-not ($log -match 'primary pointer') -or -not ($log -match 'gamepad action=0 code=96') -or
    -not ($log -match 'gamepad action=1 code=96') -or (-not $Single -and -not ($log -match 'secondary pointer'))) {
    throw 'Missing synthetic pointer or button events.'
}
if ($Cycle -and @($log -match 'secondary result submitted=[1-9]').Count -lt 2) { throw 'Secondary surface did not return.' }
if ($Recreate -and @($log -match 'create seconds=').Count -lt 2) { throw 'Activity did not restart.' }
