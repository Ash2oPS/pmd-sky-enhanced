#requires -Version 7.3
# Publish a portable selection from user-supplied folders. This script is
# offline and never sends the artwork or the optional address anywhere.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$Source,
    [Parameter(Mandatory)][ValidatePattern('\A[a-zA-Z0-9_-]{1,48}\z')][string]$SetName,
    [ValidateSet('Both','Portraits','Sprites')][string]$Content = 'Both',
    [string]$UpdateUrl,
    [switch]$Modified,
    [switch]$Families
)
Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path -LiteralPath "$PSScriptRoot/../..").Path
$src = (Resolve-Path -LiteralPath $Source).Path
$tracker = Join-Path $src 'tracker.json'
$private = Join-Path $root 'private'
$target = Join-Path $root 'target'
foreach ($folder in $private,$target) {
    $null = [IO.Directory]::CreateDirectory($folder)
    if ((Get-Item -LiteralPath $folder -Force).Attributes -band [IO.FileAttributes]::ReparsePoint) {
        throw 'Expected a local project directory.'
    }
}
foreach ($item in $src,$tracker) {
    $current = Get-Item -LiteralPath $item -Force
    if ($current.FullName -match '^[\\/]{2}' -or ($current.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
        throw 'Use an ordinary local folder and metadata file.'
    }
}
if ($UpdateUrl -and ($UpdateUrl.Length -gt 2048 -or
    $UpdateUrl -cnotmatch '\Ahttps://[a-zA-Z0-9.-]+(:[0-9]+)?/[^\s?@#\\]+\z' -or
    $UpdateUrl -match '[^\x21-\x7e]' -or ![Uri]::IsWellFormedUriString($UpdateUrl,[UriKind]::Absolute))) {
    throw 'Expected an HTTPS file address without credentials or query.'
}
$out = Join-Path $private "visuals-$SetName"
if (Test-Path -LiteralPath $out) { throw 'Choose a new pack name.' }
$work = New-Item -ItemType Directory -Path (Join-Path $target ('pack-' + [Guid]::NewGuid().ToString('N')))
$art = (New-Item -ItemType Directory -Path (Join-Path $work.FullName 'art')).FullName
$stage = (New-Item -ItemType Directory -Path (Join-Path $work.FullName 'portable')).FullName
$table = Join-Path $work.FullName 'catalog.tsv'
& "$PSScriptRoot/catalog.ps1" -Tracker $tracker -OutputPath $table -Families:$Families
$jdk = $env:JAVA_HOME
if (!$jdk -and $IsWindows) {
    $jdk = Get-ChildItem "$env:ProgramFiles/Unity/Hub/Editor/*/Editor/Data/PlaybackEngines/AndroidPlayer/OpenJDK" -Directory -ErrorAction SilentlyContinue |
        Sort-Object FullName -Descending | Select-Object -First 1 -ExpandProperty FullName
}
$javac = if ($jdk) { Join-Path $jdk 'bin/javac' } else { 'javac' }
$java = if ($jdk) { Join-Path $jdk 'bin/java' } else { 'java' }
& $javac -encoding UTF-8 --release 17 -proc:none -classpath $work.FullName -d $work.FullName "$PSScriptRoot/PackFaces.java" "$PSScriptRoot/PackMotions.java"
if ($LASTEXITCODE) { throw 'Cannot compile the offline converters.' }
$options = @()
if ($Modified) { $options += '--modified' }
foreach ($category in 'Portraits','Sprites') {
    if ($Content -notin 'Both',$category) { continue }
    $name = if ($category -eq 'Portraits') { 'faces' } else { 'motions' }
    $class = if ($category -eq 'Portraits') { 'PackFaces' } else { 'PackMotions' }
    & $java '-Djava.awt.headless=true' -Xmx192m -cp $work.FullName $class $src $table (Join-Path $art "$name.sky") @options
    if ($LASTEXITCODE) { throw "Cannot prepare $category." }
}
$pack = Join-Path $stage "$SetName.skypack"
& cargo run --manifest-path "$root/Cargo.toml" --locked --offline --quiet --release -p sky-art --bin sky-pack -- $art $pack
if ($LASTEXITCODE) { throw 'Portable pack refused.' }
if ($UpdateUrl) {
    [IO.File]::WriteAllText((Join-Path $stage "$SetName.skysource"),$UpdateUrl,[Text.UTF8Encoding]::new($false))
}
$size = (Get-Item -LiteralPath $pack).Length
[IO.Directory]::Move($stage,$out)
Write-Output "pack=private/visuals-$SetName/$SetName.skypack bytes=$size"
if ($UpdateUrl) { Write-Output "descriptor=private/visuals-$SetName/$SetName.skysource" }
