param(
    [Parameter(Mandatory)][string]$Serial,
    [ValidateSet('Test','Benchmark','Saves','Gpu','Trace','Exec','Audio')][string]$Mode = 'Test',
    [ValidateRange(1,100)][int]$Repeat = 1
)
. "$PSScriptRoot/common.ps1"
Assert-SkyDevice $Serial
$programs = @()
if ($Mode -eq 'Test') {
    # cargo-ndk consumes Cargo's artifact stream. Use its toolchain environment
    # with Cargo directly to identify the exact test binaries of this build.
    $settings = (Invoke-SkyCommand cargo @('ndk-env','--target','arm64-v8a','--platform','26','--json') | Out-String) | ConvertFrom-Json
    # 4.1.2 filters private linker variables from ndk-env. Its wrapper is
    # unusable for raw Cargo in that environment. Invoke the NDK driver directly.
    $settings.CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER = Join-Path $llvm 'clang.exe'
    $settings | Add-Member -NotePropertyName CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS -NotePropertyValue (
        $env:CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS + ' -C link-arg=--target=aarch64-linux-android26')
    $previous = @{}
    try {
        foreach ($item in $settings.PSObject.Properties) {
            $previous[$item.Name] = [Environment]::GetEnvironmentVariable($item.Name, 'Process')
            [Environment]::SetEnvironmentVariable($item.Name, $item.Value, 'Process')
        }
        $messages = Invoke-SkyCommand cargo @('test','--target','aarch64-linux-android','--no-run','--locked','--release','--message-format=json-render-diagnostics',
            '-p','sky-core','-p','sky-saves','-p','sky-inspect','-p','trace-probe','-p','exec-probe','-p','audio-probe',
            '--lib','--bin','trace-probe','--bin','exec-probe','--bin','audio-probe')
    } finally {
        foreach ($name in $previous.Keys) {
            [Environment]::SetEnvironmentVariable($name, $previous[$name], 'Process')
        }
    }
    $runners = @('sky_core','sky_saves','sky_inspect','exec-probe','trace-probe','audio-probe')
    foreach ($line in $messages) {
        if (-not $line.StartsWith('{')) { continue }
        $entry = $line | ConvertFrom-Json
        if ($entry.reason -eq 'compiler-artifact' -and $entry.profile.test -and $entry.executable -and
            $entry.target.name -in $runners) {
            $programs += $entry.executable
            $runners = @($runners | Where-Object { $_ -ne $entry.target.name })
        }
    }
    if ($runners.Count) { throw "Missing test runners: $($runners -join ', ')" }
} else {
    $bins = [ordered]@{ Saves='save-probe'; Trace='trace-probe'; Exec='exec-probe'; Gpu='gpu-probe'; Audio='audio-probe' }
    foreach ($key in $bins.Keys) {
        if ($Mode -in @('Benchmark',$key)) {
            $bin = $bins[$key]
            $crate = if ($key -eq 'Saves') { 'sky-saves' } else { $bin }
            Invoke-SkyNdk @('build','--release','--locked','-p',$crate,'--bin',$bin)
            $programs += Join-Path $releaseDir $bin
        }
    }
}
# Create a unique directory owned by this invocation. Only installed test
# executables can be deleted. Unexpected files are preserved for diagnosis.
$dir = '/data/local/tmp/sky-lab-' + [guid]::NewGuid().ToString('N')
Invoke-SkyCommand $adb @('-s',$Serial,'shell','mkdir','-m','700',$dir)
try {
    foreach ($program in $programs) {
        $leaf = Split-Path -Leaf $program
        if ($leaf -notmatch '^[a-z0-9_-]+$') { throw 'Invalid executable name.' }
        $remote = "$dir/$leaf"
        Invoke-SkyCommand $adb @('-s',$Serial,'push',$program,$remote)
        try {
            Invoke-SkyCommand $adb @('-s',$Serial,'shell','chmod','700',$remote)
            for ($n = 0; $n -lt $Repeat; $n++) {
                $extra = if ($leaf -eq 'gpu-probe' -and ($n % 2 -eq 1)) { ' --reverse' } else { '' }
                Invoke-SkyCommand $adb @('-s',$Serial,'shell',"cd $dir && TMPDIR=$dir ./$leaf$extra")
            }
        } finally {
            Invoke-SkyCommand $adb @('-s',$Serial,'shell','rm','-f',$remote)
        }
    }
} finally {
    Invoke-SkyCommand $adb @('-s',$Serial,'shell','rmdir',$dir)
}
