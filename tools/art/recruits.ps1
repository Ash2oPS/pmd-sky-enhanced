#requires -Version 7.3
# Build an offline team pack. Never fetch artwork or change an installed profile.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$Source,
    [Parameter(Mandatory)][ValidateCount(1,4)][string[]]$Team,
    [Parameter(Mandatory)][ValidatePattern('\A[A-Za-z0-9_-]{1,48}\z')][string]$SetName
)
Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
$utf8 = [Text.UTF8Encoding]::new($false,$true)

function Assert-LocalPath([string]$Path, [switch]$File) {
    $current = [IO.Path]::GetPathRoot($Path)
    if (!$current -or $current -match '^[\\/]{2}' -or
        [IO.DriveInfo]::new($current).DriveType -eq [IO.DriveType]::Network) {
        throw 'Expected a local drive.'
    }
    foreach ($part in $Path.Substring($current.Length).Split([IO.Path]::DirectorySeparatorChar)) {
        if (!$part) { continue }
        $current = [IO.Path]::Combine($current,$part)
        try { $attributes = [IO.File]::GetAttributes($current) }
        catch { throw 'Required file or folder missing or inaccessible.' }
        if ($attributes -band [IO.FileAttributes]::ReparsePoint) {
            throw 'Links and junctions are not supported.'
        }
    }
    if ($File) {
        if (![IO.File]::Exists($Path)) { throw 'Required file missing.' }
    } elseif (![IO.Directory]::Exists($Path)) { throw 'Required folder missing.' }
}

function Write-NewTable([string]$Path, [string[]]$Rows) {
    $bytes = $utf8.GetBytes(($Rows -join "`n") + "`n")
    $file = [IO.File]::Open($Path, [IO.FileMode]::CreateNew, [IO.FileAccess]::Write, [IO.FileShare]::None)
    try { $file.Write($bytes) } finally { $file.Dispose() }
}

$project = [IO.Path]::GetFullPath("$PSScriptRoot/../..")
$sourceRoot = [IO.Path]::GetFullPath($Source,$PWD.Path)
Assert-LocalPath $sourceRoot
$tracker = Join-Path $sourceRoot 'tracker.json'
$plan = Join-Path $project 'tools/balance/families.json'
$destination = Join-Path $project 'private'
$target = Join-Path $project 'target'
$output = Join-Path $destination "recruits-$SetName"
Assert-LocalPath $project
Assert-LocalPath $plan -File
foreach ($dir in $destination,$target) {
    if (![IO.Directory]::Exists($dir)) { $null = New-Item -ItemType Directory -Path $dir }
    Assert-LocalPath $dir
}
if (Test-Path -LiteralPath $output) { throw 'Choose a new set name.' }
$db = $null
if (Test-Path -LiteralPath $tracker) {
    Assert-LocalPath $tracker -File
    if ([IO.FileInfo]::new($tracker).Length -gt 64MB) { throw 'Tracker exceeds 64 MiB.' }
    $db = [IO.File]::ReadAllText($tracker,$utf8) | ConvertFrom-Json -AsHashtable -Depth 40
    if ($db -isnot [Collections.IDictionary]) { throw 'Expected a SpriteCollab tracker.' }
}
$design = [IO.File]::ReadAllText($plan,$utf8) | ConvertFrom-Json -AsHashtable
$catalog = [ordered]@{}
$assignments = for ($i=0; $i -lt $Team.Count; $i++) {
    $selected = @($design.families.forms | Where-Object { $_.name -ceq $Team[$i] })
    if ($selected.Count -ne 1) { throw "Unknown or ambiguous team member at position $($i+1)." }
    $form = $selected[0]
    $dex = [int]$form.dex
    $primary = [int]$form.primary
    if ($dex -lt 493 -or $dex -gt 1025 -or $primary -notin 537..551) { throw 'Invalid form identity.' }
    $id = '{0:D4}' -f $dex
    $folder = $id
    if ($form.Contains('variant')) {
        # 0000 is the base branch (including shiny derivatives), never a sibling form.
        if ($null -eq $db -or $db[$id] -isnot [Collections.IDictionary]) { throw "Missing tracker entry for $id." }
        $groups = $db[$id]['subgroups']
        if ($groups -isnot [Collections.IDictionary]) { throw "Missing variants for $id." }
        $keys = @($groups.Keys | Where-Object {
            $_ -cne '0000' -and $groups[$_] -is [Collections.IDictionary] -and
                $groups[$_]['name'] -is [string] -and $groups[$_]['name'] -ceq $form.variant
        })
        if ($keys.Count -ne 1 -or $keys[0] -cnotmatch '\A[0-9]{4}\z') {
            throw "Unknown or ambiguous variant for $id."
        }
        $folder = "$id/$($keys[0])"
    }
    foreach ($asset in 'portrait/Normal.png','portrait/credits.txt','sprite/AnimData.xml','sprite/credits.txt') {
        $area,$leaf = $asset.Split('/')
        Assert-LocalPath (Join-Path $sourceRoot "$area/$folder/$leaf") -File
    }
    # Repeated members share a single catalog entry but retain separate party positions.
    $row = "$dex`t$primary`t1`t$folder"
    if ($catalog.Contains("$primary") -and $catalog["$primary"] -cne $row) {
        throw 'Two forms claim the same primary.'
    }
    $catalog["$primary"] = $row
    "$($i+1)`t$dex`t$primary"
}

