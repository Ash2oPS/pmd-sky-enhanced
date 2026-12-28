# Host helpers only. The caller selects the payload and all VM devices.
function Confirm-Artifact([string]$Name, [string]$Hash) {
    $algorithm = if ($Hash.Length -eq 128) { 'SHA512' } else { 'SHA256' }
    if ((Get-FileHash -LiteralPath $Name -Algorithm $algorithm).Hash -ne $Hash) {
        throw "Unexpected digest for $Name"
    }
}

function Confirm-LabTools {
    Confirm-Artifact 'qemu/qemu-system-aarch64.exe' 'abdf15e01074df2509a12b96e57f09e40c649f21bba9a8cb77b89b1412c0ebc6'
    Confirm-Artifact 'boot/Image' 'ee66670649107e2efe319a436c9b9caf84b093d471f73577d54292e5c081b80b'
    Confirm-Artifact 'boot/initramfs-virt' '274289d30bee817d46e285cf4054f7a0e016c93feafd1763066a95f695b88ba0'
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
