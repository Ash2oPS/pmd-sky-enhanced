#requires -Version 7.3
# Convert a local SpriteCollab tracker to the subset of forms verified on C2SP.
# No asset acquisition or network access. The source of a drawing is its local folder.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$Tracker,
    [Parameter(Mandatory)][string]$OutputPath,
    [switch]$Families
)
Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
$source = Get-Item -LiteralPath $Tracker -Force
if ($source -isnot [IO.FileInfo] -or $source.Length -gt 64MB -or $source.LinkType) {
    throw 'Expected a local metadata file of at most 64 MiB.'
}
$destination = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($OutputPath)
if ([IO.Path]::GetExtension($destination) -cne '.tsv') { throw 'Expected a new .tsv destination.' }
$db = [IO.File]::ReadAllText($source.FullName, [Text.UTF8Encoding]::new($false,$true)) |
    ConvertFrom-Json -AsHashtable -Depth 40
if ($db -isnot [Collections.IDictionary]) { throw 'Expected an object.' }

# The primary MD order differs from both national and tracker form order.
# Key zero of subgroups is a container, never the default drawing folder.
$others = @{
    201 = @{}; 351 = @{Snowy=380; Sunny=381; Rainy=382}; 352 = @{Purple=384}
    386 = @{Attack=419; Defense=420; Speed=421}
    412 = @{Sand=447; Trash=449}; 413 = @{Sand=450; Trash=452}
    421 = @{Sunshine=461}; 422 = @{East=462}; 423 = @{East=464}
    483 = @{Primal=552}; 487 = @{Origin=536}; 492 = @{Sky=535}
}
foreach ($n in 1..25) { $others[201][[string][char](65+$n)] = 201+$n }
$others[201]['Exclamation'] = 227
$others[201]['Question'] = 228

# Key the optional profile by real primary species. These are never a
# laboratory assignment to a party position, and never an implicit form 0.
$extra = @{}
if ($Families) {
    $design = Get-Content -Raw -Encoding utf8 -LiteralPath "$PSScriptRoot/../balance/families.json" |
        ConvertFrom-Json -AsHashtable
    $primaryKeys = [Collections.Generic.HashSet[int]]::new()
    foreach ($form in $design.families.forms) {
        $number = [int]$form.dex
        $primary = [int]$form.primary
        if ($number -notin 493..1025 -or $primary -notin 537..551 -or !$primaryKeys.Add($primary)) {
            throw 'Invalid additional species key.'
        }
        if (!$others.ContainsKey($number)) { $others[$number] = @{} }
        if ($form.Contains('variant')) {
            $others[$number].Add($form.variant, $primary)
        } else {
            $extra.Add($number, $primary)
        }
    }
    if ($primaryKeys.Count -ne 15 -or $extra.Count -ne 13) { throw 'Incomplete family roster.' }
}

function Get-PrimaryRecord([int]$Number) {
    switch ($Number) {
        412 { return 448 }
        413 { return 451 }
        422 { return 463 }
        423 { return 465 }
    }
    # Each entry starts a contiguous stretch after a form insertion.
    foreach ($pair in @(@(424,42),@(414,39),@(387,35),@(353,32),@(352,31),
                         @(252,28),@(202,27),@(1,0))) {
        if ($Number -ge $pair[0]) { return $Number + $pair[1] }
    }
    throw 'Unknown national number.'
}

$records = [Collections.Generic.List[string]]::new()
function Add-CatalogEntry([int]$National, [int]$Primary, [int]$Rank, [string]$Folder) {
    if ($Folder -cnotmatch '^[0-9]{4}(/[0-9]{4}){0,7}$' -or $records.Count -ge 20000) {
        throw 'Invalid form path or too many rows.'
    }
    $records.Add("$National`t$Primary`t$Rank`t$Folder")
}

$numbers = (1..492) + @($extra.Keys | Sort-Object)
foreach ($national in $numbers) {
    $id = '{0:D4}' -f $national
    if (!$db.Contains($id)) { continue }
    $forms = $db[$id]['subgroups']
    if ($forms -isnot [Collections.IDictionary]) { throw 'Invalid tracker groups.' }
    $default = if ($extra.ContainsKey($national)) { $extra[$national] } else { Get-PrimaryRecord $national }
    Add-CatalogEntry $national $default 1 $id
    foreach ($key in ($forms.Keys | Sort-Object -CaseSensitive)) {
        if ($key -cnotmatch '^[0-9]{4}$') { throw 'Invalid tracker path.' }
        $name = $forms[$key]['name']
        if ($name -isnot [string]) { throw 'Invalid form label.' }
        if ($key -ceq '0000') {
            # Shiny is distinct from Altcolor. Only the dedicated Celebi record matches.
            if ($national -eq 251 -and $forms[$key]['subgroups']['0001']['name'] -ceq 'Shiny') {
                Add-CatalogEntry 251 279 1 "$id/0000/0001"
            }
            continue
        }
        $primary = $default
        $rank = 1
        if ($name -cmatch '^(?:(?<form>[A-Za-z]+)_)?(?<variant>Alternate[0-9]*|Alt[Cc]olor[0-9]*)$') {
            $name = [string]$Matches['form']
            $rank = if ($Matches['variant'].StartsWith('Alternate')) { 3 } else { 2 }
        } elseif (!$name) { continue }
        if ($name) {
            if (!$others.ContainsKey($national) -or $name -cnotin $others[$national].Keys) { continue }
            $primary = $others[$national][$name]
        }
        Add-CatalogEntry $national $primary $rank "$id/$key"
    }
}
if ($records.Count -eq 0) { throw 'No supported species.' }
$bytes = [Text.UTF8Encoding]::new($false).GetBytes(($records -join "`n")+"`n")
$file = [IO.File]::Open($destination, [IO.FileMode]::CreateNew, [IO.FileAccess]::Write, [IO.FileShare]::None)
try { $file.Write($bytes) } finally { $file.Dispose() }
Write-Output "catalog_rows=$($records.Count)"
