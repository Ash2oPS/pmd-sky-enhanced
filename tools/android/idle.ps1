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
    # This two-panel launcher does not declare SECONDARY_HOME. Bind the
    # observed lower activity to this exact resolved HOME and two panels.
    $pairedHome = $primary -ceq 'fr.nacre.launcher/fr.nacre.launcher.MainActivity'
    if (!$pairedHome -and $primary.StartsWith('fr.nacre.launcher/', [StringComparison]::Ordinal)) {
        throw 'Unrecognized home activity for the two-panel launcher.'
    }
    $secondary = if ($pairedHome) {
        Resolve-LabComponent 'fr.nacre.launcher/.LowerActivity'
    } else {
        Resolve-LabComponent 'com.android.launcher3/.secondarydisplay.SecondaryDisplayLauncher'
    }
    if (!$Windows.Count -or ($Windows.Count % 2) -or ($Dual -and $Windows.Count -lt 4) -or
        ($pairedHome -and $Windows.Count -gt 4)) {
        throw 'Missing display focus. No Activity started.'
    }
    $seen = @{}
    $apps = @{}
    $hasPrimary = $false
    # DisplayContent prints the current window then the focused app together.
    # ActivityRecord closes the component before the task on Android 13.
    for ($i = 0; $i -lt $Windows.Count; $i += 2) {
        if ($Windows[$i] -cnotmatch '^\s*mCurrentFocus=Window\{([0-9a-fA-F]+) u([0-9]+) ([^\s{}]+)\}\s*$') {
            throw 'Cannot identify focus on every display.'
        }
        $id, $userId, $component = $Matches[1], $Matches[2], $Matches[3]
        if ($seen.ContainsKey($id) -or ($seen.Count -and $userId -ne $owner)) {
            throw 'Ambiguous display focus.'
        }
        $owner = $userId
        $seen[$id] = $true
        $current = Resolve-LabComponent $component
        if ($Windows[$i + 1] -cnotmatch '^\s*mFocusedApp=ActivityRecord\{([0-9a-fA-F]+) u([0-9]+) ([^\s{}]+)\}? t[0-9]+\}\s*$') {
            throw 'Cannot identify the focused activity on every display.'
        }
        $appId, $appUser, $activity = $Matches[1], $Matches[2], $Matches[3]
        if ($apps.ContainsKey($appId) -or $appUser -cne $userId -or
            (Resolve-LabComponent $activity) -cne $current) {
            throw 'Window and activity focus are ambiguous.'
        }
        $apps[$appId] = $true
        if ($current -ceq $primary) {
            if ($pairedHome -and $hasPrimary) { throw 'Expected a distinct lower home activity.' }
            $hasPrimary = $true
        }
        elseif ($current -cne $secondary) { throw 'Waiting for the launcher on every display.' }
    }
    if (!$hasPrimary) { throw 'The resolved home activity is not in focus.' }
}

if ($SelfTest) { & "$PSScriptRoot/tests/idle.ps1" }
