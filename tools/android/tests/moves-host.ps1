# Real CPU and Android view on Windows. The source and approved art remain read-only.
param(
    [Parameter(Mandatory)][string]$Image,
    [Parameter(Mandatory)][string]$ExpectedSha256,
    [Parameter(Mandatory)][string]$InputPath,
    [ValidatePattern('^[a-z0-9-]{1,48}$')][string]$Run = ('check-' + [guid]::NewGuid().ToString('N')),
    [switch]$CompareApproved
)
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path "$PSScriptRoot/../../..").Path
if ($ExpectedSha256 -notmatch '^[a-fA-F0-9]{64}$' -or
    (Get-FileHash -LiteralPath $Image).Hash -ne $ExpectedSha256) { throw 'Input mismatch' }
$t = & "$PSScriptRoot/import-flow.ps1" -PrepareOnly
$dir = Join-Path $root 'target/qol-local'
$classes = (New-Item -ItemType Directory -Force "$dir/classes").FullName
$output = (New-Item -ItemType Directory "$dir/$Run").FullName
$native = Join-Path $dir 'native'
$sources = @(Get-ChildItem "$root/apps/android-player/src/*.java","$PSScriptRoot/MovesCheck.java","$PSScriptRoot/DisplaysHostCheck.java" -File | Select-Object -ExpandProperty FullName)
& cargo build --manifest-path "$root/Cargo.toml" --locked --offline --release --jobs 2 -p sky-player --lib --target-dir $native
if ($LASTEXITCODE) {throw 'Host JNI build failed'}
& "$($t.Jdk)/bin/javac.exe" '-J-XX:ActiveProcessorCount=2' "-J-Djava.io.tmpdir=$dir" -encoding UTF-8 -proc:none -cp $t.Compile -d $classes @sources
if ($LASTEXITCODE) {throw 'Move tests compilation failed'}
$options = @('-Djava.awt.headless=true', '-XX:ActiveProcessorCount=2', "-Djava.io.tmpdir=$dir",
    '-Drobolectric.offline=true', "-Drobolectric.dependency.dir=$($t.Runtime)",
    "-Djava.library.path=$native/release","-Dsky.destination=$output",
    "-Dsky.image=$((Resolve-Path -LiteralPath $Image).Path)",
    "-Dsky.commands=$((Resolve-Path -LiteralPath $InputPath).Path)")
if ($CompareApproved) {
    $options += "-Dsky.approved=$root/private/capacites-preview"
    $options += "-Dsky.scene=$root/target/evidence/continuity/fight/38369.gl.png"
}
& "$($t.Jdk)/bin/java.exe" @options -cp "$classes;$($t.Run)" org.junit.runner.JUnitCore org.skyfoundation.player.MovesCheck
if ($LASTEXITCODE) {throw 'Move tests failed'}
if ((Get-FileHash -LiteralPath $Image).Hash -ne $ExpectedSha256) {throw 'Image changed'}
