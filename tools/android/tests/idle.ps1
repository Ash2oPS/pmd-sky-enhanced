# Synthetic output only. No device, package, process or activity is contacted.
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
. "$PSScriptRoot/../idle.ps1"

$awake = '  mWakefulness=Awake'
$asleep = 'mWakefulness=Asleep'
$resolved = 'org.example.launcher/.Home'
$first = @(
    '  mCurrentFocus=Window{f0 u0 org.example.launcher/org.example.launcher.Home}'
    '  mFocusedApp=ActivityRecord{a0 u0 org.example.launcher/.Home t1}'
)
$second = @(
    'mCurrentFocus=Window{f1 u0 com.android.launcher3/.secondarydisplay.SecondaryDisplayLauncher}'
    'mFocusedApp=ActivityRecord{a1 u0 com.android.launcher3/.secondarydisplay.SecondaryDisplayLauncher t2}'
)
$other = @(
    'mCurrentFocus=Window{f2 u0 org.other/.Player}'
    'mFocusedApp=ActivityRecord{a2 u0 org.other/.Player t3}'
)
$main = 'fr.nacre.launcher/.MainActivity'
$upper = @(
    '  mCurrentFocus=Window{f3 u0 fr.nacre.launcher/fr.nacre.launcher.MainActivity}'
    '  mFocusedApp=ActivityRecord{a3 u0 fr.nacre.launcher/.MainActivity} t12}'
)
$lower = @(
    '  mCurrentFocus=Window{f4 u0 fr.nacre.launcher/.LowerActivity}'
    '  mFocusedApp=ActivityRecord{a4 u0 fr.nacre.launcher/.LowerActivity} t13}'
)
$both = $lower + $upper
$opaqueMain = $upper[0].Replace('mCurrentFocus=', 'mTopFullscreenOpaqueWindowState=')
$opaqueLower = $lower[0].Replace('mCurrentFocus=', 'mTopFullscreenOpaqueWindowState=')
$lowerNoFocus = @('mCurrentFocus=null', $lower[1], $opaqueLower)
$mainFocused = $upper + $opaqueMain
$report = $lowerNoFocus + $mainFocused
$resumed = @($upper[1], $lower[1]).Replace('mFocusedApp=', 'topResumedActivity=')
$accepted = @(
    { Assert-LabPairedHome $main $report $resumed }
    { Assert-LabPairedHome $main ($mainFocused + $lowerNoFocus) $resumed }
    { if (Test-LabSleeping @($awake) $false) { throw 'Awake bypassed the launcher.' } }
    { if (Test-LabSleeping @($awake) $true) { throw 'Awake storage bypassed the launcher.' } }
    { if (!(Test-LabSleeping @($asleep) $true)) { throw 'Sleeping storage was rejected.' } }
    { Assert-LabHomeFocus $resolved $first $false }
    { Assert-LabHomeFocus $resolved ($second + $first) $true }
    { Assert-LabHomeFocus $resolved ($first + $first.Replace('f0 ', 'f5 ').Replace('a0 ', 'a5 ')) $true }
    { Assert-LabHomeFocus $main $upper $false }
    { Assert-LabHomeFocus $main $both $true }
    { Assert-LabHomeFocus $main $both $false }
    { Assert-LabHomeFocus 'fr.nacre.launcher/fr.nacre.launcher.MainActivity' ($upper + $lower) $true }
)
foreach ($case in $accepted) { & $case }

