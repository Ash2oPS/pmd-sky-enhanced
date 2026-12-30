# Windows JNI on disposable host storage, followed by native Robolectric Canvas.
param(
    [Parameter(Mandatory)][string]$Image,
    [Parameter(Mandatory)][string]$ExpectedSha256,
    [Parameter(Mandatory)][string]$InputPath,
    [Parameter(Mandatory)][string]$ReferencePath,
    [ValidatePattern('^[a-z0-9-]{1,48}$')][string]$Run = ('check-' + [guid]::NewGuid().ToString('N')),
    [switch]$CompareApproved
)
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path "$PSScriptRoot/../../..").Path
if ($ExpectedSha256 -notmatch '^[a-fA-F0-9]{64}$' -or
    (Get-FileHash -LiteralPath $Image).Hash -ne $ExpectedSha256) { throw 'Input mismatch' }
$t = & "$PSScriptRoot/import-flow.ps1" -PrepareOnly
$dir = Join-Path $root 'target/options-host'
$classes = (New-Item -ItemType Directory -Force "$dir/paint-classes").FullName
$native = Join-Path $dir 'native'
if ($Run -eq 'current') { throw 'The approved reference directory is read-only.' }
$output = (New-Item -ItemType Directory "$root/private/options-preview/$Run").FullName
$sources = @(Get-ChildItem "$root/apps/android-player/src/*.java","$PSScriptRoot/OptionsPaint*.java" -File | Select-Object -ExpandProperty FullName)
& cargo build --manifest-path "$root/Cargo.toml" --locked --offline --release --jobs 2 -p sky-player --lib --target-dir $native
if ($LASTEXITCODE) {throw 'Host JNI build failed'}
& "$($t.Jdk)/bin/javac.exe" '-J-XX:ActiveProcessorCount=2' "-J-Djava.io.tmpdir=$dir" -encoding UTF-8 -proc:none -cp $t.Compile -d $classes @sources
if ($LASTEXITCODE) {throw 'Options capture compilation failed'}
$options = @('-Djava.awt.headless=true', '-XX:ActiveProcessorCount=2', "-Djava.io.tmpdir=$dir",
    '-Drobolectric.offline=true', "-Drobolectric.dependency.dir=$($t.Runtime)",
    "-Djava.library.path=$native/release","-Dsky.destination=$output",
    "-Dsky.image=$((Resolve-Path -LiteralPath $Image).Path)",
    "-Dsky.commands=$((Resolve-Path -LiteralPath $InputPath).Path)",
    "-Dsky.references=$((Resolve-Path -LiteralPath $ReferencePath).Path)")
if ($CompareApproved) {
    $options += "-Dsky.approved=$root/private/visuels-options/approved"
}
& "$($t.Jdk)/bin/java.exe" @options -cp "$classes;$($t.Run)" org.junit.runner.JUnitCore org.skyfoundation.player.OptionsPaintCheck
if ($LASTEXITCODE) {throw 'Options capture failed'}
if ((Get-FileHash -LiteralPath $Image).Hash -ne $ExpectedSha256) { throw 'Image changed' }
