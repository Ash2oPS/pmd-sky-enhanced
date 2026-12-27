# Two offline packages with separate identities. No user payload is an APK input.
param([switch]$BuildPlayer)
. "$PSScriptRoot/common.ps1"
foreach ($path in @($androidJar,"$llvm/llvm-strip.exe","$jdk/javac.exe","$buildTools/d8.bat","$buildTools/zipalign.exe","$buildTools/apksigner.bat")) {
    if (-not (Test-Path -LiteralPath $path -PathType Leaf)) { throw "Missing $path" }
}
if ($BuildPlayer) {
    $package = 'org.skyfoundation.player'
    $apk = Join-Path $target 'android/sky-player.apk'
    $crate = 'sky-player'
    $soname = 'libsky_player.so'
    $src = Join-Path $root 'apps/android-player'
    $sources = @(Get-ChildItem -LiteralPath "$src/src" -File -Filter '*.java' | Sort-Object Name | ForEach-Object { $_.FullName })
} else {
    $crate = 'android-lab'
    $soname = 'libandroid_lab.so'
    $src = Join-Path $root 'apps/android-lab'
    $sources = @("$src/java/LabActivity.java","$src/java/SaveProbeReceiver.java")
}
Invoke-SkyNdk @('build','--release','--locked','-p',$crate)
$out = Split-Path -Parent $apk
$null = New-Item -ItemType Directory -Force -Path $out
$work = Join-Path $out ('lab-' + [guid]::NewGuid().ToString('N'))
$lib = Join-Path $work "lib/arm64-v8a/$soname"
$null = New-Item -ItemType Directory -Path "$work/classes","$work/dex","$work/lib/arm64-v8a" -Force
Invoke-SkyCommand "$llvm/llvm-strip.exe" @('--strip-unneeded',"$releaseDir/$soname",'-o',$lib)
$layout = Invoke-SkyCommand "$llvm/llvm-readelf.exe" @('-lW',$lib)
$segments = @($layout | Where-Object { $_ -match '^\s*LOAD\s+' })
if ($segments.Count -lt 2 -or ($segments | Where-Object { $_ -notmatch '0x4000\s*$' })) {
    throw 'Expected 16 KiB ELF load segment alignment.'
}
Invoke-SkyCommand "$jdk/javac.exe" (@('-Xlint:all','-Werror','-encoding','UTF-8','-source','8','-target','8','-bootclasspath',"$androidJar;$buildTools/core-lambda-stubs.jar",
    '-d',"$work/classes") + $sources)
Invoke-SkyCommand "$jdk/jar.exe" @('cf',"$work/classes.jar",'-C',"$work/classes",'.')
Invoke-SkyCommand "$buildTools/d8.bat" @('--release','--min-api','26','--lib',$androidJar,'--output',"$work/dex","$work/classes.jar")
Invoke-SkyCommand "$buildTools/aapt2.exe" @('link','--manifest',"$src/AndroidManifest.xml",'-I',$androidJar,'-o',"$work/base.apk")
Invoke-SkyCommand "$jdk/jar.exe" @('--update','--file',"$work/base.apk",'--no-compress','--date=2020-01-01T00:00:00Z',
    '-C',"$work/dex",'classes.dex','-C',$work,"lib/arm64-v8a/$soname")
