param(
    [Parameter(Mandatory)][string]$Serial,
    [ValidateSet('Test','Benchmark','Saves','Gpu','Atlas','Trace','Exec','Audio','Boundary','Generated','Vfs','VfsMemory','Events')][string]$Mode = 'Test',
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
            '-p','sky-core','-p','sky-saves','-p','sky-nds','-p','sky-inspect','-p','trace-probe','-p','exec-probe','-p','audio-probe',
            '-p','entry-probe','-p','gpu-probe','--lib','--bin','gpu-probe','--bin','trace-probe','--bin','exec-probe','--bin','audio-probe',
            '--bin','boundary-probe','--bin','vfs-probe','--bin','entry-probe','--bin','arm7-entry','--bin','events-probe')
    } finally {
        foreach ($name in $previous.Keys) {
            [Environment]::SetEnvironmentVariable($name, $previous[$name], 'Process')
        }
    }
    $runners = @('sky_core','sky_saves','sky_nds','sky_inspect','exec-probe','trace-probe','audio-probe','boundary-probe','vfs-probe','entry-probe','arm7-entry','gpu-probe','events-probe')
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
    $bins = [ordered]@{ Saves='save-probe'; Trace='trace-probe'; Exec='exec-probe'; Gpu='gpu-probe'; Audio='audio-probe'; Boundary='boundary-probe'; Vfs='vfs-probe'; Events='events-probe' }
    foreach ($key in $bins.Keys) {
        if ($Mode -in @('Benchmark',$key) -or ($Mode -eq 'VfsMemory' -and $key -eq 'Vfs') -or
            ($Mode -eq 'Atlas' -and $key -eq 'Gpu') -or ($Mode -eq 'Generated' -and $key -eq 'Boundary')) {
            $bin = $bins[$key]
            $crate = switch ($key) {
                Saves { 'sky-saves' }
                Boundary { 'exec-probe' }
                Vfs { 'trace-probe' }
                Events { 'trace-probe' }
                default { $bin }
            }
            Invoke-SkyNdk @('build','--release','--locked','-p',$crate,'--bin',$bin)
            $programs += Join-Path $releaseDir $bin
        }
    }
}
# Create a unique directory owned by this invocation. Only installed test
# executables can be deleted. Unexpected files are preserved for diagnosis.
$dir = '/data/local/tmp/sky-lab-' + [guid]::NewGuid().ToString('N')
& "$PSScriptRoot/display.ps1" -Serial $Serial -Storage -CheckIdle
Invoke-SkyCommand $adb @('-s',$Serial,'shell','mkdir','-m','700',$dir)
try {
    foreach ($program in $programs) {
        & "$PSScriptRoot/display.ps1" -Serial $Serial -Storage -CheckIdle
        $leaf = Split-Path -Leaf $program
        if ($leaf -notmatch '^[a-z0-9_-]+$') { throw 'Invalid executable name.' }
        $remote = "$dir/$leaf"
        Invoke-SkyCommand $adb @('-s',$Serial,'push',$program,$remote)
        try {
            Invoke-SkyCommand $adb @('-s',$Serial,'shell','chmod','700',$remote)
            for ($n = 0; $n -lt $Repeat; $n++) {
                if ($Mode -eq 'VfsMemory') {
                    # The child reports a phase and holds it for two seconds.
                    # Observe only the PID of this invocation, on the same device.
                    $probe = @'
for count in 8728 65536; do
  for width in 16 240; do
    echo "inventory=$count width=$width"
    ./vfs-probe --memory "$count" "$width" > phase.txt &
    child=$!
    last=''
    while kill -0 "$child" 2>/dev/null; do
      phase=$(grep '^phase=' phase.txt | tail -1)
      if [ -n "$phase" ] && [ "$phase" != "$last" ]; then
        last="$phase"
        sleep 0.3
        echo "$phase $(grep -E '^(VmRSS|VmHWM|RssAnon):' /proc/$child/status | xargs)"
      fi
      sleep 0.15
    done
    wait "$child" || exit 1
  done
done
'@
                    try {
                        Invoke-SkyCommand $adb @('-s',$Serial,'shell',("cd $dir || exit 1`n"+$probe.Replace("`r","")))
                    } finally {
                        Invoke-SkyCommand $adb @('-s',$Serial,'shell','rm','-f',"$dir/phase.txt")
                    }
                    continue
                }
                $extra = if ($Mode -eq 'Atlas') { ' --atlas' } else { '' }
                if ($Mode -eq 'Generated') { $extra = ' --generated' }
                if ($leaf -eq 'gpu-probe' -and ($n % 2 -eq 1)) { $extra += ' --reverse' }
                Invoke-SkyCommand $adb @('-s',$Serial,'shell',"cd $dir && TMPDIR=$dir ./$leaf$extra")
            }
        } finally {
            Invoke-SkyCommand $adb @('-s',$Serial,'shell','rm','-f',$remote)
        }
    }
} finally {
    Invoke-SkyCommand $adb @('-s',$Serial,'shell','rmdir',$dir)
}
