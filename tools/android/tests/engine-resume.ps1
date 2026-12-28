# Host-only JNI verification. Three processes, one temporary app root, no device.
param(
    [Parameter(Mandatory)][string]$Image,
    [Parameter(Mandatory)][string]$ExpectedSha256,
    [Parameter(Mandatory)][string]$FirstInputs,
    [Parameter(Mandatory)][string]$ResumeInputs,
    [Parameter(Mandatory)][string]$Reference,
    [switch]$ReuseHostLibrary
)
$ErrorActionPreference='Stop'
$root=(Resolve-Path "$PSScriptRoot/../../..").Path
$work=Join-Path $root 'target/engine-resume'
$classes=Join-Path $work 'classes'
$engine=(Get-ChildItem "$env:ProgramFiles/Unity/Hub/Editor/*/Editor/Data/PlaybackEngines/AndroidPlayer" -Directory | Sort-Object FullName -Descending | Select-Object -First 1).FullName
$jdk=if($env:JAVA_HOME){$env:JAVA_HOME}else{Join-Path $engine 'OpenJDK'}
$sdk=if($env:ANDROID_SDK_ROOT){$env:ANDROID_SDK_ROOT}else{Join-Path $engine 'SDK'}
$jar=Join-Path $sdk 'platforms/android-36/android.jar'
if($ExpectedSha256 -notmatch '^[a-fA-F0-9]{64}$' -or (Get-FileHash -LiteralPath $Image).Hash -ne $ExpectedSha256){throw 'Source mismatch'}
$source=Join-Path $Reference 'target/evidence/qa-slot/profiles/local/saves/normal1/g00000000000000000001'
$files=@($Image,$FirstInputs,$ResumeInputs,"$source/save.sav","$source/metadata.json","$Reference/result.log","$Reference/resume.log")
$before=(Get-FileHash -LiteralPath $files).Hash
New-Item $classes -ItemType Directory -Force | Out-Null
if($ReuseHostLibrary){
    $native=Join-Path $root 'target/displays-host/native/release'
}else{
    & cargo build --manifest-path "$root/Cargo.toml" --jobs 2 --locked --offline --release -p sky-player --lib --target-dir "$work/native"
    if($LASTEXITCODE){throw 'Host library failed'}
    $native=Join-Path $work 'native/release'
}
if(!(Test-Path -LiteralPath "$native/sky_player.dll")){throw 'Missing Windows JNI library'}
$src=@(Get-ChildItem "$root/apps/android-player/src/*.java","$PSScriptRoot/DisplaysHostCheck.java","$PSScriptRoot/EngineResume*.java" -File|Select-Object -ExpandProperty FullName)
& "$jdk/bin/javac.exe" -encoding UTF-8 -cp $jar -d $classes @src
if($LASTEXITCODE){throw 'Host compilation failed'}
$scratch=(New-Item -ItemType Directory -Path (Join-Path $work ('run-'+[guid]::NewGuid().ToString('N')))).FullName
$options=@('-Xmx192m','-Djava.awt.headless=true',"-Djava.io.tmpdir=$work","-Djava.library.path=$native",'-cp',"$classes;$jar")
try {
    & "$jdk/bin/java.exe" @options org.skyfoundation.player.EngineResumeIntegrityCheck
    if($LASTEXITCODE){throw 'Host integrity controls failed'}
    foreach ($phase in 0..2) {
        $route=if($phase -eq 0){$FirstInputs}else{$ResumeInputs}
        & "$jdk/bin/java.exe" @options org.skyfoundation.player.EngineResumeCheck $phase $scratch $Image $route $Reference
        if($LASTEXITCODE){throw "JNI verification failed at phase $phase"}
    }
} finally {
    $location=(Resolve-Path -LiteralPath $scratch).Path
    if([IO.Path]::GetDirectoryName($location) -ne (Resolve-Path -LiteralPath $work).Path -or
       [IO.Path]::GetFileName($location) -notmatch '^run-[0-9a-f]{32}$'){throw 'Unexpected scratch path'}
    Remove-Item -LiteralPath $location -Recurse -Force
    if(($before -join '|') -ne ((Get-FileHash -LiteralPath $files).Hash -join '|')){throw 'Reference changed'}
}
