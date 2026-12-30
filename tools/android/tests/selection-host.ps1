# Windows-only activity and optional JNI checks. No APK, device or player data.
param([string]$Image, [string]$ExpectedSha256, [string]$Reference,
    [string]$FirstInputs, [string]$ResumeInputs, [switch]$Capture, [string]$NoticeFrame,
    [string]$AutoInputs)
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path "$PSScriptRoot/../../..").Path
$runtime = & "$PSScriptRoot/import-flow.ps1" -PrepareOnly
$work = (New-Item -ItemType Directory -Force "$root/target/selection-host").FullName
$classes = (New-Item -ItemType Directory -Force "$work/classes").FullName
$sources = @(Get-ChildItem "$root/apps/android-player/src/*.java","$PSScriptRoot/Selection*Check.java",
    "$PSScriptRoot/OptionsActivityCheck.java","$PSScriptRoot/DisplaysHostCheck.java",
    "$PSScriptRoot/EngineResumeGeneration.java" -File | Select-Object -ExpandProperty FullName)
$java = Join-Path $runtime.Jdk 'bin/java.exe'
& "$($runtime.Jdk)/bin/javac.exe" '-J-XX:ActiveProcessorCount=2' "-J-Djava.io.tmpdir=$work" -encoding UTF-8 -proc:none -cp $runtime.Compile -d $classes @sources
if ($LASTEXITCODE) {throw 'Selection test compilation failed'}
$options = @('-Djava.awt.headless=true','-XX:ActiveProcessorCount=2',"-Djava.io.tmpdir=$work",
    '-Drobolectric.offline=true',"-Drobolectric.dependency.dir=$($runtime.Runtime)")
& $java @options -cp "$classes;$($runtime.Run)" org.junit.runner.JUnitCore org.skyfoundation.player.SelectionActivityCheck org.skyfoundation.player.SelectionUpdateCheck
if ($LASTEXITCODE) {throw 'Selection input tests failed'}
if (!($Image -or $ExpectedSha256 -or $Reference -or $FirstInputs -or $ResumeInputs)) {return}
if (!$Image -or !$Reference -or !$FirstInputs -or !$ResumeInputs -or $ExpectedSha256 -notmatch '^[a-fA-F0-9]{64}$' -or
        (Get-FileHash -LiteralPath $Image).Hash -ne $ExpectedSha256) {throw 'Missing private input or source mismatch'}
$source = Join-Path $Reference 'target/evidence/qa-slot/profiles/local/saves/normal1/g00000000000000000001'
$files = @($Image,$FirstInputs,$ResumeInputs,"$source/save.sav","$source/metadata.json")
if ($AutoInputs) {
    $auto = (Resolve-Path -LiteralPath $AutoInputs).Path
    $files += $auto
    $options += "-Dsky.selection.auto=$auto"
}
if ($NoticeFrame) {
    $frame = (Resolve-Path -LiteralPath $NoticeFrame).Path
    $files += $frame
    $options += "-Dsky.selection.frame=$frame"
}
$before = (Get-FileHash -LiteralPath $files).Hash
& cargo build --manifest-path "$root/Cargo.toml" --jobs 2 --locked --offline --release -p sky-player --lib --target-dir "$work/native"
if ($LASTEXITCODE) {throw 'Host library failed'}
$scratch = (New-Item -ItemType Directory -Path (Join-Path $work ('run-'+[guid]::NewGuid().ToString('N')))).FullName
try {
    & $java @options '-Xcheck:jni' "-Djava.library.path=$work/native/release" -cp "$classes;$($runtime.Compile)" org.skyfoundation.player.SelectionJniCheck $scratch $Image $Reference $FirstInputs $ResumeInputs
    if ($LASTEXITCODE) {throw 'Selection JNI failed'}
    if ($Capture) {
        $out = (New-Item -ItemType Directory -Path (Join-Path $work ('render-'+[guid]::NewGuid().ToString('N')))).FullName
        $options += "-Dsky.selection.captures=$out"
        Write-Output "Off-screen menu captures: $out"
    }
    & $java @options "-Dsky.test.image=$((Resolve-Path -LiteralPath $Image).Path)" "-Dsky.test.reference=$((Resolve-Path -LiteralPath $Reference).Path)" "-Djava.library.path=$work/native/release" -cp "$classes;$($runtime.Run)" org.junit.runner.JUnitCore org.skyfoundation.player.SelectionPaintCheck
    if ($LASTEXITCODE) {throw 'Selection Android canvas check failed'}
} finally {
    $location = (Resolve-Path -LiteralPath $scratch).Path
    if ([IO.Path]::GetDirectoryName($location) -ne (Resolve-Path -LiteralPath $work).Path -or
            [IO.Path]::GetFileName($location) -notmatch '^run-[0-9a-f]{32}$') {throw 'Unexpected selection test root'}
    Remove-Item -LiteralPath $location -Recurse -Force
    if (($before -join '|') -ne ((Get-FileHash -LiteralPath $files).Hash -join '|')) {throw 'Reference changed'}
}
