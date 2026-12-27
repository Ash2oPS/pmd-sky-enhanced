# No installation, app launch or device selection.
. "$PSScriptRoot/common.ps1"
foreach ($path in @($androidJar,$adb,"$llvm/llvm-readelf.exe","$llvm/llvm-strip.exe",
    "$jdk/keytool.exe","$jdk/javac.exe","$jdk/jar.exe","$buildTools/d8.bat","$buildTools/core-lambda-stubs.jar",
    "$buildTools/aapt2.exe","$buildTools/aapt.exe","$buildTools/zipalign.exe","$buildTools/apksigner.bat")) {
    if (-not (Test-Path -LiteralPath $path -PathType Leaf)) { throw "Missing $path" }
}
Get-Content -LiteralPath "$env:ANDROID_NDK_HOME/source.properties" | Select-String 'Pkg.Revision'
Invoke-SkyCommand "$jdk/javac.exe" @('-version')
Invoke-SkyCommand "$llvm/clang.exe" @('--version') | Select-Object -First 1
Invoke-SkyCommand $adb @('version')
Write-Host 'Android SDK 36, Build Tools 36.0.0, NDK, JDK and adb are present.'
