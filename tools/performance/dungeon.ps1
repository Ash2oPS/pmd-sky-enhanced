#requires -Version 7.0
# CPU-only J04/J05/J07 subsets. Never open a save or a window.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$Image,
    [Parameter(Mandatory)][string]$ExpectedSha256,
    [Parameter(Mandatory)][string]$Inputs,
    [ValidateSet('both', 'light', 'normal')][string]$Route = 'both',
    [switch]$Smoke
)
Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
if (!$IsWindows) { throw 'Windows measurements only.' }
$root = (Resolve-Path "$PSScriptRoot/../..").Path
$cart = Join-Path $root 'private/game.nds'
$record = Get-Item -LiteralPath $Inputs
if ($ExpectedSha256 -cnotmatch '\A[0-9a-fA-F]{64}\z' -or
    [IO.Path]::GetFullPath($Image,$PWD.Path) -ne $cart -or
    (Get-Item -LiteralPath "$root/private").Attributes.HasFlag([IO.FileAttributes]::ReparsePoint) -or
    (Get-Item -LiteralPath $cart).Attributes.HasFlag([IO.FileAttributes]::ReparsePoint) -or
    $record.PSIsContainer -or $record.Attributes.HasFlag([IO.FileAttributes]::ReparsePoint) -or
    $record.Length -lt 1 -or $record.Length -gt 65535 -or
    (Get-FileHash -LiteralPath $cart).Hash -ne $ExpectedSha256) {
    throw 'Expected the checked local EU cartridge and a command record.'
}
if (Get-ChildItem Env: | Where-Object Name -Match '^(RUSTFLAGS|CARGO_ENCODED_RUSTFLAGS|CARGO_PROFILE_.+|CARGO_TARGET_.+_RUSTFLAGS)$') {
    throw 'Nonstandard compiler flags or profile overrides.'
}
$recordKey = (Get-FileHash -LiteralPath $record.FullName).Hash
$exe = cargo test --locked --offline --manifest-path "$root/Cargo.toml" --target-dir "$root/target/dungeon-profile" --release -p sky-nds --lib --no-run --message-format json |
    ForEach-Object { ConvertFrom-Json $_ } | Where-Object { $_.reason -eq 'compiler-artifact' -and $_.executable -and $_.target.name -eq 'sky_nds' } |
    ForEach-Object executable
if ($LASTEXITCODE -or @($exe).Count -ne 1) { throw 'Expected one release-test executable.' }
$build = (Get-FileHash -LiteralPath $exe).Hash
$keys = @{}
$groups = @{}

function Confirm-Effect([string]$Name, [string]$Key) {
    if ($keys.ContainsKey($Name) -and $keys[$Name] -cne $Key) { throw "Different effects at $Name." }
    $keys[$Name] = $Key
}

function Compare-Cost([long[]]$Base, [long[]]$Other) {
    if ($Base.Count -ne 5 -or $Other.Count -ne 5) { throw 'Incomplete measurement.' }
    $a = $Base | Sort-Object
    $b = $Other | Sort-Object
    if ($b[2] -le 1.15 * $a[2]) { return 'ok' }
    if ($b[0] -gt $a[4]) { return 'regression' }
    return 'review'
}

