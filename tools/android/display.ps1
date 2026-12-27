param(
    [Parameter(Mandatory)][string]$Serial,
    [switch]$Install,
    [switch]$Run,
    [switch]$Storage,
    [ValidateRange(1,30)][int]$Repeat = 1,
    [switch]$Single,
    [switch]$Cycle,
    [switch]$Recreate,
    [switch]$IfIdle, # Kept for older commands. Readiness is always checked.
    [switch]$CheckIdle,
    [switch]$SampleMemory,
    [ValidateSet(60,120)][int]$PrimaryHz = 60,
    [ValidateSet(60,120)][int]$SecondaryHz = 60,
    [ValidateRange(6,1800)][int]$Seconds = 10
)
. "$PSScriptRoot/common.ps1"
. "$PSScriptRoot/compositor.ps1"
. "$PSScriptRoot/idle.ps1"
Assert-SkyDevice $Serial
if ($Single -and $Cycle) { throw 'A secondary lifecycle test needs two displays.' }
function Invoke-LabShell([string[]]$Arguments) {
    Invoke-SkyCommand $adb (@('-s',$Serial,'shell') + $Arguments)
}
function Assert-LabIdle {
    $powerLines = @(Invoke-LabShell @('dumpsys power | grep mWakefulness='))
    if (Test-LabSleeping $powerLines ($Storage -and -not $Run)) { return }
    $resolvedHome = (Invoke-LabShell @('cmd package resolve-activity --brief -a android.intent.action.MAIN -c android.intent.category.HOME') | Select-Object -Last 1)
    $report = @(Invoke-LabShell @('dumpsys window displays | grep -e mCurrentFocus= -e mFocusedApp= -e mTopFullscreenOpaqueWindowState='))
    if ($report -cmatch '^\s*mCurrentFocus=null\s*$') {
        $resumed = @(Invoke-LabShell @('dumpsys activity activities | grep topResumedActivity='))
        Assert-LabPairedHome $resolvedHome $report $resumed
        return
    }
    $windows = @($report | Where-Object { $_ -cnotmatch '^\s*mTopFullscreenOpaqueWindowState=' })
    Assert-LabHomeFocus $resolvedHome $windows (-not $Single -and -not $Storage -and ($Run -or $CheckIdle))
}
if ($CheckIdle) {
    Assert-LabIdle
    'Ready for measurement.'
    return
}
if (-not $Install -and -not $Run -and -not $Storage) { throw 'Specify -Install, -Run or -Storage.' }
if (($Storage -and $Run) -or (-not $Storage -and $Repeat -ne 1)) {
    throw 'Run -Storage separately from -Run. Only storage measurements support -Repeat.'
}
if (-not (Test-Path -LiteralPath $apk)) { throw 'Build the lab first.' }
$null = Invoke-SkyCommand "$buildTools/apksigner.bat" @('verify',$apk)
$identity = Invoke-SkyCommand "$buildTools/aapt.exe" @('dump','badging',$apk)
if (-not ($identity -like "package: name='$package' versionCode='1'*") -or
    -not ($identity -eq "native-code: 'arm64-v8a'") -or ($identity -like 'uses-permission*')) {
    throw 'Unexpected lab package.'
}
if ($Install) {
    Assert-LabIdle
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
if ($Storage) {
    # No Activity, app data path, input file or caller-supplied payload.
    for ($i = 1; $i -le $Repeat; $i++) {
        Assert-LabIdle
        $response = Invoke-LabShell @('am','broadcast','--user','current','--include-stopped-packages',
            '-n',"$package/.SaveProbeReceiver")
        $result = @($response -match '^Broadcast completed: result=')
        if ($result.Count -ne 1 -or $result[0] -notmatch '^Broadcast completed: result=2101, data="(sky_saves_v1 initial_us=[1-9]\d* update_us=[1-9]\d* restore_us=[1-9]\d* total_us=[1-9]\d*)"$') {
            $code = if ($result.Count -eq 1 -and $result[0] -match 'result=(-?\d+)') { $Matches[1] } else { 'unknown' }
            throw "Private storage probe failed. Result $code."
        }
        "run=$i $($Matches[1])"
    }
    return
}
if (-not $Run) { return }
$runId = [guid]::NewGuid().ToString('N').Substring(0,12)
$tag = "SkyLab$runId"
Assert-LabIdle
# The Activity handles only synthetic input and removes its own task at the end.
Invoke-LabShell @('am','start','-W','-n',"$package/.LabActivity",
    '--es','run',$runId,'--ei','seconds',"$Seconds",'--ei','primaryHz',"$PrimaryHz",'--ei','secondaryHz',"$SecondaryHz",
    '--ez','cycle',$Cycle.ToString().ToLowerInvariant(),'--ez','single',$Single.ToString().ToLowerInvariant(),
    '--ez','recreate',$Recreate.ToString().ToLowerInvariant(),'--ez','inputs','true')
$seen = @{}
$watch = [Diagnostics.Stopwatch]::StartNew()
$nextMemory = 3
$maxGap = 0
$lastPoll = 0
# Collect only this lab's named surfaces. One adb call minimizes host scheduling gaps.
$collect = @'
dumpsys SurfaceFlinger --list | while IFS= read -r layer; do
    case "$layer" in
        'SurfaceView[org.skyfoundation.probe/Secondary](BLAST)#'*|'SurfaceView[org.skyfoundation.probe/org.skyfoundation.probe.LabActivity](BLAST)#'*)
            echo "LAB_LAYER=$layer"
            dumpsys SurfaceFlinger --latency "$layer"
            ;;
    esac
