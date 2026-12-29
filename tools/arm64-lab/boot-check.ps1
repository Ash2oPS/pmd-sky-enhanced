# Private, explicit boot comparison. This script never opens a save slot.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$Image,
    [Parameter(Mandatory)][string]$ExpectedSha256,
    [string]$PrologueInputs,
    [string]$ReferenceReport
)

$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
. "$PSScriptRoot/common.ps1"
$root = (Resolve-Path "$PSScriptRoot/../..").Path
$lab = Join-Path $root 'target/arm64-lab'
$path = Join-Path $root 'private/game.nds'
if ($ExpectedSha256 -cnotmatch '\A[0-9a-fA-F]{64}\z' -or
    [IO.Path]::GetFullPath($Image, $PWD.Path) -ne $path -or
    ((Get-Item -LiteralPath "$root/private").Attributes -band [IO.FileAttributes]::ReparsePoint) -or
    ((Get-Item -LiteralPath $path).Attributes -band [IO.FileAttributes]::ReparsePoint)) {
    throw 'Expected a local regular private image and an explicit SHA-256.'
}

$long = $PSBoundParameters.ContainsKey('PrologueInputs')
if ($long -ne $PSBoundParameters.ContainsKey('ReferenceReport')) {
    throw 'The prologue requires both its private commands and its known-good Windows report.'
}
$frames = 66
$period = 1
$timeout = 300000
if ($long) {
    $scriptFile = Get-Item -LiteralPath $PrologueInputs
    $reportFile = Get-Item -LiteralPath $ReferenceReport
    foreach ($item in $scriptFile,$reportFile) {
        if ($item.PSIsContainer -or $item.Attributes.HasFlag([IO.FileAttributes]::ReparsePoint) -or
            $item.Length -gt 1MB -or $item.Length -lt 1) { throw 'Expected a small regular file.' }
    }
    if ($scriptFile.Length -gt 65535) { throw 'Command record too large.' }
    $inputBytes = [IO.File]::ReadAllBytes($scriptFile.FullName)
    $commands = [Text.Encoding]::ASCII.GetString($inputBytes)
    if ($commands -cnotmatch '\A[0-9,\t\r\n ]+\z' -or ($commands.Trim() -split '\s+').Count -ne 2430) {
        throw 'Expected the original European prologue commands.'
    }
    $report = [IO.File]::ReadAllLines($reportFile.FullName)
    $want = @($report -cmatch '^checks=1167 pixels=[0-9a-f]{64} audio=[0-9a-f]{64} states=[0-9a-f]{64} save=[0-9a-f]{64}$')
    if ($want.Count -ne 1 -or $report -cnotcontains 'opened_generation=0' -or
        $report -cnotcontains 'closed_generation=1 dirty=false' -or
        !($report -cmatch '^frame=70050 .* save=367 video=')) { throw 'Invalid prologue reference.' }
    $frames = 70050
    $period = 60
    $timeout = 21600000
}
$observations = [int][math]::Ceiling($frames / $period)
$checks = [int][math]::Floor($frames / $period)

function Confirm-Image([IO.FileStream]$Stream) {
    $Stream.Position = 0
    if ($Stream.Length -ne 134217728 -or (Get-FileHash -InputStream $Stream).Hash -ne $ExpectedSha256) {
        throw 'Private input does not match expected size and digest.'
    }
}

