#requires -Version 7.0
# Two in-game saves, with a real sharing violation before the second commit.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$Image,
    [Parameter(Mandatory)][string]$ExpectedSha256,
    [Parameter(Mandatory)][string]$FirstInputs,
    [Parameter(Mandatory)][string]$SecondInputs,
    [Parameter(Mandatory)][string]$ResumeInputs
)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
if (!$IsWindows) { throw 'Windows sharing semantics are required.' }
$root = (Resolve-Path "$PSScriptRoot/../..").Path
$cart = Join-Path $root 'private/game.nds'
if ($ExpectedSha256 -cnotmatch '\A[0-9a-fA-F]{64}\z' -or
    [IO.Path]::GetFullPath($Image, $PWD.Path) -ne $cart -or
    (Get-Item -LiteralPath "$root/private").Attributes.HasFlag([IO.FileAttributes]::ReparsePoint) -or
    (Get-Item -LiteralPath $cart).Attributes.HasFlag([IO.FileAttributes]::ReparsePoint) -or
    (Get-Item -LiteralPath $cart).Length -ne 134217728 -or
    (Get-FileHash -LiteralPath $cart).Hash -ne $ExpectedSha256) {
    throw 'Expected the checked local EU cartridge.'
}
function Get-InputPath([string]$Path) {
    $file = Get-Item -LiteralPath $Path
    if ($file.PSIsContainer -or $file.Length -lt 1 -or $file.Length -gt 65535 -or
        $file.Attributes.HasFlag([IO.FileAttributes]::ReparsePoint)) {
        throw 'Expected a private command record.'
    }
    return $file.FullName
}
$first = Get-InputPath $FirstInputs
$second = Get-InputPath $SecondInputs
$resume = Get-InputPath $ResumeInputs
$inputs = @($cart, $first, $second, $resume)
$before = (Get-FileHash -LiteralPath $inputs).Hash -join ','
Push-Location $root
try {
    cargo build --offline --locked --release -p sky-nds --bin sky-run
    if ($LASTEXITCODE) { throw 'Build failed.' }
} finally { Pop-Location }

$exe = Join-Path $root 'target/release/sky-run.exe'
$base = Join-Path $root 'target/evidence'
foreach ($directory in @("$root/target", $base)) {
    if (!(Test-Path -LiteralPath $directory)) { New-Item -ItemType Directory -Path $directory | Out-Null }
    if ((Get-Item -LiteralPath $directory).Attributes.HasFlag([IO.FileAttributes]::ReparsePoint)) {
        throw 'Expected a local evidence directory.'
    }
}
$run = (New-Item -ItemType Directory -Path (Join-Path $base ('normal-' + [guid]::NewGuid().ToString('N')))).FullName
$slot = Join-Path $run 'target/evidence/qa-slot/profiles/local/saves/story'
$previous = Join-Path $slot 'g00000000000000000001/metadata.json'

function Confirm-History([int]$Head) {
    $dirs = @(Get-ChildItem -LiteralPath $slot -Directory -Force)
    if ($dirs.Count -ne $Head) { throw 'Unexpected history length.' }
    foreach ($n in 1..$Head) {
        $path = Join-Path $slot ('g{0:d20}' -f $n)
        $save = Join-Path $path 'save.sav'
        $metadata = Join-Path $path 'metadata.json'
        if ((Get-Item -LiteralPath $save).Length -ne 131072) { throw 'Unexpected image size.' }
        & $exe --check-trial $save | Out-Null
        if ($LASTEXITCODE) { throw 'Invalid native image.' }
        (Get-FileHash -LiteralPath $save, $metadata).Hash
    }
}

