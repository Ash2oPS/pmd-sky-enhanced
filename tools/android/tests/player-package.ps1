# Pure Windows preflight tests. Extract only the selected functions. Neither
# the build nor the deployment script runs, and no SDK executable is invoked.
#Requires -Version 7.2
$ErrorActionPreference = 'Stop'
$directory = (Resolve-Path "$PSScriptRoot/..").Path
$root = (Resolve-Path "$directory/../..").Path
. "$directory/release.ps1"
function Read-PlayerScript([string]$Name) {
    $errors = $null
    $tree = [Management.Automation.Language.Parser]::ParseFile(
        "$directory/$Name.ps1",[ref]$null,[ref]$errors)
    if ($errors) { throw 'Syntax error in player script.' }
    return $tree
}
$build = Read-PlayerScript 'build'
$playerScript = Read-PlayerScript 'player'
# Evaluate only the XML transformation against the real player manifest.
# Never load common.ps1, generate keys, or call the Android package tools.
$transform = @($build.EndBlock.Statements | Where-Object {
    $_.Extent.Text.StartsWith('if ($BuildPlayer)') -and $_.Extent.Text.Contains('$sourceManifest')
})
if ($transform.Count -ne 1) { throw 'Expected one player manifest transformation.' }
$work = Join-Path ([IO.Path]::GetTempPath()) ('sky-manifest-' + [guid]::NewGuid().ToString('N'))
$null = New-Item -ItemType Directory -Path $work
try {
    $BuildPlayer = $true
    $package = $playerPackage
    $label = $playerLabel
    if ($package -cne 'org.skyfoundation.player.preview' -or
        $playerKeyAlias -cne 'preview' -or $label -cne 'Sky Player') {
        throw 'A player build changed the installed identity or launcher label.'
    }
    foreach ($Release in $true, $false) {
        $manifestPath = "$directory/../../apps/android-player/AndroidManifest.xml"
        [xml]$expected = Get-Content -LiteralPath $manifestPath -Raw
        . ([scriptblock]::Create($transform[0].Extent.Text))
        [xml]$actual = Get-Content -LiteralPath $manifestPath -Raw
        $expected.manifest.package = $package
        $expected.manifest.application.label = $label
        $expected.manifest.application.debuggable = (!$Release).ToString().ToLowerInvariant()
        $expected.manifest.application.'meta-data'.value = $releaseConfig.repository
        $expected.manifest.versionName = $playerVersion
        $expected.manifest.versionCode = [string]$playerCode
        if ($actual.OuterXml -cne $expected.OuterXml) { throw 'Incorrect release manifest.' }
    }
} finally {
    $generated = Join-Path $work 'AndroidManifest.xml'
    if (Microsoft.PowerShell.Management\Test-Path -LiteralPath $generated) { Remove-Item -LiteralPath $generated }
    Remove-Item -LiteralPath $work
}
foreach ($name in 'Get-PlayerSigner','Get-PlayerBase','Get-PlayerVersion','Assert-PlayerTarget',
        'Get-CartridgeLayout','Confirm-PlayerData','Install-Player') {
    $definitions = @($playerScript.FindAll({
        param($node)
        $node -is [Management.Automation.Language.FunctionDefinitionAst] -and $node.Name -eq $name
    },$false))
    if ($definitions.Count -ne 1) { throw "Missing or ambiguous $name" }
    . ([scriptblock]::Create($definitions[0].Extent.Text))
}
function Require([bool]$Condition) { if (!$Condition) { throw 'Unexpected player preflight decision.' } }
function Refuses([scriptblock]$Action, [string]$Reason) {
    try { & $Action | Out-Null }
    catch {
        if ($_.Exception.Message -like $Reason) { return }
        throw
    }
    throw "Expected refusal: $Reason"
}

$package = $playerPackage
$apk = 'mock/sky-player.apk'
$buildTools = 'mock'
$adb = 'fixture'
$Serial = 'synthetic'
$model = 'AYN Thor'
$user = '0'
$activeUsers = @('    User 0: installed=true hidden=false')
$version = 15
$versionName = '0.4.0-local'
$base = 'package:/data/app/~~xyz/org.skyfoundation.player.preview-xyz==/base.apk'
$inventory = @("package:$package")
$localSigner = '1' * 64
$remoteSigner = $localSigner
$members = @('cartridge','profiles')
$tag = '3' * 64
$remoteHash = $tag
$Image = $null
$script:installs = @()
function Assert-Available {}
function Get-FileHash([string]$LiteralPath) { @{Hash=$LiteralPath} }
function Test-Path([string]$LiteralPath,[string]$PathType) { return $false }
function Invoke-PlayerShell([string[]]$Command) {
    switch ($Command -join ' ') {
        'getprop ro.product.model' { return $model }
        'am get-current-user' { return $user }
        "pm path $package" { return $base }
        "pm list packages -u $package" { return $inventory }
        "dumpsys package $package" {
            return @("  versionCode=$version minSdk=26","  versionName=$versionName") + $activeUsers
        }
        default { throw 'Unexpected device query.' }
    }
}
function Invoke-Private([string[]]$Command) {
    switch -Wildcard ($Command -join ' ') {
        'ls -A .' { return 'files' }
        'ls -A files' { return $members }
        'ls -A files/cartridge' { return 'game.nds','game.sha256' }
        'test *' { return }
        'stat -c %s */game.nds' { return '134217728' }
        'stat -c %s */game.sha256' { return '64' }
        'cat */game.sha256' { return $tag }
        'sha256sum */game.nds' { return "$remoteHash  game.nds" }
        default { throw 'Unexpected private operation.' }
    }
}
function Invoke-SkyCommand([string]$Tool, [string[]]$Arguments) {
    if ($Tool -ceq "$buildTools/apksigner.bat") {
        return "Signer #1 certificate SHA-256 digest: $remoteSigner"
    }
    if ($Tool -cne $adb) { throw 'Unexpected tool.' }
    if ($Arguments[2] -ceq 'pull') { return }
    if ($Arguments[2] -cne 'install') { throw 'Unexpected deployment action.' }
    $script:installs += ($Arguments -join ' ')
}