# Keep all semantic traces, including hashes, in memory. Filter host settings
# before either process is started, especially slots, input and capture paths.
function Invoke-Isolated([string]$File, [string[]]$Arguments) {
    $info = [Diagnostics.ProcessStartInfo]::new($File)
    $info.WorkingDirectory = $lab
    $info.UseShellExecute = $false
    $info.CreateNoWindow = $true
    $info.WindowStyle = 'Hidden'
    $info.RedirectStandardOutput = $true
    $info.RedirectStandardError = $true
    foreach ($key in @($info.Environment.Keys)) {
        if ($key -like 'SKY_*') { $null = $info.Environment.Remove($key) }
    }
    $info.Environment['SKY_PERIOD'] = [string]$period
    $info.Environment['SKY_VERIFY'] = [string]$period
    if ($long -and $File.EndsWith('sky-run.exe')) {
        $info.Environment['SKY_REPLAY'] = $scriptFile.FullName
    }
    foreach ($arg in $Arguments) { $info.ArgumentList.Add($arg) }
    $process = [Diagnostics.Process]::Start($info)
    try {
        $stdout = $process.StandardOutput.ReadToEndAsync()
        $stderr = $process.StandardError.ReadToEndAsync()
        if (!$process.WaitForExit($timeout)) { throw 'Private comparison timed out.' }
        if ($process.ExitCode -ne 0 -or $stderr.GetAwaiter().GetResult().Length) {
            throw 'Private boot check failed or generated unexpected diagnostics.'
        }
        return $stdout.GetAwaiter().GetResult()
    } finally {
        if (!$process.HasExited) { $process.Kill(); $process.WaitForExit() }
        $process.Dispose()
    }
}

function Get-SemanticRows([string]$Output) {
    $lines = ($Output.Replace("`r",'').TrimEnd()) -split "`n"
    $tail = $observations + 1
    if ($lines.Count -ne $tail + 7 -or $lines[0] -cnotmatch '^image=EU revision=0 ' -or
        $lines[$tail] -cnotmatch '^recompiled=' -or $lines[$tail+1] -cnotmatch "^timing_us n=$frames " -or
        $lines[$tail+2] -cnotmatch "^checks=$checks pixels=[0-9a-f]{64} audio=[0-9a-f]{64} states=[0-9a-f]{64} save=[0-9a-f]{64}$" -or
        $lines[$tail+3] -cnotmatch '^gx_counts=' -or $lines[$tail+4] -cnotmatch '^audio_frames=\d+ ' -or
        $lines[$tail+5] -cnotmatch '^c9 regs=' -or $lines[$tail+6] -cnotmatch '^c7 regs=') {
        throw 'Missing or unexpected verification sections.'
    }
    if ($long -and ($lines[$tail+2] -cne $want[0] -or $lines[$observations] -cnotmatch ' save=367 video=')) {
        throw 'Prologue effects differ from the prior Windows save route.'
    }
    foreach ($i in 1..$observations) {
        $number = [math]::Min($i * $period,$frames)
        $writes = if ($number -lt 68734) { '0' } elseif ($number -ge 68884) { '367' } else { '[0-9]+' }
        if ($lines[$i] -cnotmatch "^frame=$number ms=[0-9]+ r9=.+ r7=.+ wake=.+ ins=.+ irq=.+ cart=[0-9]+ save=$writes video=.+$") {
            throw "Unexpected or incomplete frame $number."
        }
        $lines[$i] = $lines[$i] -creplace ' ms=[0-9]+ ', ' '
    }
    $lines[$tail+1] = 'host timing excluded'
    return ,$lines
}

