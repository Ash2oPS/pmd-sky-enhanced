# Offline packages with separate identities. No user payload is an APK input.
param([switch]$BuildPlayer, [switch]$Preview, [switch]$Release)
if ($Release -and (!$BuildPlayer -or !$Preview)) { throw 'Use -BuildPlayer -Preview -Release to retain the installed identity.' }
if ($Preview -and !$BuildPlayer) { throw 'Use -Preview only with -BuildPlayer.' }
. "$PSScriptRoot/common.ps1"
foreach ($path in @($androidJar,"$llvm/llvm-strip.exe","$jdk/javac.exe","$buildTools/d8.bat","$buildTools/zipalign.exe","$buildTools/apksigner.bat")) {
    if (-not (Test-Path -LiteralPath $path -PathType Leaf)) { throw "Missing $path" }
}
if ($BuildPlayer) {
    . "$PSScriptRoot/release.ps1"
    $package = if ($Preview) { 'org.skyfoundation.player.preview' } else { 'org.skyfoundation.player' }
    $label = if ($Preview -and !$Release) { 'Sky Player Preview' } else { 'Sky Player' }
    $apk = Join-Path $target $(if ($Preview) { 'android/sky-player-preview.apk' } else { 'android/sky-player.apk' })
    if ($Release) { $apk = Join-Path $target 'android/sky-player-release.apk' }
    $aliasName = if ($Preview) { 'preview' } else { 'player' }
    $key = Join-Path $root "private/android/$aliasName-debug.keystore"
    $pass = Join-Path $root "private/android/$aliasName-local.password"
    $hasKey = Test-Path -LiteralPath $key -PathType Leaf
    $hasPass = Test-Path -LiteralPath $pass -PathType Leaf
    if ($hasKey -ne $hasPass -or (!$hasKey -and ($Release -or !$Preview -or (Test-Path -LiteralPath $apk)))) {
        throw 'Restore the matching local signing pair. Use -BuildPlayer -Preview for a separate first installation.'
    }
    foreach ($file in $key,$pass) {
        if ((Test-Path -LiteralPath $file) -and (!(Test-Path -LiteralPath $file -PathType Leaf) -or
            ((Get-Item -LiteralPath $file).Attributes -band [IO.FileAttributes]::ReparsePoint))) {
            throw 'Signing inputs must be regular files.'
        }
    }
    $crate = 'sky-player'
    $soname = 'libsky_player.so'
    $src = Join-Path $root 'apps/android-player'
    $sources = @(Get-ChildItem -LiteralPath "$src/src" -File -Filter '*.java' | Sort-Object Name | ForEach-Object { $_.FullName })
} else {
    $aliasName = 'lab'
    $key = Join-Path $root 'private/android/lab-debug.keystore'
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
$manifestPath = "$src/AndroidManifest.xml"
if ($BuildPlayer) {
    [xml]$sourceManifest = Get-Content -LiteralPath $manifestPath -Raw
    $ns = 'http://schemas.android.com/apk/res/android'
    $base = $sourceManifest.DocumentElement
    $app = $base.SelectSingleNode('application')
    $activities = @($app.SelectNodes('activity'))
    $launcher = @($activities | Where-Object { $_.GetAttribute('name',$ns) -ceq 'org.skyfoundation.player.ImportActivity' })
    $player = @($activities | Where-Object { $_.GetAttribute('name',$ns) -ceq 'org.skyfoundation.player.PlayerActivity' })
    if ($base.GetAttribute('package') -cne 'org.skyfoundation.player' -or
        $app.GetAttribute('usesCleartextTraffic',$ns) -cne 'false' -or
        @($base.SelectNodes('uses-permission')).Count -ne 2 -or
        $base.SelectNodes('uses-permission')[1].GetAttribute('name',$ns) -cne 'android.permission.REQUEST_INSTALL_PACKAGES' -or
        $base.SelectSingleNode('uses-permission').GetAttribute('name',$ns) -cne 'android.permission.INTERNET' -or
        $app.GetAttribute('label',$ns) -cne 'Sky Player' -or $activities.Count -ne 2 -or
        $launcher.Count -ne 1 -or $launcher[0].GetAttribute('exported',$ns) -cne 'true' -or
        $player.Count -ne 1 -or $player[0].GetAttribute('exported',$ns) -cne 'false') {
        throw 'Unexpected player version, component name or exported activity.'
    }
    $null = $base.SetAttribute('versionCode',$ns,[string]$playerCode)
    $null = $base.SetAttribute('versionName',$ns,$playerVersion)
    $null = $app.SetAttribute('debuggable',$ns,(!$Release).ToString().ToLowerInvariant())
    if ($Preview) {
        $base.SetAttribute('package',$package)
        $null = $app.SetAttribute('label',$ns,$label)
        $null = $app.SelectSingleNode('meta-data').SetAttribute('value',$ns,$releaseConfig.repository)
    }
    $manifestPath = "$work/AndroidManifest.xml"
    $sourceManifest.Save($manifestPath)
}
Invoke-SkyCommand "$buildTools/aapt2.exe" @('link','--manifest',$manifestPath,'-I',$androidJar,'-o',"$work/base.apk")
Invoke-SkyCommand "$jdk/jar.exe" @('--update','--file',"$work/base.apk",'--no-compress','--date=2020-01-01T00:00:00Z',
    '-C',"$work/dex",'classes.dex','-C',$work,"lib/arm64-v8a/$soname")
Invoke-SkyCommand "$buildTools/zipalign.exe" @('-f','-P','16','4',"$work/base.apk","$work/aligned.apk")
# Local development identities only. Keep the player key across updates.
$null = New-Item -ItemType Directory -Force -Path (Split-Path -Parent $key)
$keyArgs = @('-storepass','android','-keypass','android')
$signPass = 'pass:android'
if ($BuildPlayer) {
    if ((Test-Path -LiteralPath $key) -ne (Test-Path -LiteralPath $pass)) {
        throw 'Restore the local player signing pair. Never delete existing app data.'
    }
    if (-not (Test-Path -LiteralPath $pass)) {
        if (!$Preview) { throw 'The original player signing pair is required.' }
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
    if ($BuildPlayer -and !$Preview) { throw 'The original player signing key is required.' }
    Invoke-SkyCommand "$jdk/keytool.exe" (@('-genkeypair','-keystore',$key,
        '-alias',$aliasName,'-dname',"CN=Local $aliasName, O=Android, C=FR",'-keyalg','RSA','-keysize','2048','-validity','3650','-noprompt') + $keyArgs)
}
Invoke-SkyCommand "$buildTools/apksigner.bat" @('sign','--ks',$key,'--ks-pass',$signPass,'--ks-key-alias',$aliasName,
    '--v4-signing-enabled','false','--out',"$work/signed.apk","$work/aligned.apk")
Invoke-SkyCommand "$buildTools/apksigner.bat" @('verify','--verbose',"$work/signed.apk")
Invoke-SkyCommand "$buildTools/zipalign.exe" @('-c','-P','16','4',"$work/signed.apk")
$badging = Invoke-SkyCommand "$buildTools/aapt.exe" @('dump','badging',"$work/signed.apk")
$version = if ($BuildPlayer) { $playerCode } else { 1 }
$permissions = @($badging -clike 'uses-permission*')
if (-not ($badging -like "package: name='$package' versionCode='$version'*") -or
    -not ($badging -eq "native-code: 'arm64-v8a'") -or
    $permissions.Count -ne (2 * [int]$BuildPlayer.IsPresent) -or
    ($BuildPlayer -and $permissions[1] -cne "uses-permission: name='android.permission.REQUEST_INSTALL_PACKAGES'") -or
    ($BuildPlayer -and $permissions[0] -cne "uses-permission: name='android.permission.INTERNET'")) {
    $badging
    throw 'Unexpected application identity, ABI or permission.'
}
$entries = Invoke-SkyCommand "$jdk/jar.exe" @('tf',"$work/signed.apk")
$manifest = Invoke-SkyCommand "$buildTools/aapt.exe" @('dump','xmltree',"$work/signed.apk",'AndroidManifest.xml')
if ($BuildPlayer) {
    # aapt badging returns an empty label for a literal without a strings
    # resource. Check the single label in the compiled manifest itself.
    $labels = @($manifest -cmatch '^\s*A: android:label\(')
    if (-not ($badging -clike "package: name='$package' versionCode='$playerCode' versionName='$playerVersion'*") -or
        ($Release -and ($badging -match '^application-debuggable')) -or
        $labels.Count -ne 1 -or $labels[0] -cnotmatch ('^\s*A: android:label\(0x01010001\)="' + [regex]::Escape($label) + '"(?:\s|$)') -or
        -not ($badging -clike "launchable-activity: name='org.skyfoundation.player.ImportActivity'*") -or
        -not ($manifest -match 'android.intent.category.LAUNCHER') -or
        ($manifest -match 'android\.permission\.(?!(?:INTERNET|REQUEST_INSTALL_PACKAGES)")|SaveProbeReceiver|LabActivity')) {
        throw 'Unexpected player manifest.'
    }
    $exports = Invoke-SkyCommand "$llvm/llvm-nm.exe" @('-D','--defined-only',$lib)
    if (-not ($exports -match 'Java_org_skyfoundation_player_CartridgeImport_validateNative$')) {
        throw 'Missing cartridge preflight.'
    }
    foreach ($method in 'open','openMenu','choose','home','atMenu','audio','poll','frame','relief','moves','visuals','flush','close') {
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
