param([switch]$SelfTest)

# Pure checks. An unrecognized dump must never authorize a launch.
function Test-LabSleeping([string[]]$Power, [bool]$StorageOnly) {
    if ($Power.Count -ne 1 -or $Power[0] -cnotmatch '^\s*mWakefulness=(Awake|Asleep)\s*$') {
        throw 'Cannot establish a unique power state.'
    }
    if ($Matches[1] -ceq 'Awake') { return $false }
    if ($StorageOnly) { return $true }
    throw 'Waiting for the launcher while awake. No Activity started.'
}

function Resolve-LabComponent([string]$Component) {
    if ($Component -cnotmatch '^([A-Za-z0-9_]+(?:\.[A-Za-z0-9_]+)+)/(\.?[A-Za-z0-9_$]+(?:\.[A-Za-z0-9_$]+)*)$') {
        throw 'Cannot identify a window component.'
    }
    $pkg, $class = $Matches[1], $Matches[2]
    if ($class.StartsWith('.')) { $class = $pkg + $class }
    return "$pkg/$class"
}

function Assert-LabHomeFocus([string]$Resolved, [string[]]$Windows, [bool]$Dual) {
    $primary = Resolve-LabComponent $Resolved.Trim()
    $secondary = Resolve-LabComponent 'com.android.launcher3/.secondarydisplay.SecondaryDisplayLauncher'
    if (!$Windows.Count -or ($Dual -and $Windows.Count -lt 2)) {
        throw 'Missing display focus. No Activity started.'
    }
    $seen = @{}
    $hasPrimary = $false
    foreach ($line in $Windows) {
        if ($line -cnotmatch '^\s*mCurrentFocus=Window\{([0-9a-fA-F]+) u([0-9]+) ([^\s{}]+)\}\s*$') {
            throw 'Cannot identify focus on every display.'
        }
        $id, $userId, $component = $Matches[1], $Matches[2], $Matches[3]
        if ($seen.ContainsKey($id) -or ($seen.Count -and $userId -ne $owner)) {
            throw 'Ambiguous display focus.'
        }
        $owner = $userId
        $seen[$id] = $true
        $current = Resolve-LabComponent $component
        if ($current -ceq $primary) { $hasPrimary = $true }
        elseif ($current -cne $secondary) { throw 'Waiting for the launcher on every display.' }
    }
    if (!$hasPrimary) { throw 'The resolved home activity is not in focus.' }
}

if ($SelfTest) {
    $awake = '  mWakefulness=Awake'
    $asleep = 'mWakefulness=Asleep'
    $resolved = 'org.example.launcher/.Home'
    $first = '  mCurrentFocus=Window{f0 u0 org.example.launcher/org.example.launcher.Home}'
    $second = 'mCurrentFocus=Window{f1 u0 com.android.launcher3/.secondarydisplay.SecondaryDisplayLauncher}'
    if ((Test-LabSleeping @($awake) $false) -or !(Test-LabSleeping @($asleep) $true)) {
        throw 'Unexpected sleep policy.'
    }
    Assert-LabHomeFocus $resolved @($first) $false
    Assert-LabHomeFocus $resolved @($second, $first) $true
    Assert-LabHomeFocus $resolved @($first, "mCurrentFocus=Window{f2 u0 $resolved}") $true
    $rejections = @(
        { Test-LabSleeping @() $true }
        { Test-LabSleeping @($awake, $asleep) $true }
        { Test-LabSleeping @('mWakefulness=Dozing') $true }
        { Test-LabSleeping @($asleep) $false }
        { Assert-LabHomeFocus $resolved @() $false }
        { Assert-LabHomeFocus $resolved @($first) $true }
        { Assert-LabHomeFocus $resolved @($first, $first) $true }
        { Assert-LabHomeFocus $resolved @($second) $false }
        { Assert-LabHomeFocus $resolved @($first, 'mCurrentFocus=null') $false }
        { Assert-LabHomeFocus $resolved @($first, 'mCurrentFocus=Window{fd u0 org.other/.Player}') $true }
        { Assert-LabHomeFocus $resolved @($first, 'mCurrentFocus=Window{fd u0 com.android.launcher3/.Settings}') $true }
        { Assert-LabHomeFocus $resolved @('mCurrentFocus=Window{fc u0 org.example.launcher/.Settings}') $false }
        { Assert-LabHomeFocus $resolved @($first, $second.Replace('u0 ', 'u1 ')) $true }
    )
    foreach ($case in $rejections) {
        try { $null = & $case } catch { continue }
        throw "Unexpected idle authorization: $case"
    }
    "Idle self-test passed. 5 accepted and $($rejections.Count) rejected."
}