$work = Join-Path $target ('recruits-' + [Guid]::NewGuid().ToString('N'))
$null = New-Item -ItemType Directory -Path $work
$stage = Join-Path $work 'set'
$art = Join-Path $stage 'art'
$null = New-Item -ItemType Directory -Path $stage
$null = New-Item -ItemType Directory -Path $art
$table = Join-Path $work 'catalog.tsv'
Write-NewTable $table $catalog.Values
# Same JDK discovery as android/common.ps1 without changing location or requiring the SDK.
$jdk = $env:JAVA_HOME
if (!$jdk -and $IsWindows) {
    $jdk = Get-ChildItem "$env:ProgramFiles/Unity/Hub/Editor/*/Editor/Data/PlaybackEngines/AndroidPlayer/OpenJDK" -Directory -ErrorAction SilentlyContinue |
        Sort-Object FullName -Descending | Select-Object -First 1 -ExpandProperty FullName
}
$javac = if ($jdk) { Join-Path $jdk 'bin/javac' } else { 'javac' }
$java = if ($jdk) { Join-Path $jdk 'bin/java' } else { 'java' }
& $javac -encoding UTF-8 --release 17 -proc:none -classpath $work -d $work "$PSScriptRoot/PackFaces.java" "$PSScriptRoot/PackMotions.java"
if ($LASTEXITCODE) { throw 'Cannot compile the artwork importers.' }
foreach ($kind in 'faces','motions') {
    $pack = Join-Path $art "$kind.sky"
    $class = if ($kind -eq 'faces') { 'PackFaces' } else { 'PackMotions' }
    $options = @()
    if ($kind -eq 'motions') { $options += '--team' }
    & $java '-Djava.awt.headless=true' -Xmx128m -cp $work $class $sourceRoot $table $pack @options
    if ($LASTEXITCODE) { throw "Failed to import $kind." }
    Assert-LocalPath $pack -File
    Assert-LocalPath "$pack.credits.txt" -File
}
Write-NewTable (Join-Path $art 'team.tsv') $assignments
# Publish the complete set in one rename. A competing writer cannot be overwritten.
Assert-LocalPath $stage
Assert-LocalPath $destination
[IO.Directory]::Move($stage,$output)
Write-Output "members=$($Team.Count) forms=$($catalog.Count) set=recruits-$SetName"