Assert-PlayerTarget
Require ((Confirm-PlayerData) -ceq 'files/cartridge')
$members = @('game.nds','game.sha256')
Require ((Confirm-PlayerData) -ceq 'files')
$members = @()
Require ((Confirm-PlayerData) -ceq '')
$members = @('game.nds')
Refuses { Install-Player $localSigner } 'Ambiguous or partial*'
$members += 'game.sha256','cartridge'
Refuses { Install-Player $localSigner } 'Ambiguous or partial*'
$members = @('profiles')
Refuses { Install-Player $localSigner } 'Unpaired save*'
$members = @('.cartridge-pending')
Refuses { Install-Player $localSigner } 'Recover the interrupted*'
$members = @('cartridge')
$remoteHash = '4' * 64
Refuses { Install-Player $localSigner } 'Installed cartridge*'
$remoteHash = $tag
Require ((Get-PlayerVersion) -eq 15)
$version = 16
Refuses { Install-Player $localSigner } 'Refusing downgrade*'
$versionName = '0.4.1-local'
Require ((Get-PlayerVersion) -eq 16)
$version = 17
Refuses { Install-Player $localSigner } 'Refusing downgrade*'
$version = $playerCode
$versionName = $playerVersion
Require ((Get-PlayerVersion) -eq $playerCode)
$version = $playerCode + 1
Refuses { Install-Player $localSigner } 'Refusing downgrade*'
# Simulate the first explicitly requested bump, without editing the project.
$playerCode = 18
$playerVersion = '0.1.1'
$versionName = '0.1.0'
$version = 17
Require ((Get-PlayerVersion) -eq 17)
$version = 18
Refuses { Install-Player $localSigner } 'Refusing downgrade*'
$versionName = '0.1.1'
Require ((Get-PlayerVersion) -eq 18)
$version = 15
$versionName = '0.3.9-local'
Refuses { Install-Player $localSigner } 'Refusing downgrade*'
$version = 14
Require ((Get-PlayerVersion) -eq 14)
$versionName = '0.4.0-local'
Refuses { Install-Player $localSigner } 'Refusing downgrade*'
$versionName = 'other'
Refuses { Install-Player $localSigner } 'Refusing downgrade*'
$versionName = '0.3.8-local'
Refuses { Install-Player $localSigner } 'Refusing downgrade*'
$versionName = '0.3.9-local'
$version = 13
Refuses { Install-Player $localSigner } 'Refusing downgrade*'
$versionName = '0.3.8-local'
Require ((Get-PlayerVersion) -eq 13)
$version = 12
Refuses { Install-Player $localSigner } 'Refusing downgrade*'
$versionName = '0.3.7-local'
Require ((Get-PlayerVersion) -eq 12)
$version = 11
Refuses { Install-Player $localSigner } 'Refusing downgrade*'
$versionName = '0.3.6-local'
Require ((Get-PlayerVersion) -eq 11)
$version = 10
Refuses { Install-Player $localSigner } 'Refusing downgrade*'
$versionName = '0.3.5-local'
Require ((Get-PlayerVersion) -eq 10)
$version = 13
$versionName = '0.3.8-local'
$activeUsers += '    User 1: installed=true'
Refuses { Install-Player $localSigner } 'Ambiguous installed*'
$activeUsers = @($activeUsers[0])
$remoteSigner = '9' * 64
Refuses { Install-Player $localSigner } 'Installed signing*'
$remoteSigner = $localSigner
$old = $base
$base = @($old,$old)
Refuses { Install-Player $localSigner } 'Expected a single*'
$base = $old
$model = 'Other'
Refuses { Assert-PlayerTarget } 'Player deployment*'
$model = 'AYN Thor'
Require ($script:installs.Count -eq 0)
Install-Player $localSigner
Require ($script:installs[0] -ceq '-s synthetic install --user 0 -r mock/sky-player.apk')
$inventory = @('package:org.skyfoundation.player')
Install-Player $localSigner
Require ($script:installs[1] -ceq '-s synthetic install --user 0 -R mock/sky-player.apk')
Require ($script:installs.Count -eq 2)
'Player package preflight tests passed. No device or APK used.'