done
'@
$collect = $collect.Replace("`r","")
do {
    Start-Sleep -Milliseconds 225
    $log = @(Invoke-SkyCommand $adb @('-s',$Serial,'logcat','-d','-v','epoch',"${tag}:I",'*:S') | Where-Object { $_ -match $tag })
    if (($log -match 'interrupted by input').Count) { throw 'Lab stopped on input.' }
    if (($log -match 'end ticks=').Count -and ($log[-1] -match ' destroy$')) { break }
    if ($SampleMemory -and $watch.Elapsed.TotalSeconds -gt $nextMemory) {
        $nextMemory = $watch.Elapsed.TotalSeconds + 10
        $mem = Invoke-LabShell @("dumpsys meminfo -s $package")
        $mem | Where-Object { $_ -match 'TOTAL PSS:|^\s*Graphics:|^\s*Native Heap:' }
    }
    $now = $watch.Elapsed.TotalMilliseconds
    $maxGap = [Math]::Max([double]$maxGap, $now - $lastPoll)
    $lastPoll = $now
    $rows = [Collections.Generic.List[string]]::new()
    $layer = $null
    foreach ($line in (Invoke-LabShell @($collect))) {
        if ($line -match '^LAB_LAYER=(.+)$') {
            if ($layer) { Add-LabFrameWindow $seen $layer $rows.ToArray() }
            $layer = $Matches[1]
            $rows.Clear()
        } else {
            $rows.Add($line)
        }
    }
    if ($layer) { Add-LabFrameWindow $seen $layer $rows.ToArray() }
} while ($watch.Elapsed.TotalSeconds -lt ($Seconds + 14))
$log
"max_poll_ms=$([Math]::Round($maxGap))"
Format-LabFrameSeries $seen
foreach ($line in $log) {
    if ($line -match '(?:pause|end) ticks=(\d+) elapsed_ns=(\d+)') {
        $actual = [long]$Matches[1]
        $expected = [decimal]::Floor([decimal]$Matches[2] * 33513982 / 560190 / 1000000000)
        if ($actual -ne $expected) { throw "Nominal clock mismatch. Expected $expected, found $actual." }
    }
}
if (-not ($log -match 'end ticks=') -or -not ($log[-1] -match ' destroy$') -or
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
