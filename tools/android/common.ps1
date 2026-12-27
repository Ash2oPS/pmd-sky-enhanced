# Windows host. Environment changes are scoped to this PowerShell process.
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '../..')).Path
Set-Location -LiteralPath $root
if (-not $env:ANDROID_SDK_ROOT) { $env:ANDROID_SDK_ROOT = $env:ANDROID_HOME }
$players = Get-ChildItem -Path "$env:ProgramFiles\Unity\Hub\Editor\*\Editor\Data\PlaybackEngines\AndroidPlayer" -Directory -ErrorAction SilentlyContinue
$player = $players | Sort-Object FullName -Descending | Select-Object -First 1
if ($player) {
    if (-not $env:ANDROID_SDK_ROOT) { $env:ANDROID_SDK_ROOT = Join-Path $player.FullName 'SDK' }
    if (-not $env:ANDROID_NDK_HOME) { $env:ANDROID_NDK_HOME = Join-Path $player.FullName 'NDK' }
    if (-not $env:JAVA_HOME) { $env:JAVA_HOME = Join-Path $player.FullName 'OpenJDK' }
}
foreach ($name in 'ANDROID_SDK_ROOT','ANDROID_NDK_HOME','JAVA_HOME') {
    $location = [Environment]::GetEnvironmentVariable($name)
    if (-not $location -or -not (Test-Path -LiteralPath $location -PathType Container)) {
        throw "Set $name to the local tool directory."
    }
}
$sdk = $env:ANDROID_SDK_ROOT
$androidJar = Join-Path $sdk 'platforms/android-36/android.jar'
$buildTools = Join-Path $sdk 'build-tools/36.0.0'
$adb = Join-Path $sdk 'platform-tools/adb.exe'
$llvm = Join-Path $env:ANDROID_NDK_HOME 'toolchains/llvm/prebuilt/windows-x86_64/bin'
$jdk = Join-Path $env:JAVA_HOME 'bin'
$env:CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS = '-C link-arg=-Wl,-z,max-page-size=16384 -C link-arg=-Wl,-z,common-page-size=16384'
$target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $root 'target' }
$releaseDir = Join-Path $target 'aarch64-linux-android/release'
$package = 'org.skyfoundation.probe'
$apk = Join-Path $target 'android/sky-lab.apk'

function Invoke-SkyCommand([string]$Tool, [string[]]$Arguments) {
    & $Tool @Arguments
    if ($LASTEXITCODE -ne 0) { throw "$Tool failed ($LASTEXITCODE)" }
}

function Assert-SkyDevice([string]$Serial) {
    if ($Serial -notmatch '^[a-zA-Z0-9._:-]+$') { throw 'Pass -Serial from adb devices -l.' }
    $lines = Invoke-SkyCommand $adb @('devices','-l')
    if (-not ($lines -match ('^' + [regex]::Escape($Serial) + '\s+device\s'))) {
        throw 'Selected device is absent or not authorized.'
    }
    $model = Invoke-SkyCommand $adb @('-s',$Serial,'shell','getprop','ro.product.model')
    $abi = Invoke-SkyCommand $adb @('-s',$Serial,'shell','getprop','ro.product.cpu.abilist')
    if ($abi -notmatch 'arm64-v8a') { throw 'Expected an ARM64 Android device.' }
    Write-Host "Device $model ($abi)"
}

function Invoke-SkyNdk([string[]]$Arguments) {
    Invoke-SkyCommand cargo (@('ndk','--target','arm64-v8a','--platform','26') + $Arguments)
}
