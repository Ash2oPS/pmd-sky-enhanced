# Headless activity lifecycle. Reuse an already prepared, read-only dependency
# cache. Never invoke the APK builder, start a player session or use ADB.
param([switch]$CompareZip)
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path "$PSScriptRoot/../../..").Path
foreach ($file in 'monitor-1.8.0.jar','espresso-idling-resource-3.7.0.jar') {
    if (!(Test-Path -LiteralPath "$root/target/import-flow/$file" -PathType Leaf)) {
        throw 'Requires the existing import-flow host classpath cache'
    }
}
$runtime = & "$PSScriptRoot/import-flow.ps1" -PrepareOnly
$folder = if ($CompareZip) { 'zip-android-qa' } else { 'options-host' }
$work = (New-Item -ItemType Directory -Force "$root/target/$folder").FullName
$classes = (New-Item -ItemType Directory -Force "$work/classes").FullName
$sources = @(Get-ChildItem "$root/apps/android-player/src/*.java" -File | Select-Object -ExpandProperty FullName)
Push-Location -LiteralPath $work
try {
    if ($CompareZip) { $sources += "$PSScriptRoot/OptionsPaintCheck.java", "$PSScriptRoot/ZipVisualsPaintCheck.java" }
    & "$($runtime.Jdk)/bin/javac.exe" '-J-XX:ActiveProcessorCount=2' "-J-Djava.io.tmpdir=$work" -encoding UTF-8 -proc:none -cp $runtime.Compile -d $classes @sources "$PSScriptRoot/OptionsActivityCheck.java" "$PSScriptRoot/PlayerOptionsCheck.java" "$PSScriptRoot/VisualOptionsCheck.java"
    if ($LASTEXITCODE) {throw 'Options test compilation failed'}
    $argsJvm = @('--add-opens=java.base/java.io=ALL-UNNAMED', '-Djava.awt.headless=true',
        '-XX:ActiveProcessorCount=2', "-Djava.io.tmpdir=$work",
        '-Drobolectric.offline=true', "-Drobolectric.dependency.dir=$($runtime.Runtime)")
    & "$($runtime.Jdk)/bin/java.exe" @argsJvm -cp $classes org.skyfoundation.player.PlayerOptionsCheck
    if ($LASTEXITCODE) {throw 'Options model checks failed'}
    & "$($runtime.Jdk)/bin/java.exe" @argsJvm -cp "$classes;$($runtime.Run)" org.junit.runner.JUnitCore org.skyfoundation.player.OptionsActivityCheck org.skyfoundation.player.VisualOptionsCheck
    if ($LASTEXITCODE) {throw 'Options activity checks failed'}
    if ($CompareZip) {
        $out = (New-Item -ItemType Directory "$work/compare-$([guid]::NewGuid().ToString('N'))").FullName
        & "$($runtime.Jdk)/bin/java.exe" @argsJvm "-Dsky.approved=$root/private/zip-visuels" "-Dsky.destination=$out" -cp "$classes;$($runtime.Run)" org.junit.runner.JUnitCore org.skyfoundation.player.ZipVisualsPaintCheck
        if ($LASTEXITCODE) {throw 'ZIP import screen comparison failed'}
        "Approved and actual 1240 x 1080 pairs: $out"
    }
} finally {
    Pop-Location
}
