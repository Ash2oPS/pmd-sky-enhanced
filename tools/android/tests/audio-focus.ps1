# No packages, JNI, host audio devices, windows or private input.
#Requires -Version 7.2
param([ValidateRange(1,5)][int]$Repeat = 1)
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path "$PSScriptRoot/../../..").Path
$dir = Join-Path $root 'target/audio-focus'
$classes = Join-Path $dir 'classes'
$null = New-Item -Path $classes -ItemType Directory -Force
$tools = & "$PSScriptRoot/import-flow.ps1" -PrepareOnly
$sources = @(Get-ChildItem "$root/apps/android-player/src/*.java","$PSScriptRoot/AudioFocus*.java" -File |
    Select-Object -ExpandProperty FullName)
& "$($tools.Jdk)/bin/javac.exe" '-J-XX:ActiveProcessorCount=2' -encoding UTF-8 -cp $tools.Compile -d $classes @sources
if ($LASTEXITCODE) { throw 'Audio focus test compilation failed.' }
foreach ($pass in 1..$Repeat) {
    & "$($tools.Jdk)/bin/java.exe" '-XX:ActiveProcessorCount=2' '-Djava.awt.headless=true' '-Drobolectric.offline=true' `
        "-Drobolectric.dependency.dir=$($tools.Runtime)" "-Djava.io.tmpdir=$dir" -cp "$classes;$($tools.Run)" `
        org.junit.runner.JUnitCore org.skyfoundation.player.AudioFocusCheck
    if ($LASTEXITCODE) { throw "Audio focus tests failed at pass $pass." }
}
