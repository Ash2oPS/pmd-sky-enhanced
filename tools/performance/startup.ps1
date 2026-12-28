# Windows / PowerShell 7. Benchmarks only the private five-frame startup prefix.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$Image,
    [Parameter(Mandatory)][string]$ExpectedSha256,
    [switch]$IncludeStrict,
    [switch]$ReuseBuild
)
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$root = (Resolve-Path "$PSScriptRoot/../..").Path
$path = Join-Path $root 'private/game.nds'
if ($ExpectedSha256 -cnotmatch '\A[0-9a-fA-F]{64}\z' -or
    [IO.Path]::GetFullPath($Image,$PWD.Path) -ne $path -or
    ((Get-Item -LiteralPath "$root/private").Attributes -band [IO.FileAttributes]::ReparsePoint) -or
    ((Get-Item -LiteralPath $path).Attributes -band [IO.FileAttributes]::ReparsePoint)) {
    throw 'Expected the regular local image and its SHA-256.'
}
if (Get-ChildItem Env: | Where-Object Name -Match '^(RUSTFLAGS|CARGO_ENCODED_RUSTFLAGS|CARGO_PROFILE_.+|CARGO_TARGET_.+_RUSTFLAGS)$') {
    throw 'Nonstandard compiler flags or profile overrides.'
}

function Confirm-Source([IO.FileStream]$Stream) {
    $Stream.Position = 0
    if ($Stream.Length -ne 134217728 -or (Get-FileHash -InputStream $Stream).Hash -ne $ExpectedSha256) {
        throw 'Unexpected source size or identity.'
    }
}

function Get-Median([double[]]$Series) {
    $points = $Series | Sort-Object
    if ($Series.Count -eq 1) { return $Series[0] }
    if ($Series.Count % 2 -ne 1) { throw 'Expected an odd number of observations.' }
    return $points[($Series.Count -shr 1)]
}

function Compare-Series([double[]]$Baseline, [double[]]$Candidate) {
    if ($Baseline.Count -ne 5 -or $Candidate.Count -ne 5) { throw 'Incomplete series.' }
    if ((Get-Median $Candidate) -le 1.15 * (Get-Median $Baseline)) { return 'ok' }
    if (($Candidate | Measure-Object -Minimum).Minimum -gt ($Baseline | Measure-Object -Maximum).Maximum) {
        return 'REGRESSION'
    }
    return 'REVIEW'
}

function Read-Marker([Diagnostics.Process]$Process) {
    $pending = $Process.StandardOutput.ReadLineAsync()
    if (!$pending.Wait(30000) -or $null -eq $pending.Result) { throw 'Startup probe stalled or exited early.' }
    return $pending.Result
}

function Measure-Process([string]$Profile, [int]$Bus, [string]$Variant, [int]$Pass) {
    $exe = "$root/target/$Profile/examples/startup-cost.exe"
    $info = [Diagnostics.ProcessStartInfo]::new($exe)
    $info.WorkingDirectory = $root
    $info.UseShellExecute = $false
    $info.CreateNoWindow = $true
    $info.WindowStyle = 'Hidden'
    $info.RedirectStandardInput = $true
    $info.RedirectStandardOutput = $true
    $info.RedirectStandardError = $true
    foreach ($arg in @($path,$ExpectedSha256,$Bus,$Variant)) { $info.ArgumentList.Add([string]$arg) }
    $clock = [Diagnostics.Stopwatch]::StartNew()
    $proc = [Diagnostics.Process]::Start($info)
    try {
        $stderr = $proc.StandardError.ReadToEndAsync()
        $prior = 0
        foreach ($round in 0..3) {
            if ($round) {
                if ((Read-Marker $proc) -cne 'ready') { throw 'Missing warm marker.' }
                $proc.Refresh()
                $prior = $proc.TotalProcessorTime.Ticks
                $clock.Restart()
                $proc.StandardInput.Write('+')
            }
            if ((Read-Marker $proc) -cne 'loop') { throw 'Missing loop marker.' }
            $clock.Stop()
            $proc.Refresh()
            $cpu = ($proc.TotalProcessorTime.Ticks - $prior) / 10
            $working = $proc.WorkingSet64
            $peak = $proc.PeakWorkingSet64
            $privateBytes = $proc.PrivateMemorySize64
            $proc.StandardInput.Write('+')
            $fields = (Read-Marker $proc).Split(' ')
            if ($fields.Count -ne 20 -or $fields[18] -cnotmatch '^[a-f0-9]{64}$' -or
                $fields[19] -cnotmatch '^[a-f0-9]{64}$') { throw 'Invalid measurement record.' }
            # Never include the private keys in output or persisted metrics.
            foreach ($key in @("state-$Bus","io-$Bus-$Variant")) {
                $digest = if ($key.StartsWith('state')) { $fields[18] } else { $fields[19] }
                if ($signatures.ContainsKey($key) -and $signatures[$key] -cne $digest) {
                    throw "Mismatched observable effects for $key ($Profile $Pass $round)."
                }
                $signatures[$key] = $digest
            }
            $v = [long[]]$fields[0..17]
            [pscustomobject]@{
                profile=$Profile; bus=$Bus; mode=$Variant; pass=$Pass; round=$round
                wall_us=[math]::Round($clock.Elapsed.TotalMicroseconds); cpu_us=$cpu
                work_bytes=$working; peak_bytes=$peak; private_bytes=$privateBytes
                internal_us=$v[0]; read_us=$v[1]; inspect_us=$v[2]; init_us=$v[3]
                frame_us=$v[4..8]; loop_us=($v[4..8] | Measure-Object -Sum).Sum
                ins9=$v[9]; ins7=$v[10]; irq9=$v[11]; irq7=$v[12]; words=$v[13]
                io=$v[14]; reserved=$v[15]; specialized=$v[16]; compiled=$v[17]
            }
        }
        if ((Read-Marker $proc) -cnotmatch '^cache=([0-9]+)$') { throw 'Invalid cache size.' }
        $sizes[$Profile] = [long]$Matches[1]
        if (!$proc.WaitForExit(30000) -or $proc.ExitCode -ne 0 -or $stderr.Result.Length) {
            throw 'Startup process failed.'
        }
    } finally {
        if (!$proc.HasExited) { $proc.Kill(); $proc.WaitForExit() }
        $proc.Dispose()
    }
}

