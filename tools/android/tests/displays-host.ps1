# Host tests only, with cached Android APIs. No package or connected device.
param([switch]$TouchOnly,[string]$Image,[string]$ExpectedSha256,[string]$InputPath,[string]$ReferencePath)
$ErrorActionPreference='Stop'
$root=(Resolve-Path "$PSScriptRoot/../../..").Path
$dir=Join-Path $root 'target/displays-host'
$classes=Join-Path $dir 'classes'
New-Item $classes -ItemType Directory -Force | Out-Null
$t=& "$PSScriptRoot/import-flow.ps1" -PrepareOnly
$sources=@(Get-ChildItem "$root/apps/android-player/src/*.java","$PSScriptRoot/Displays*.java","$PSScriptRoot/PlayerRouteCheck.java","$PSScriptRoot/PlayerProjectionCheck.java","$PSScriptRoot/PlayerLight*Check.java" -File | Select-Object -ExpandProperty FullName)
& "$($t.Jdk)/bin/javac.exe" -encoding UTF-8 -cp $t.Compile -d $classes @sources
if ($LASTEXITCODE) {throw 'Test compilation failed'}
& "$($t.Jdk)/bin/java.exe" '-Djava.awt.headless=true' '-Drobolectric.offline=true' "-Drobolectric.dependency.dir=$($t.Runtime)" "-Djava.io.tmpdir=$dir" -cp "$classes;$($t.Run)" org.junit.runner.JUnitCore org.skyfoundation.player.DisplaysTouchCheck
if ($LASTEXITCODE) {throw 'Touch lifecycle failed'}
if ($TouchOnly) {return}
$java=Join-Path $t.Jdk 'bin/java.exe'
$base=@('-Djava.awt.headless=true',"-Djava.io.tmpdir=$dir",'-cp',"$classes;$($t.Compile)")
foreach ($suite in 'PlayerProjectionCheck','PlayerRouteCheck','PlayerLightCheck','PlayerLightCompilerCheck') {
    & $java @base "org.skyfoundation.player.$suite"
    if($LASTEXITCODE){throw "Failed $suite"}
}
if (!($Image -or $ExpectedSha256 -or $InputPath -or $ReferencePath)){return}
if (!$Image -or !$InputPath -or !$ReferencePath -or $ExpectedSha256 -notmatch '^[a-fA-F0-9]{64}$' -or
        (Get-FileHash -LiteralPath $Image).Hash -ne $ExpectedSha256){throw 'Missing private input or source mismatch'}
$native=Join-Path $dir 'native'
& cargo build --manifest-path "$root/Cargo.toml" --jobs 2 --locked --offline --release -p sky-player --lib --target-dir $native
if ($LASTEXITCODE) {throw 'Host JNI build failed'}
& $java "-Djava.library.path=$native/release" @base org.skyfoundation.player.DisplaysHostCheck $Image $InputPath $ReferencePath
if ($LASTEXITCODE) {throw 'Host display comparison failed'}
if ((Get-FileHash -LiteralPath $Image).Hash -ne $ExpectedSha256){throw 'Source changed'}
