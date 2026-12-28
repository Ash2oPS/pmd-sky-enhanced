# Windows / PowerShell 7. Offline, synthetic ARM64 tests only. See M01-arm64.md.
[CmdletBinding()]
param([switch]$Prepare, [string]$Llvm)

$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$root = (Resolve-Path "$PSScriptRoot/../..").Path
$lab = Join-Path $root 'target/arm64-lab'
if (!$Llvm) {
    $ndk = $env:ANDROID_NDK_HOME
    if (!$ndk) {
        $ndk = (Get-ChildItem "$env:ProgramFiles/Unity/Hub/Editor/*/Editor/Data/PlaybackEngines/AndroidPlayer/NDK" -Directory |
            Sort-Object FullName -Descending | Select-Object -First 1).FullName
    }
    if (!$ndk) { throw 'Specify -Llvm pointing to the clang and llvm-ar directory.' }
    $Llvm = Join-Path $ndk 'toolchains/llvm/prebuilt/windows-x86_64/bin'
}

function Confirm-Artifact([string]$Name, [string]$Hash) {
    $algorithm = if ($Hash.Length -eq 128) { 'SHA512' } else { 'SHA256' }
    if ((Get-FileHash -LiteralPath $Name -Algorithm $algorithm).Hash -ne $Hash) {
        throw "Unexpected digest for $Name"
    }
}

# Extract verified archives locally. Never execute installers or attach a disk.
function Expand-Lab {
    Confirm-Artifact '7zr.exe' 'e80db2dad715a6c5adabe292d31ed54e11f4e9b99ca349827b50573b175891bc'
    Confirm-Artifact '7z2606-x64.exe' '9b697f65ecc2d9b0152f5ee96d72dde522a7827690349d9307935dacf40f42ec'
    Confirm-Artifact 'qemu-w64-setup-20261218.exe' 'ce9e978ccf715a9cb987c7097ce7e99eb60567af771672eb215895943e89e3e0fa86dafa21394cd4dcfcb9b3f796515c43daa3dd1bef8983917bcc0466a6d2c8'
    Confirm-Artifact 'alpine-virt-3.22.8-aarch64.iso' '143880c10ba21b124cf73877f11e257c348d977879c699b28a23b7bd2b652b55bbdc895f3b6549c58781dda7a69e729dd68b9b7638299cbe09c6178dd45cdfb3'
    & ./7zr.exe x -y 7z2606-x64.exe -oextractor '7z.exe' '7z.dll'
    & ./extractor/7z.exe x -y -oqemu qemu-w64-setup-20261218.exe '*.dll' 'qemu-system-aarch64.exe' 'share/*'
    tar.exe -xf alpine-virt-3.22.8-aarch64.iso boot/vmlinuz-virt boot/initramfs-virt
    # ARM64 EFI zboot header. The payload offset and length are little endian.
    $bytes = [IO.File]::ReadAllBytes("$lab/boot/vmlinuz-virt")
    $payload = [IO.MemoryStream]::new($bytes, [BitConverter]::ToInt32($bytes,8), [BitConverter]::ToInt32($bytes,12))
    $gz = [IO.Compression.GZipStream]::new($payload, [IO.Compression.CompressionMode]::Decompress)
    $kernel = [IO.File]::Create("$lab/boot/Image")
    try { $gz.CopyTo($kernel) } finally { $kernel.Dispose(); $gz.Dispose() }
}

function Build-Binary([string[]]$Arguments, [string]$Name) {
    $items = cargo @Arguments --release --locked --offline --target aarch64-unknown-linux-musl --message-format=json-render-diagnostics |
        ConvertFrom-Json | Where-Object { $_.reason -eq 'compiler-artifact' -and $_.target.name -eq $Name -and $_.executable }
    if (@($items).Count -ne 1) { throw "Missing or ambiguous executable for $Name" }
    $bytes = [IO.File]::ReadAllBytes($items.executable)
    if ([BitConverter]::ToUInt32($bytes,0) -ne 0x464c457f -or [BitConverter]::ToUInt16($bytes,18) -ne 183) {
        throw "Expected AArch64 ELF for $Name"
    }
    return ,$bytes
}

