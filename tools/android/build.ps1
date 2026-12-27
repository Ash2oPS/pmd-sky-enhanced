# Package the offline test Activity without Gradle or network services.
. "$PSScriptRoot/common.ps1"
foreach ($path in @($androidJar,"$llvm/llvm-strip.exe","$jdk/javac.exe","$buildTools/d8.bat","$buildTools/zipalign.exe","$buildTools/apksigner.bat")) {
    if (-not (Test-Path -LiteralPath $path -PathType Leaf)) { throw "Missing $path" }
}
Invoke-SkyNdk @('build','--release','--locked','-p','android-lab')
$out = Split-Path -Parent $apk
$null = New-Item -ItemType Directory -Force -Path $out
$work = Join-Path $out ('lab-' + [guid]::NewGuid().ToString('N'))
$lib = Join-Path $work 'lib/arm64-v8a/libandroid_lab.so'
$null = New-Item -ItemType Directory -Path "$work/classes","$work/dex","$work/lib/arm64-v8a" -Force
$src = Join-Path $root 'apps/android-lab'
Invoke-SkyCommand "$llvm/llvm-strip.exe" @('--strip-unneeded',"$releaseDir/libandroid_lab.so",'-o',$lib)
$layout = Invoke-SkyCommand "$llvm/llvm-readelf.exe" @('-lW',$lib)
$segments = @($layout | Where-Object { $_ -match '^\s*LOAD\s+' })
if ($segments.Count -lt 2 -or ($segments | Where-Object { $_ -notmatch '0x4000\s*$' })) {
    throw 'Expected 16 KiB ELF load segment alignment.'
}
Invoke-SkyCommand "$jdk/javac.exe" @('-encoding','UTF-8','-source','8','-target','8','-bootclasspath',"$androidJar;$buildTools/core-lambda-stubs.jar",
    '-d',"$work/classes","$src/java/LabActivity.java","$src/java/SaveProbeReceiver.java")
Invoke-SkyCommand "$jdk/jar.exe" @('cf',"$work/classes.jar",'-C',"$work/classes",'.')
Invoke-SkyCommand "$buildTools/d8.bat" @('--release','--min-api','26','--lib',$androidJar,'--output',"$work/dex","$work/classes.jar")
Invoke-SkyCommand "$buildTools/aapt2.exe" @('link','--manifest',"$src/AndroidManifest.xml",'-I',$androidJar,'-o',"$work/base.apk")
Invoke-SkyCommand "$jdk/jar.exe" @('--update','--file',"$work/base.apk",'--no-compress','--date=2020-01-01T00:00:00Z',
    '-C',"$work/dex",'classes.dex','-C',$work,'lib/arm64-v8a/libandroid_lab.so')
Invoke-SkyCommand "$buildTools/zipalign.exe" @('-f','-P','16','4',"$work/base.apk","$work/aligned.apk")
# A disposable lab identity, never an application publishing key.
$key = Join-Path $root 'private/android/lab-debug.keystore'
$null = New-Item -ItemType Directory -Force -Path (Split-Path -Parent $key)
if (-not (Test-Path -LiteralPath $key -PathType Leaf)) {
    Invoke-SkyCommand "$jdk/keytool.exe" @('-genkeypair','-keystore',$key,'-storepass','android','-keypass','android',
        '-alias','lab','-dname','CN=Local Lab, O=Android, C=FR','-keyalg','RSA','-keysize','2048','-validity','3650','-noprompt')
}
Invoke-SkyCommand "$buildTools/apksigner.bat" @('sign','--ks',$key,'--ks-pass','pass:android','--ks-key-alias','lab',
    '--v4-signing-enabled','false','--out',"$work/signed.apk","$work/aligned.apk")
Invoke-SkyCommand "$buildTools/apksigner.bat" @('verify','--verbose',"$work/signed.apk")
Invoke-SkyCommand "$buildTools/zipalign.exe" @('-c','-P','16','4',"$work/signed.apk")
$badging = Invoke-SkyCommand "$buildTools/aapt.exe" @('dump','badging',"$work/signed.apk")
if (-not ($badging -like "package: name='$package' versionCode='1'*") -or
    -not ($badging -eq "native-code: 'arm64-v8a'") -or ($badging -like 'uses-permission*')) {
    $badging
    throw 'Unexpected application identity, ABI or permission.'
}
$entries = Invoke-SkyCommand "$jdk/jar.exe" @('tf',"$work/signed.apk")
$manifest = Invoke-SkyCommand "$buildTools/aapt.exe" @('dump','xmltree',"$work/signed.apk",'AndroidManifest.xml')
if (@($manifest -match 'android:permission\(.*\)="android\.permission\.DUMP"').Count -ne 2 -or
    -not ($manifest -match 'SaveProbeReceiver') -or -not ($manifest -match 'LabActivity')) {
    throw 'Missing lab entry point or caller permission.'
}
foreach ($entry in $entries) {
    if ($entry -notmatch '^(AndroidManifest\.xml|resources\.arsc|classes\.dex|lib/arm64-v8a/libandroid_lab\.so|META-INF/(LAB\.(SF|RSA)|MANIFEST.MF))$') {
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
