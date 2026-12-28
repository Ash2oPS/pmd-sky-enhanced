# Host-only native Android Canvas comparison. No device or APK.
param([Parameter(Mandatory)][string]$Reference,[Parameter(Mandatory)][string]$Output)
$ErrorActionPreference='Stop'
$runtime = & "$PSScriptRoot/import-flow.ps1" -PrepareOnly
$root = (Resolve-Path "$PSScriptRoot/../../..").Path
$classes = (New-Item -ItemType Directory -Force "$root/target/import-paint").FullName
$referencePath = (Resolve-Path -LiteralPath $Reference).Path
$outputPath = (New-Item -ItemType Directory $Output).FullName
& "$($runtime.Jdk)/bin/javac.exe" -encoding UTF-8 -cp $runtime.Compile -d $classes "$root/apps/android-player/src/ImportPaint.java" "$PSScriptRoot/ImportPaintCheck.java"
if ($LASTEXITCODE) {throw 'Canvas test compilation failed'}
& "$($runtime.Jdk)/bin/java.exe" '-Djava.awt.headless=true' '-Drobolectric.offline=true' "-Drobolectric.dependency.dir=$($runtime.Runtime)" "-Dsky.reference=$referencePath" "-Dsky.output=$outputPath" -cp "$classes;$($runtime.Run)" org.junit.runner.JUnitCore org.skyfoundation.player.ImportPaintCheck
if ($LASTEXITCODE) {throw 'Canvas tests failed'}