# Linux initramfs accepts a compressed archive followed by aligned newc records.
function Add-Record([IO.Stream]$Stream, [int]$Inode, [string]$Name, [byte[]]$Data) {
    $fields = $Inode,0x81ed,0,0,1,1,$Data.Length,0,0,0,0,($Name.Length+1),0
    $header = '070701' + (($fields | ForEach-Object { $_.ToString('x8') }) -join '') + $Name + [char]0
    foreach ($chunk in ([Text.Encoding]::ASCII.GetBytes($header), $Data)) {
        while ($Stream.Position % 4) { $Stream.WriteByte(0) }
        $Stream.Write($chunk,0,$chunk.Length)
    }
}

Push-Location -LiteralPath $lab
try {
    if ($Prepare) { Expand-Lab }
    Confirm-Artifact 'qemu/qemu-system-aarch64.exe' 'abdf15e01074df2509a12b96e57f09e40c649f21bba9a8cb77b89b1412c0ebc6'
    Confirm-Artifact 'boot/Image' 'ee66670649107e2efe319a436c9b9caf84b093d471f73577d54292e5c081b80b'
    Confirm-Artifact 'boot/initramfs-virt' '274289d30bee817d46e285cf4054f7a0e016c93feafd1763066a95f695b88ba0'
    $env:CARGO_TARGET_DIR = "$lab/cargo"
    $env:CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER = 'rust-lld'
    $env:CC_aarch64_unknown_linux_musl = "$Llvm/clang.exe"
    $env:CFLAGS_aarch64_unknown_linux_musl = '-ffreestanding'
    $env:AR_aarch64_unknown_linux_musl = "$Llvm/llvm-ar.exe"
    $tests = Build-Binary @('test','--no-run','-p','sky-nds','--lib') 'sky_nds'
    $boundary = Build-Binary @('build','-p','exec-probe','--bin','boundary-probe') 'boundary-probe'
    $init = @'
#!/bin/sh
export PATH=/bin:/sbin
/bin/busybox mount -t proc proc /proc
/bin/busybox mount -t devtmpfs devtmpfs /dev
/bin/busybox uname -a
echo SKY_SUITE_BEGIN
if /sky-tests busproof --test-threads=1 && /sky-tests cpu:: --skip translate:: --test-threads=1 && /boundary --generated; then
    echo SKY_SUITE_PASS
else
    echo SKY_SUITE_FAIL
fi
/bin/busybox poweroff -f
'@
    [IO.File]::Copy("$lab/boot/initramfs-virt","$lab/boot/tests.cpio",$true)
    $archive = [IO.File]::OpenWrite("$lab/boot/tests.cpio")
    try {
        $archive.Position = $archive.Length
        Add-Record $archive 10000 'sky-tests' $tests
        Add-Record $archive 10001 'boundary' $boundary
        Add-Record $archive 10002 'sky-init' ([Text.Encoding]::ASCII.GetBytes(($init -replace "\r","") + "`n"))
        Add-Record $archive 10003 'TRAILER!!!' @()
    } finally { $archive.Dispose() }
    $machine = '-M virt -accel tcg -cpu cortex-a72 -smp 1 -m 768 -nic none -nodefaults -display none -monitor none -serial stdio -no-reboot'
    $boot = '-kernel boot/Image -initrd boot/tests.cpio -append "console=ttyAMA0 rdinit=/sky-init panic=1 quiet"'
    $proc = Start-Process -FilePath "$lab/qemu/qemu-system-aarch64.exe" -WindowStyle Hidden -PassThru `
        -ArgumentList "$machine $boot" -WorkingDirectory $lab `
        -RedirectStandardOutput "$lab/results.log" -RedirectStandardError "$lab/diagnostics.log"
    if (!$proc.WaitForExit(300000)) { $proc.Kill(); throw 'ARM64 lab timeout' }
    Get-Content diagnostics.log
    Get-Content results.log
    if ($proc.ExitCode -ne 0 -or !(Select-String '^SKY_SUITE_PASS' results.log -Quiet) -or
        @(Select-String '^test result: ok\. [1-9]' results.log).Count -ne 2 -or
        !(Select-String '^host=aarch64-linux ' results.log -Quiet)) { throw 'ARM64 lab failed' }
} finally { Pop-Location }
