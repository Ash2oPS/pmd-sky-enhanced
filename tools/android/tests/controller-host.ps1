# Only cached JVM classes and local Java sources. No native player library.
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path "$PSScriptRoot/../../..").Path
foreach ($file in 'monitor-1.8.0.jar','espresso-idling-resource-3.7.0.jar') {
    if (!(Test-Path -LiteralPath "$root/target/import-flow/$file" -PathType Leaf)) {
        throw 'Requires the existing import-flow host classpath cache'
    }
}
$runtime = & "$PSScriptRoot/import-flow.ps1" -PrepareOnly
$dir = (New-Item -ItemType Directory -Force "$root/target/controller-host").FullName
$classes = (New-Item -ItemType Directory -Force "$dir/classes").FullName
$sources = @(Get-ChildItem "$root/apps/android-player/src/*.java","$PSScriptRoot/Controller*.java" -File | Select-Object -ExpandProperty FullName)
Push-Location -LiteralPath $dir
try {
    & "$($runtime.Jdk)/bin/javac.exe" '-J-XX:ActiveProcessorCount=2' "-J-Djava.io.tmpdir=$dir" -encoding UTF-8 -proc:none -cp $runtime.Compile -d $classes @sources "$PSScriptRoot/OptionsActivityCheck.java"
    if ($LASTEXITCODE) {throw 'Controller test compilation failed'}
    $argsJvm = @('-Djava.awt.headless=true', '-XX:ActiveProcessorCount=2', "-Djava.io.tmpdir=$dir",
        '-Drobolectric.offline=true', "-Drobolectric.dependency.dir=$($runtime.Runtime)")
    & "$($runtime.Jdk)/bin/java.exe" @argsJvm -cp "$classes;$($runtime.Run)" org.junit.runner.JUnitCore org.skyfoundation.player.ControllerCheck
    if ($LASTEXITCODE) {throw 'Controller checks failed'}
} finally {
    Pop-Location
}
