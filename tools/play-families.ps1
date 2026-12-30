# Open the optional roster with its own local playthrough collection.
#Requires -Version 7.2
[CmdletBinding()]
param()
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path -LiteralPath "$PSScriptRoot/..").Path
$player = Join-Path $root 'target/release/sky-desktop.exe'
if (Get-Process -Name sky-desktop -ErrorAction SilentlyContinue) {
    throw 'An existing player is running. Leave its session intact.'
}
if (!(Test-Path -LiteralPath $player -PathType Leaf)) {
    throw 'Build the desktop player with cargo build --locked --release -p sky-desktop.'
}
Start-Process -FilePath $player -ArgumentList '--families' -WorkingDirectory $root