Invoke-SkyCommand "$buildTools/zipalign.exe" @('-f','-P','16','4',"$work/base.apk","$work/aligned.apk")
# Local development identities only. Keep the player key across updates.
$aliasName = if ($BuildPlayer) { 'player' } else { 'lab' }
$key = Join-Path $root "private/android/$aliasName-debug.keystore"
$null = New-Item -ItemType Directory -Force -Path (Split-Path -Parent $key)
$keyArgs = @('-storepass','android','-keypass','android')
$signPass = 'pass:android'
if ($BuildPlayer) {
    $pass = Join-Path $root 'private/android/player-local.password'
    if ((Test-Path -LiteralPath $key) -ne (Test-Path -LiteralPath $pass)) {
        throw 'Restore the local player signing pair. Never delete existing app data.'
    }
    if (-not (Test-Path -LiteralPath $pass)) {
        $random = [byte[]]::new(32)
        $rng = [Security.Cryptography.RandomNumberGenerator]::Create()
        try { $rng.GetBytes($random) } finally { $rng.Dispose() }
        $file = [IO.File]::Open($pass, [IO.FileMode]::CreateNew, [IO.FileAccess]::Write)
        try {
            $bytes = [Text.Encoding]::ASCII.GetBytes([Convert]::ToBase64String($random))
            $file.Write($bytes, 0, $bytes.Length)
        } finally { $file.Dispose() }
    }
    $keyArgs = @('-storepass:file',$pass,'-keypass:file',$pass)
    $signPass = "file:$pass"
}
if (-not (Test-Path -LiteralPath $key -PathType Leaf)) {
    Invoke-SkyCommand "$jdk/keytool.exe" (@('-genkeypair','-keystore',$key,
        '-alias',$aliasName,'-dname',"CN=Local $aliasName, O=Android, C=FR",'-keyalg','RSA','-keysize','2048','-validity','3650','-noprompt') + $keyArgs)
}
Invoke-SkyCommand "$buildTools/apksigner.bat" @('sign','--ks',$key,'--ks-pass',$signPass,'--ks-key-alias',$aliasName,
    '--v4-signing-enabled','false','--out',"$work/signed.apk","$work/aligned.apk")
Invoke-SkyCommand "$buildTools/apksigner.bat" @('verify','--verbose',"$work/signed.apk")
Invoke-SkyCommand "$buildTools/zipalign.exe" @('-c','-P','16','4',"$work/signed.apk")
$badging = Invoke-SkyCommand "$buildTools/aapt.exe" @('dump','badging',"$work/signed.apk")
$version = if ($BuildPlayer) { 8 } else { 1 }
if (-not ($badging -like "package: name='$package' versionCode='$version'*") -or
    -not ($badging -eq "native-code: 'arm64-v8a'") -or ($badging -like 'uses-permission*')) {
    $badging
    throw 'Unexpected application identity, ABI or permission.'
}
$entries = Invoke-SkyCommand "$jdk/jar.exe" @('tf',"$work/signed.apk")
$manifest = Invoke-SkyCommand "$buildTools/aapt.exe" @('dump','xmltree',"$work/signed.apk",'AndroidManifest.xml')
if ($BuildPlayer) {
    if (-not ($badging -like "launchable-activity: name='$package.PlayerActivity'*") -or
        -not ($manifest -match 'android.intent.category.LAUNCHER') -or
        ($manifest -match 'android.permission.|SaveProbeReceiver|LabActivity')) {
        throw 'Unexpected player manifest.'
    }
    $exports = Invoke-SkyCommand "$llvm/llvm-nm.exe" @('-D','--defined-only',$lib)
    foreach ($method in 'open','poll','frame','relief','flush','close') {
        if (-not ($exports -match "Java_org_skyfoundation_player_PlayerActivity_$method$")) {
            throw "JNI export missing for $method"
        }
    }
} elseif (@($manifest -match 'android:permission\(.*\)="android\.permission\.DUMP"').Count -ne 2 -or
    -not ($manifest -match 'SaveProbeReceiver') -or -not ($manifest -match 'LabActivity')) {
    throw 'Missing lab entry point or caller permission.'
}
foreach ($entry in $entries) {
    if ($entry -ne "lib/arm64-v8a/$soname" -and
        $entry -notmatch ('^(AndroidManifest\.xml|resources\.arsc|classes\.dex|META-INF/(' + $aliasName + '\.(SF|RSA)|MANIFEST\.MF))$')) {
        throw "Unexpected APK entry $entry"
    }
}
Copy-Item -LiteralPath "$work/signed.apk" -Destination $apk -Force
$badging | Select-String 'package:|native-code:|sdkVersion|targetSdkVersion'
Get-FileHash -LiteralPath $apk | Format-List Path,Hash
# Only discard intermediates made in our own fresh, resolved work folder.
$absolute = (Resolve-Path -LiteralPath $work).Path
if ((Split-Path -Parent $absolute) -eq (Resolve-Path -LiteralPath $out).Path -and
    (Split-Path -Leaf $absolute) -match '^lab-[a-f0-9]{32}$') {
    Remove-Item -LiteralPath $absolute -Recurse -Force
}
