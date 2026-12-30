#Requires -Version 7.2
# Offline maintenance for a debuggable private installation. No save travels
# through shell storage. With no switch, verify a just-completed adoption.
param(
    [Parameter(Mandatory)][string]$Serial,
    [Parameter(Mandatory)][ValidateRange(1, [long]::MaxValue)][long]$Generation,
    [switch]$Adopt,
    [switch]$Rehearsal
)
. "$PSScriptRoot/common.ps1"
. "$PSScriptRoot/release.ps1"
$package = $playerPackage
Assert-SkyDevice $Serial
function Invoke-AdoptionShell([string]$Command) {
    Invoke-SkyCommand $adb @('-s',$Serial,'shell',$Command)
}
function Assert-AdoptionIdle {
    & "$PSScriptRoot/display.ps1" -Serial $Serial -Storage -CheckIdle
    if (Invoke-AdoptionShell "pidof $package || true") { throw 'Leave the running session intact.' }
}
Assert-AdoptionIdle
$rootName = if ($Rehearsal) { 'cache/sky-adoption-proof' } else { 'files' }
$from = 'g{0:D20}' -f $Generation
$saveDir = "$rootName/profiles/local/saves"
$prior = Invoke-AdoptionShell "run-as $package sha256sum $saveDir/trial/$from/save.sav"
if ($prior -notmatch '^([a-f0-9]{64})\s+') { throw 'Missing source generation.' }
$expected = $Matches[1]

# Unlike the application's single library, this bridge is built only here.
$stage = Join-Path $target 'evidence/qa-adoption'
$null = [IO.Directory]::CreateDirectory($stage)
Invoke-SkyNdk @('build','--release','--locked','-p','sky-player','--example','save_promotion')
Invoke-SkyCommand "$llvm/llvm-strip.exe" @('--strip-unneeded',
    "$releaseDir/examples/libsave_promotion.so",'-o',"$stage/bridge.so")
Invoke-SkyCommand "$jdk/javac.exe" @('-Xlint:all','-Werror','-encoding','UTF-8',
    '-source','8','-target','8','-bootclasspath',"$androidJar;$buildTools/core-lambda-stubs.jar",
    '-d',$stage,"$PSScriptRoot/tests/PlayerAdoption.java")
Invoke-SkyCommand "$buildTools/d8.bat" @('--release','--min-api','26','--lib',
    $androidJar,'--output',$stage,"$stage/org/skyfoundation/player/PlayerAdoption.class")
$unique = [guid]::NewGuid().ToString('N').Substring(0,16)
$admin = "cache/sky-adopt-$unique"
$runner = "/data/local/tmp/sky-adopt-$unique"
$classpath = "/data/user/0/$package/$admin/classes.dex"
function Invoke-AdoptionPass([string]$Mode) {
    Assert-AdoptionIdle
    $result = Invoke-AdoptionShell ("run-as $package env CLASSPATH=$classpath app_process " +
        "/system/bin org.skyfoundation.player.PlayerAdoption $admin/bridge.so $Generation $Mode")
    if ($result -notmatch "^PASS mode=[0-3] main=1 source=$Generation steps=0$") {
        throw 'Missing cold-open evidence. Inspect the active slot before any retry.'
    }
    $result
}
Assert-AdoptionIdle
Invoke-AdoptionShell "run-as $package mkdir $admin"
try {
    Invoke-AdoptionShell "mkdir $runner"
    try {
        foreach ($entry in @('bridge.so','classes.dex')) {
            Invoke-SkyCommand $adb @('-s',$Serial,'push',"$stage/$entry","$runner/$entry")
            Invoke-AdoptionShell ("cat $runner/$entry | run-as $package dd of=$admin/$entry bs=65536 " +
                "&& run-as $package chmod 400 $admin/$entry")
            $local = (Get-FileHash -LiteralPath "$stage/$entry").Hash
            if (((Invoke-AdoptionShell "run-as $package sha256sum $admin/$entry") -split '\s+')[0] -ne $local) {
                throw 'Bridge transfer failed.'
            }
        }
        if ($Adopt) {
            $change = if ($Rehearsal) { 'stage-rehearsal' } else { 'adopt-current' }
            Invoke-AdoptionPass $change
        }
        $inspect = if ($Rehearsal) { 'check-rehearsal' } else { 'check-current' }
        Invoke-AdoptionPass $inspect
        $after = Invoke-AdoptionShell "run-as $package sha256sum $saveDir/main/g00000000000000000001/save.sav"
        if (($after -split '\s+')[0] -ne $expected) { throw 'Initial main save differs from the trial head.' }
        'Verified the new main save, without running a game step.'
    } finally {
        Invoke-AdoptionShell "rm -f $runner/bridge.so $runner/classes.dex && rmdir $runner"
    }
} finally {
    Invoke-AdoptionShell ("run-as $package rm -f $admin/bridge.so $admin/classes.dex " +
        "&& run-as $package rmdir $admin")
}