$signatures = @{}
$builds = @{}
$sizes = @{}
$buses = if ($IncludeStrict) { 32,1 } else { 32 }
$source = [IO.File]::Open($path, 'Open', 'Read', 'Read')
try {
    Confirm-Source $source
    foreach ($profile in 'release','thin') {
        if (!$ReuseBuild) {
            cargo build --manifest-path "$root/Cargo.toml" --target-dir "$root/target" --locked --offline --profile $profile -p sky-nds --example startup-cost
        }
        $builds[$profile] = (Get-FileHash -LiteralPath "$root/target/$profile/examples/startup-cost.exe").Hash
    }
    $rows = foreach ($pass in 1..5) {
        $profiles = if ($pass % 2) { 'release','thin' } else { 'thin','release' }
        $modes = if ($pass % 2) { 'blocks','interpreter','trace' } else { 'trace','interpreter','blocks' }
        foreach ($bus in $buses) {
            foreach ($mode in $modes) {
                foreach ($profile in $profiles) {
                    Measure-Process $profile $bus $mode $pass
                }
            }
        }
    }
    foreach ($profile in 'release','thin') {
        if ((Get-FileHash -LiteralPath "$root/target/$profile/examples/startup-cost.exe").Hash -ne $builds[$profile]) {
            throw 'The benchmark changed during execution.'
        }
    }
} finally {
    try { Confirm-Source $source } finally { $source.Dispose() }
}

# Verify the gate on identical observations, an overlapping shift, and an
# isolated slowdown injected into a separate copy of the real series.
$base = @($rows | Where-Object { $_.profile -eq 'release' -and $_.bus -eq 32 -and $_.mode -eq 'blocks' -and !$_.round }).wall_us
$max = ($base | Measure-Object -Maximum).Maximum
$injected = $base | ForEach-Object { $_ + $max }
if ((Compare-Series $base $base) -ne 'ok' -or
    (Compare-Series @(10,10,10,10,14) @(12,12,12,12,12)) -ne 'REVIEW' -or
    (Compare-Series $base $injected) -ne 'REGRESSION') { throw 'Regression gate failed.' }
$comparisons = foreach ($bus in $buses) {
    foreach ($mode in 'blocks','interpreter','trace') {
        foreach ($metric in 'wall_us','loop_us') {
            foreach ($cold in $true,$false) {
                $series = @{}
                foreach ($profile in 'release','thin') {
                    $group = $rows | Where-Object { $_.bus -eq $bus -and $_.mode -eq $mode -and $_.profile -eq $profile -and (!$_.round) -eq $cold }
                    $series[$profile] = foreach ($pass in 1..5) {
                        Get-Median @($group | Where-Object pass -EQ $pass).$metric
                    }
                }
                [pscustomobject]@{
                    bus=$bus;mode=$mode;cold=$cold;metric=$metric
                    verdict=(Compare-Series $series.release $series.thin)
                }
            }
        }
    }
}
[pscustomobject]@{
    format=1; compiler=(rustc --version); cache_bytes=$sizes; source_unchanged=$true; reused=[bool]$ReuseBuild
    cross_bus_equal=if ($IncludeStrict) { $signatures['state-32'] -ceq $signatures['state-1'] } else { $null }
    injected='REGRESSION'; comparisons=$comparisons; samples=$rows
} | ConvertTo-Json -Depth 6 -Compress
