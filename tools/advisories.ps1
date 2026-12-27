#requires -Version 7.3
# Local OSV comparison. Only the public crates.io archive is fetched on request.
# The list of project packages, source files and local paths never leaves the host.
param([switch]$Refresh, [switch]$SelfTest)
$ErrorActionPreference = 'Stop'
Set-Location -LiteralPath (Join-Path $PSScriptRoot '..')

function Test-SkyRange([semver]$Version, $Range) {
    if ($Range.type -cne 'SEMVER') { throw "Review unsupported OSV range $($Range.type)" }
    $open = $false
    foreach ($event in $Range.events) {
        if ($null -ne $event.introduced) {
            if ($open) { throw 'Unexpected overlapping OSV ranges' }
            $start = if ($event.introduced -eq '0') { $null } else { [semver]$event.introduced }
            $open = $true
            continue
        }
        if (-not $open) { throw 'Unpaired OSV boundary' }
        $within = ($null -eq $start -or $Version -ge $start)
        if ($event.fixed) { $within = $within -and $Version -lt [semver]$event.fixed }
        elseif ($event.last_affected) { $within = $within -and $Version -le [semver]$event.last_affected }
        elseif ($event.limit) { $within = $within -and $Version -lt [semver]$event.limit }
        else { throw 'Unrecognized OSV boundary' }
        if ($within) { return $true }
        $open = $false
    }
    return $open -and ($null -eq $start -or $Version -ge $start)
}

if ($SelfTest) {
    $fixture = @{type='SEMVER';events=@(@{introduced='0'},@{fixed='0.5.0'},@{introduced='1.0.0'},@{last_affected='1.2.0'},@{introduced='3.0.0'})}
    foreach ($v in '0.1.0','0.5.0-rc.1','1.0.0','1.2.0','3.0.0+build.9') {
        if (-not (Test-SkyRange $v $fixture)) { throw "Missed $v" }
    }
    foreach ($v in '0.5.0','0.6.1','1.2.1','2.1.4') {
        if (Test-SkyRange $v $fixture) { throw "Unexpected match $v" }
    }
    'OSV boundary checks passed.'
    return
}

$directory = Join-Path $PWD 'target/evidence'
$file = Join-Path $directory 'crates-osv.zip'
if ($Refresh) {
    $null = New-Item -ItemType Directory -Force -Path $directory
    Invoke-WebRequest -Uri 'https://storage.googleapis.com/osv-vulnerabilities/crates.io/all.zip' -OutFile "$file.tmp" -TimeoutSec 120
    $candidate = [IO.Compression.ZipFile]::OpenRead("$file.tmp")
    try { if ($candidate.Entries.Count -eq 0) { throw 'Empty database.' } }
    finally { $candidate.Dispose() }
    [IO.File]::Move("$file.tmp",$file,$true)
}
if (-not (Test-Path -LiteralPath $file)) { throw 'Run with -Refresh to download the public OSV data.' }
$meta = cargo metadata --format-version 1 --offline --locked | ConvertFrom-Json
if ($LASTEXITCODE -ne 0) { throw 'Fetch the locked dependencies first.' }
$registry = @($meta.packages | Where-Object source)
$versions = @{}
foreach ($crate in $registry) {
    if ($crate.source -ne 'registry+https://github.com/rust-lang/crates.io-index') { throw 'Non-registry source needs manual inspection.' }
    $versions[$crate.name] = @($versions[$crate.name]) + $crate.version
}
$archive = [IO.Compression.ZipFile]::OpenRead($file)
$reviewed = 0
$records = $archive.Entries.Count
try {
    $hits = @(foreach ($entry in $archive.Entries) {
        if ($entry.Length -gt 4MB -or -not $entry.Name.EndsWith('.json')) { throw 'Unexpected record.' }
        $reader=[IO.StreamReader]::new($entry.Open())
        try { $item=$reader.ReadToEnd() | ConvertFrom-Json -AsHashtable -Depth 64 }
        finally { $reader.Dispose() }
        if ($item.withdrawn) { continue }
        foreach ($affected in $item.affected) {
            $name=$affected.package.name
            if ($affected.package.ecosystem -cne 'crates.io' -or -not $versions.ContainsKey($name)) { continue }
            $reviewed++
            foreach ($v in $versions[$name]) {
                if (-not $v) { continue }
                if (-not $affected.ranges -and -not $affected.versions) { throw "Missing range for $name" }
                $hit = $v -cin $affected.versions
                foreach ($range in $affected.ranges) {
                    if (Test-SkyRange $v $range) { $hit=$true }
                }
                if ($hit) { "$name $v $($item.id)" }
            }
        }
    })
} finally { $archive.Dispose() }
if ($records -eq 0 -or $reviewed -eq 0) { throw 'Check archive schema or package set.' }
"OSV records=$records candidate_entries=$reviewed packages=$($registry.Count) matches=$($hits.Count) data_utc=$((Get-Item $file).LastWriteTimeUtc.ToString('o'))"
if ($hits.Count) { $hits; throw 'Review matching advisories.' }