function Invoke-Guest([byte[]]$Program) {
    $init = @'
#!/bin/sh
export PATH=/bin:/sbin
boot() {
    /bin/busybox mount -t proc proc /proc || return 1
    /bin/busybox mount -t sysfs sysfs /sys || return 1
    /bin/busybox mount -t devtmpfs devtmpfs /dev || return 1
    /sbin/modprobe virtio_mmio || return 1
    /sbin/modprobe virtio_blk || return 1
    [ -b /dev/vda ] && [ ! -e /dev/vdb ] || return 1
    [ "$(/bin/busybox cat /sys/block/vda/ro)" = 1 ] || return 1
    [ "$(/bin/busybox cat /sys/block/vda/size)" = 262144 ] || return 1
    echo SKY_PRIVATE_BEGIN
    if [ -f /inputs ]; then export SKY_REPLAY=/inputs; fi
    SKY_VERIFY=INTERVAL SKY_PERIOD=INTERVAL /sky-run - "$expected" FRAMES </dev/vda || return 1
    echo SKY_PRIVATE_PASS
}
boot || echo SKY_PRIVATE_FAIL
/bin/busybox poweroff -f
'@
    $init = $init.Replace('INTERVAL',[string]$period).Replace('FRAMES',[string]$frames)
    # Optional input is a numeric record only. No ROM or save in the archive.
    # The sole data device is the original image, read-only and never mounted.
    $relative = 'boot/check-' + [guid]::NewGuid().ToString('N') + '.cpio'
    $name = Join-Path $lab $relative
    $archive = [IO.File]::Open($name, 'CreateNew', 'Write', 'None')
    try {
        try {
            $base = [IO.File]::OpenRead("$lab/boot/initramfs-virt")
            try { $base.CopyTo($archive) } finally { $base.Dispose() }
            Add-Record $archive 10000 'sky-run' $Program
            Add-Record $archive 10001 'sky-init' ([Text.Encoding]::ASCII.GetBytes(($init -replace "\r","") + "`n"))
            if ($long) { Add-Record $archive 10002 'inputs' $inputBytes }
            Add-Record $archive 10003 'TRAILER!!!' @()
        } finally { $archive.Dispose() }
        $result = Invoke-Isolated "$lab/qemu/qemu-system-aarch64.exe" @(
            '-M','virt','-accel','tcg','-cpu','cortex-a72','-smp','1','-m','768',
            '-nic','none','-nodefaults','-display','none','-monitor','none','-serial','stdio','-no-reboot',
            '-kernel','boot/Image','-initrd',$relative,
            '-drive','if=none,id=rom,file=../../private/game.nds,format=raw,readonly=on',
            '-device','virtio-blk-device,drive=rom',
            '-append',"console=ttyAMA0 rdinit=/sky-init panic=1 quiet expected=$ExpectedSha256"
        )
        if ($result.Replace("`r",'') -cnotmatch '(?ms)^SKY_PRIVATE_BEGIN\n(.+?)^SKY_PRIVATE_PASS$') {
            throw 'ARM64 boot failed before complete verification.'
        }
        return $Matches[1]
    } finally { Remove-Item -LiteralPath $name }
}

$previousTarget = $env:CARGO_TARGET_DIR
$previousLinker = $env:CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER
$entered = $false
$source = [IO.File]::Open($path, 'Open', 'Read', 'Read')
try {
    Push-Location -LiteralPath $lab
    $entered = $true
    Confirm-Image $source
    Confirm-LabTools
    $env:CARGO_TARGET_DIR = "$lab/host"
    cargo build --release --locked --offline -p sky-nds --bin sky-run
    $env:CARGO_TARGET_DIR = "$lab/cargo"
    $env:CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER = 'rust-lld'
    $program = Build-Binary @('build','-p','sky-nds','--bin','sky-run') 'sky-run'
    $windows = Get-SemanticRows (Invoke-Isolated "$lab/host/release/sky-run.exe" @($path,$ExpectedSha256,[string]$frames))
    Write-Output "Windows verified frames=$frames checks=$checks"
    $linux = Get-SemanticRows (Invoke-Guest $program)
    for ($i=0; $i -lt $windows.Length; ++$i) {
        if (![string]::Equals($windows[$i], $linux[$i], [StringComparison]::Ordinal)) {
            throw "Comparison failed at row $i (1..$observations are frame observations)."
        }
    }
} finally {
    if ($entered) { Pop-Location }
    $env:CARGO_TARGET_DIR = $previousTarget
    $env:CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER = $previousLinker
    try { Confirm-Image $source } finally { $source.Dispose() }
}
if ($windows[$observations] -cnotmatch ' ins=\[([0-9]+), ([0-9]+)\] irq=\[([0-9]+), ([0-9]+)\] cart=([0-9]+) ') {
    throw 'Missing final instruction, interrupt or cartridge counts.'
}
Write-Output "arm9=$($Matches[1]) arm7=$($Matches[2]) irq9=$($Matches[3]) irq7=$($Matches[4]) cart=$($Matches[5])"
Write-Output "frames=$frames checks=$checks windows_x64=linux_aarch64_tcg semantic_rows=$($windows.Length-1) source_unchanged=true"