function Invoke-Route([string]$Record, [int]$Frames, [int]$Start, [int]$End, [switch]$Fault) {
    $info = [Diagnostics.ProcessStartInfo]::new($exe)
    $info.WorkingDirectory = $run
    $info.UseShellExecute = $false
    $info.CreateNoWindow = $true
    $info.RedirectStandardOutput = $true
    $info.RedirectStandardError = $true
    foreach ($key in @($info.Environment.Keys)) {
        if ($key -like 'SKY_*') { $null = $info.Environment.Remove($key) }
    }
    foreach ($value in @($cart, $ExpectedSha256, [string]$Frames)) { $info.ArgumentList.Add($value) }
    $info.Environment['SKY_SLOT'] = 'story'
    $info.Environment['SKY_VIDEO'] = '0'
    $info.Environment['SKY_REPLAY'] = $Record
    $info.Environment['SKY_AUDIT'] = '1'
    $info.Environment['SKY_VERIFY'] = '60'
    $info.Environment['SKY_PERIOD'] = '500'
    $timer = [Diagnostics.Stopwatch]::StartNew()
    $proc = [Diagnostics.Process]::Start($info)
    $lock = $null
    try {
        $errors = $proc.StandardError.ReadToEndAsync()
        $opened = $closed = $complete = $false
        $verified = $null
        $writes = 0
        $seen = 0
        while ($null -ne ($line = $proc.StandardOutput.ReadLine())) {
            if ($line -ceq "opened_generation=$Start") {
                $opened = $true
                if ($Fault) {
                    $lock = [IO.File]::Open($previous, 'Open', 'Read', 'None')
                }
            }
            if ($line -cmatch '^native frame=(\d+) revision=\d+ ') {
                $seen = [int]$Matches[1]
                $writes++
                $complete = $line.Contains('first: Matches, second: Matches, quicksave: Blank')
            }
            if ($line -cmatch '^checks=(\d+) pixels=[a-f0-9]{64} audio=[a-f0-9]{64} states=[a-f0-9]{64} save=[a-f0-9]{64}$' -and
                [int]$Matches[1] -eq [math]::Floor($Frames / 60)) { $verified = $line }
            if ($line -ceq "closed_generation=$End dirty=false") { $closed = $true }
        }
        $proc.WaitForExit()
        if (!$opened) { throw 'Expected generation was not opened.' }
        if ($Fault) {
            if (!$lock -or $closed -or !$complete -or $proc.ExitCode -ne 1 -or
                $errors.Result -notmatch 'private save failure Storage\(Io\(Os \{ code: 32,') {
                throw 'Expected a publication refusal after a valid second write.'
            }
        } elseif ($proc.ExitCode -ne 0 -or !$closed -or !$verified -or
            ($Start -eq $End -and $writes -ne 0) -or ($Start -ne $End -and !$complete)) {
            throw 'Unexpected native transaction or incomplete route.'
        }
        Write-Host ("frames={0} head={1}->{2} refused={3} lastWrite={4} elapsedMs={5}" -f
            $Frames,$Start,$End,$Fault.IsPresent,$seen,$timer.ElapsedMilliseconds)
        return $verified
    } finally {
        if ($lock) { $lock.Dispose() }
        $proc.Dispose()
    }
}

try {
    $null = Invoke-Route $first 70050 0 1
    $one = @(Confirm-History 1)
    $baseline = Invoke-Route $resume 3050 1 1
    $null = Invoke-Route $second 49397 1 1 -Fault
    if ((@(Confirm-History 1) -join ',') -cne ($one -join ',')) { throw 'Changed initial generation.' }
    if ((Invoke-Route $resume 3050 1 1) -cne $baseline) { throw 'Changed initial resume.' }
    $null = Invoke-Route $second 49397 1 2
    $both = @(Confirm-History 2)
    if ($both[0] -ne $one[0] -or $both[1] -ne $one[1] -or $both[2] -eq $one[0]) {
        throw 'Lost prior generation or unchanged progress.'
    }
    $next = Invoke-Route $resume 3050 2 2
    if ($next -ceq $baseline -or (Invoke-Route $resume 3050 2 2) -cne $next -or
        (@(Confirm-History 2) -join ',') -cne ($both -join ',')) { throw 'Unstable second resume.' }
    Write-Host "Verified two native generations in $([IO.Path]::GetFileName($run))."
} finally {
    if (((Get-FileHash -LiteralPath $inputs).Hash -join ',') -ne $before) { throw 'Changed input.' }
}