function Measure-Route([string]$Case, [string]$Mode, [int]$Round) {
    if ((Get-FileHash -LiteralPath $exe).Hash -ne $build) { throw 'Build changed.' }
    $info = [Diagnostics.ProcessStartInfo]::new($exe)
    $info.WorkingDirectory = $root
    $info.UseShellExecute = $false
    $info.CreateNoWindow = $true
    $info.RedirectStandardOutput = $true
    $info.RedirectStandardError = $true
    foreach ($key in @($info.Environment.Keys)) {
        if ($key -like 'SKY_*') { $null = $info.Environment.Remove($key) }
    }
    foreach ($arg in @('--ignored','--exact','machine::tests::dungeon_cost::private_dungeon_cost','--nocapture','--test-threads=1')) {
        $info.ArgumentList.Add($arg)
    }
    $info.Environment['SKY_COST_CASE'] = $Case
    $info.Environment['SKY_COST_MODE'] = $Mode
    $info.Environment['SKY_COST_OFFSET'] = [string](($Round * 53) % 251)
    $info.Environment['SKY_COST_IMAGE'] = $cart
    $info.Environment['SKY_COST_SHA'] = $ExpectedSha256
    $info.Environment['SKY_COST_INPUT'] = $record.FullName
    $watch = [Diagnostics.Stopwatch]::StartNew()
    $proc = [Diagnostics.Process]::Start($info)
    try {
        $read = $proc.StandardOutput.ReadToEndAsync()
        $errors = $proc.StandardError.ReadToEndAsync()
        $peak = 0L
        while (!$proc.WaitForExit(100)) {
            $proc.Refresh()
            if (!$proc.HasExited) { $peak = [math]::Max($peak,$proc.PeakWorkingSet64) }
        }
        $cpu = $proc.TotalProcessorTime.TotalMilliseconds
        $elapsed = $watch.ElapsedMilliseconds
        $output = $read.Result
        if ($proc.ExitCode -or $errors.Result -or !$peak -or $output -notmatch 'test result: ok\. 1 passed;') {
            throw "Incomplete $Case $Mode trial $Round."
        }
    } finally { $proc.Dispose() }

    $order = if ($Case -eq 'light') { 'entry','light' } else { 'entry','opening','stairs','bag','floors','scene','combat','exit' }
    $i = 0
    $results = [Collections.Generic.List[object]]::new()
    $row = $null
    foreach ($line in ($output -split '\r?\n')) {
        if ($line -cmatch 'cost stage=([a-z]+) frames=(\d+) median=(\d+) p95=(\d+) p99=(\d+) p999=(\d+) peak=(\d+) total=(\d+) misses=(\d+)$') {
            if ($row -or $i -ge $order.Count -or $Matches[1] -cne $order[$i]) { throw 'Unexpected stage.' }
            $row = [ordered]@{
                stage=$Matches[1]; frames=[int]$Matches[2]; p50=[long]$Matches[3]; p95=[long]$Matches[4]
                p99=[long]$Matches[5]; p999=[long]$Matches[6]; peak=[long]$Matches[7]
                total=[long]$Matches[8]; misses=[int]$Matches[9]
            }
        } elseif ($line -cmatch '^work nine=(\d+) seven=(\d+) cart=(\d+) blocks=(\d+) fallback=(\d+) compiled=(\d+) audits=(\d+) transfers=\[([\d, ]+)\]$') {
            $row.nine = [long]$Matches[1]
            $row.seven = [long]$Matches[2]
            $row.cart = [long]$Matches[3]
            $row.blocks = [long]$Matches[4]
            $row.fallback = [long]$Matches[5]
            $row.compiled = [long]$Matches[6]
            $row.audits = [int]$Matches[7]
            $row.transfers = [long[]]($Matches[8] -split ', ')
        } elseif ($line -cmatch '^meter slices=(\d+) samples=\[([\d, ]+)\] ns=\[([\d, ]+)\] busy=(\d+) ai=(\d+) ai_ns=(\d+) top5=(\d+)$') {
            $row.slices = [long]$Matches[1]
            $row.samples = [long[]]($Matches[2] -split ', ')
            $row.ns = [long[]]($Matches[3] -split ', ')
            $row.busy = [long]$Matches[4]
            $row.ai = [long]$Matches[5]
            $row.ai_ns = [long]$Matches[6]
            $row.top5 = [long]$Matches[7]
        } elseif ($line -cmatch '^effect stage=([a-z]+) key=([a-f0-9]{64})$') {
            if ($row.stage -cne $Matches[1] -or !$row.nine -or !$row.seven -or $row.p50 -le 0 -or
                ($row.blocks -eq 0) -ne ($Mode -eq 'interpreter') -or
                ($Mode -eq 'detail') -ne $row.Contains('samples') -or
                ($Mode -eq 'detail' -and ($row.samples.Count -ne 7 -or $row.ns.Count -ne 7 -or
                 $row.samples[6] -ne $row.frames * 192 -or $row.audits -ne [math]::Ceiling($row.frames/120)))) {
                throw 'Invalid measurement.'
            }
            Confirm-Effect $row.stage $Matches[2]
            $results.Add($row)
            $i++
            $row = $null
        }
    }
    if ($row -or $i -ne $order.Count) { throw 'Missing stages.' }
    Write-Host "checked $Case $Mode pass=$Round ms=$elapsed"
    return [ordered]@{route=$Case; mode=$Mode; pass=$Round; wall_ms=$elapsed; cpu_ms=$cpu; peak_bytes=$peak; stages=$results}
}

$routes = @('light','normal')
if ($Route -ne 'both') { $routes = @($Route.ToLowerInvariant()) }
$passes = if ($Smoke) { 1 } else { 5 }
$rows = @(
    foreach ($round in 1..$passes) {
        $modes = if ($round % 2) { 'base','detail','interpreter' } else { 'interpreter','detail','base' }
        foreach ($case in $routes) {
            foreach ($mode in $modes) { Measure-Route $case $mode $round }
        }
    }
)
if ((Get-FileHash -LiteralPath $cart).Hash -ne $ExpectedSha256 -or
    (Get-FileHash -LiteralPath $record.FullName).Hash -ne $recordKey -or
    (Get-FileHash -LiteralPath $exe).Hash -ne $build) { throw 'Inputs or executable changed.' }
if (!$Smoke) {
    foreach ($case in $routes) {
        $base = @($rows | Where-Object { $_.route -eq $case -and $_.mode -eq 'base' })
        foreach ($stage in $base[0].stages.stage) {
            $key = "$case.$stage"
            $series = @{}
            foreach ($mode in 'base','detail','interpreter') {
                $runs = $rows | Where-Object { $_.route -eq $case -and $_.mode -eq $mode }
                $series[$mode] = @($runs.stages | Where-Object stage -eq $stage | ForEach-Object p50)
            }
            $max = ($series.base | Measure-Object -Maximum).Maximum
            $fault = $series.base | ForEach-Object { $_ + $max }
            if ((Compare-Cost $series.base $fault) -ne 'regression' -or
                (Compare-Cost $series.base $series.base) -ne 'ok' -or
                (Compare-Cost @(10,10,10,10,14) @(12,12,12,12,12)) -ne 'review') {
                throw 'Invalid control.'
            }
            $groups[$key] = @{}
            foreach ($mode in 'detail','interpreter') {
                $groups[$key][$mode] = Compare-Cost $series.base $series[$mode]
            }
        }
    }
}
$folder = [IO.Directory]::CreateDirectory((Join-Path $root 'target/evidence'))
$file = Join-Path $folder.FullName ('dungeon-cost-' + [guid]::NewGuid().ToString('N') + '.json')
@{version=1; passes=$passes; comparisons=$groups; runs=$rows} | ConvertTo-Json -Depth 10 |
    Out-File -LiteralPath $file -Encoding utf8 -NoClobber
Write-Host "Verified $($rows.Count) runs. $([IO.Path]::GetFileName($file))"