$rejections = @(
    { Assert-LabPairedHome $resolved $report $resumed }
    { Assert-LabPairedHome $main $report @() }
    { Assert-LabPairedHome $main $report $resumed.Replace('a3 ', 'a7 ') }
    { Assert-LabPairedHome $main $report $resumed.Replace('a4 ', 'a7 ') }
    { Assert-LabPairedHome $main $report.Replace('LowerActivity', 'Settings') $resumed }
    { Assert-LabPairedHome $main $report.Replace('f4 u0', 'f4 u1') $resumed }
    { Assert-LabPairedHome $main $report.Replace('f4 u0', 'f3 u0') $resumed }
    { Assert-LabPairedHome $main $report.Replace('t13}', 't12}') $resumed.Replace('t13}', 't12}') }
    { Assert-LabPairedHome $main ($report + $other) $resumed }
    { Assert-LabPairedHome $main ($lowerNoFocus + @('mCurrentFocus=null', $upper[1], $opaqueMain)) $resumed }
    { Assert-LabPairedHome $main ($lowerNoFocus + @($upper[0], $upper[1], $opaqueLower)) $resumed }
    { Assert-LabPairedHome $main @('mCurrentFocus=null', $lower[1], $opaqueMain, $upper[0], $upper[1], $opaqueMain) $resumed }
    { Test-LabSleeping @() $true }
    { Test-LabSleeping @($awake, $asleep) $true }
    { Test-LabSleeping @('mWakefulness=Dozing') $true }
    { Test-LabSleeping @($asleep) $false }
    { Assert-LabHomeFocus $resolved @() $false }
    { Assert-LabHomeFocus $resolved $first $true }
    { Assert-LabHomeFocus $resolved ($first + $first) $true }
    { Assert-LabHomeFocus $resolved $second $false }
    { Assert-LabHomeFocus $resolved ($first + $other) $true }
    { Assert-LabHomeFocus $resolved ($first + $second.Replace('SecondaryDisplayLauncher', 'Settings')) $true }
    { Assert-LabHomeFocus $resolved $first.Replace('.Home', '.Settings') $false }
    { Assert-LabHomeFocus $resolved ($first + $second.Replace('u0 ', 'u1 ')) $true }
    { Assert-LabHomeFocus $main $upper $true }
    { Assert-LabHomeFocus $main $lower $false }
    { Assert-LabHomeFocus $main $both.Replace('LowerActivity', 'MainActivity') $true }
    { Assert-LabHomeFocus $main ($upper + @($lower[0], 'mFocusedApp=null')) $false }
    { Assert-LabHomeFocus $main ($upper + @('mCurrentFocus=null', $lower[1])) $false }
    { Assert-LabHomeFocus $main ($both + $other) $true }
    { Assert-LabHomeFocus $main ($upper + $other) $false }
    { Assert-LabHomeFocus $main ($upper + $second) $true }
    { Assert-LabHomeFocus $resolved ($first + $lower) $true }
    { Assert-LabHomeFocus 'fr.nacre.launcher/.LowerActivity' $lower $false }
    { Assert-LabHomeFocus 'fr.nacre.launcher/.Settings' $upper.Replace('MainActivity', 'Settings') $false }
    { Assert-LabHomeFocus $main $both.Replace('LowerActivity', 'LowerActivityExtra') $true }
    { Assert-LabHomeFocus $main $both.Replace('LowerActivity', 'lowerActivity') $true }
    { Assert-LabHomeFocus $main $both.Replace('LowerActivity', 'Settings') $true }
    { Assert-LabHomeFocus $main $both.Replace('fr.nacre.launcher/', 'fr.nacre.launcher.copy/') $true }
    { Assert-LabHomeFocus $main $both.Replace('f4 u0', 'f3 u0') $true }
    { Assert-LabHomeFocus $main $both.Replace('a4 u0', 'a3 u0') $true }
    { Assert-LabHomeFocus $main $both.Replace('a4 u0', 'a4 u1') $true }
    { Assert-LabHomeFocus $main ($lower.Replace('u0 ', 'u1 ') + $upper) $true }
    { Assert-LabHomeFocus $main $both.Replace('} t13}', '} t13 f}}') $true }
    { Assert-LabHomeFocus $main $both.Replace('} t13}', '} t13 isExiting}') $true }
    { Assert-LabHomeFocus $main $both.Replace('} t13}', '} t-1}') $true }
    { Assert-LabHomeFocus $main @($lower[0], $upper[0]) $false }
    { Assert-LabHomeFocus $main @($lower[0], $upper[1], $upper[0], $lower[1]) $true }
    { Assert-LabHomeFocus $main @($lower[0], $other[1], $upper[0], $upper[1]) $true }
    { Assert-LabHomeFocus $main @($lower[1], $lower[0], $upper[0], $upper[1]) $true }
    { Assert-LabHomeFocus $main ($upper + 'mCurrentFocus=null') $false }
    { Assert-LabHomeFocus $main @('mCurrentFocus=null', $upper[1]) $false }
    { Assert-LabHomeFocus $main @($upper[0], 'mFocusedApp=null') $false }
    { Assert-LabHomeFocus $main @('mCurrentFocus=Window{cd u0 NotificationShade}', $upper[1]) $false }
    { Assert-LabHomeFocus $main @('mCurrentFocus=Window{cd u0 com.android.systemui/.Dialog}', $upper[1]) $false }
    { Assert-LabHomeFocus $main @($upper[0], 'mFocusedApp=ActivityRecord{ae u0 com.android.systemui/.Dialog} t9}') $false }
)
foreach ($case in $rejections) {
    try { $null = & $case } catch {
        # Parameter binding, missing commands and test bugs cannot count as a denial.
        if ($_.Exception.GetType() -ne [System.Management.Automation.RuntimeException]) { throw }
        continue
    }
    throw "Unexpected idle authorization: $case"
}
"Idle self-test passed. $($accepted.Count) accepted and $($rejections.Count) rejected."
