# Build only. The Windows test uses ordinary arrays and opens no device.
param([ValidateSet('arm64-v8a','armeabi-v7a','x86_64')][string]$Abi='arm64-v8a')
. "$PSScriptRoot/common.ps1"
$source = Join-Path $root 'experiments/audio-probe/native/silent.cpp'
$directory = Join-Path $target 'android'
$null = New-Item -ItemType Directory -Force -Path $directory
$vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio/Installer/vswhere.exe'
$install = Invoke-SkyCommand $vswhere @('-latest','-products','*','-requires','Microsoft.VisualStudio.Component.VC.Tools.x86.x64','-property','installationPath')
$vc = Get-ChildItem "$install/VC/Tools/MSVC" -Directory | Sort-Object { [version]$_.Name } -Descending | Select-Object -First 1
$kits = (Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows Kits\Installed Roots').KitsRoot10
$version = Get-ChildItem "$kits/Include" -Directory | Where-Object { Test-Path "$($_.FullName)/ucrt/stdio.h" } | Sort-Object { [version]$_.Name } -Descending | Select-Object -First 1 -ExpandProperty Name
$hostTest = Join-Path $directory 'silent-host.exe'
Invoke-SkyCommand "$($vc.FullName)/bin/Hostx64/x64/cl.exe" @(
    '/nologo','/std:c++17','/W4','/WX','/EHsc','/O2','/MT',
    "/I$($vc.FullName)/include","/I$kits/Include/$version/ucrt","/I$kits/Include/$version/um",
    "/I$kits/Include/$version/shared","/Fo$directory/silent-host.obj","/Fe$hostTest",$source,
    '/link',"/LIBPATH:$($vc.FullName)/lib/x64","/LIBPATH:$kits/Lib/$version/ucrt/x64","/LIBPATH:$kits/Lib/$version/um/x64"
)
Invoke-SkyCommand $hostTest @()
switch ($Abi) {
    'arm64-v8a' { $triple = 'aarch64-linux-android28'; $file = 'silent-audio' }
    'armeabi-v7a' { $triple = 'armv7a-linux-androideabi28'; $file = 'silent-audio-v7a' }
    'x86_64' { $triple = 'x86_64-linux-android28'; $file = 'silent-audio-x86_64' }
}
$binary = Join-Path $directory $file
Invoke-SkyCommand "$llvm/clang++.exe" @(
    "--target=$triple",'-std=c++17','-O2','-Wall','-Wextra','-Werror','-fno-exceptions','-fno-rtti',
    '-static-libstdc++','-Wl,-z,max-page-size=16384','-Wl,-z,common-page-size=16384',
    $source,'-laaudio','-o',$binary
)
Invoke-SkyCommand "$llvm/llvm-readelf.exe" @('-h','-d',$binary) | Select-String 'Machine:|NEEDED'
Write-Host "Built $binary ($Abi). No device accessed."
