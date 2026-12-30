#requires -Version 7.2
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$Version,
    [Parameter(Mandatory)][ValidateCount(1,2)][string[]]$Notes,
    [switch]$Publish,
    [switch]$Resume
)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
$root = (Resolve-Path "$PSScriptRoot/../..").Path
. "$PSScriptRoot/common.ps1"
. "$root/tools/android/release.ps1"
$next = New-SkyVersion $releaseConfig $Version -Resume:$Resume
$repository = $next.repository
if ($repository -cne 'Ash2oPS/pmd-sky-enhanced') { throw 'Unexpected release destination.' }
foreach ($line in $Notes) {
    if (!$line.Trim() -or $line.Length -gt 36 -or $line -match '[\r\n]') { throw 'Use short, single-line notes.' }
}
if (!$Publish) {
    $next
    return
}
$priorTarget = $env:CARGO_TARGET_DIR
$priorPath = $env:PATH
$priorFlags = $env:CARGO_ENCODED_RUSTFLAGS
$priorCFlags = $env:CFLAGS_x86_64_pc_windows_msvc
Push-Location -LiteralPath $root
try {
    if ((Invoke-SkyGit branch --show-current) -cne 'main' -or
        (Invoke-SkyGit remote get-url --push origin) -cne 'https://github.com/Ash2oPS/pmd-sky-enhanced.git' -or
        (Invoke-SkyGit status --porcelain)) { throw 'Expected a clean main branch on the source repository.' }
    $head = Invoke-SkyGit rev-parse HEAD
    if ($Resume -and (Invoke-SkyGit log -1 --format=%s) -cne "Release Sky Player $Version") {
        throw 'Only the original release commit can be resumed.'
    }
    $credentials = @('protocol=https','host=github.com','path=Ash2oPS/pmd-sky-enhanced.git','') | git credential fill
    $token = ($credentials -cmatch '^password=') -replace '^password=',''
    if ($LASTEXITCODE -or !$token) { throw 'GitHub authorization required.' }
    $auth = "Bearer $token"
    $headers = @{ Authorization = $auth; Accept = 'application/vnd.github+json' }
    $repo = Invoke-SkyApi GET ''
    if (!$repo.permissions.push -or $repo.private -or $repo.full_name -cne $repository) { throw 'Check release repository permissions.' }
    $tagRef = "refs/tags/v$Version"
    $existing = Invoke-SkyGit ls-remote --refs origin $tagRef
    if ($existing -and (!$Resume -or $existing -cne "$head`t$tagRef")) { throw 'A conflicting tag already exists.' }
    $releases = Invoke-SkyApi GET 'releases?per_page=100'
    foreach ($entry in $releases) {
        if ($entry.tag_name -ceq "v$Version") { throw 'Release or draft already exists. Inspect it before retrying.' }
        if (!$entry.draft -and !$entry.prerelease -and $entry.tag_name -cmatch '^v([0-9]+\.[0-9]+\.[0-9]+)$' -and
            [version]$Matches[1] -ge [version]$Version) { throw 'A newer or equal version already exists.' }
    }
    $target = Join-Path $root 'target/distribution'
    if (!(Get-Command cargo-ndk -ErrorAction Ignore)) {
        $env:PATH = "$root/target/android-tools/bin;$env:PATH"
        $null = Get-Command cargo-ndk -ErrorAction Stop
    }
    $env:CARGO_TARGET_DIR = $target
    $original = [IO.File]::ReadAllBytes("$root/release.json")
    $json = ($next | ConvertTo-Json) + "`n"
    if (!$Resume) { [IO.File]::WriteAllText("$root/release.json",$json) }
    try {
        & "$PSScriptRoot/test.ps1"
        cargo xtask docs
        if ($LASTEXITCODE) { throw 'Source audit failed.' }
        & "$PSScriptRoot/notices.ps1"
        $remaps = @("--remap-path-prefix=$root=.", "--remap-path-prefix=$env:USERPROFILE=/user")
        # MSVC expands __FILE__ independently of Rust (notably in AWS-LC).
        $env:CFLAGS_x86_64_pc_windows_msvc = "/d1trimfile:$env:USERPROFILE"
        $env:CARGO_ENCODED_RUSTFLAGS = ($remaps + '-Clink-arg=/PDBALTPATH:%_PDB%') -join [char]31
        cargo build --locked --release --target-dir $target -p sky-desktop
        if ($LASTEXITCODE) { throw 'Desktop build failed.' }
        $env:CARGO_ENCODED_RUSTFLAGS = ($remaps + '-Clink-arg=-Wl,-z,max-page-size=16384' + '-Clink-arg=-Wl,-z,common-page-size=16384') -join [char]31
        & "$root/tools/android/build.ps1" -BuildPlayer -Preview -Release
        if ($LASTEXITCODE) { throw 'Android build failed.' }
        foreach ($file in 'release/sky-desktop.exe','android/sky-player-release.apk','THIRD-PARTY-NOTICES.txt') {
            Assert-SkyPrivacy "$target/$file" @($root,$env:USERPROFILE)
        }
        $expected = if (!$Resume) { ' M release.json' }
        if ((Invoke-SkyGit status --porcelain) -cne $expected -or (Invoke-SkyGit rev-parse HEAD) -cne $head -or
            (!$Resume -and [IO.File]::ReadAllText("$root/release.json") -cne $json)) {
            throw 'The source changed during the build.'
        }
        if (!$Resume) {
            $author = Invoke-SkyGit var GIT_AUTHOR_IDENT
            $committer = Invoke-SkyGit var GIT_COMMITTER_IDENT
            foreach ($identity in $author,$committer) {
                if ($identity -cnotlike '* <74669587+Ash2oPS@users.noreply.github.com> *') {
                    throw 'Check Git identity.'
                }
            }
            Invoke-SkyGit add -- release.json
            Invoke-SkyGit diff --cached --check
            Invoke-SkyGit diff --cached
            if ((Invoke-SkyGit diff --cached --name-only) -cne 'release.json' -or
                [IO.File]::ReadAllText("$root/release.json") -cne $json) { throw 'Unexpected staging area.' }
            Invoke-SkyGit commit -m "Release Sky Player $Version" -- release.json
            $head = Invoke-SkyGit rev-parse HEAD
        }
        Publish-SkyBinaries $Version ($Notes -join "`n") $target {
            Invoke-SkyGit push --atomic origin "${head}:refs/heads/main" "${head}:$tagRef"
        }
    } finally {
        if (!$Resume -and (Invoke-SkyGit rev-parse HEAD) -ceq $head -and
            (Invoke-SkyGit log -1 --format=%s) -cne "Release Sky Player $Version" -and
            [IO.File]::ReadAllText("$root/release.json") -ceq $json -and
            !(Invoke-SkyGit diff --cached --name-only -- release.json)) {
            [IO.File]::WriteAllBytes("$root/release.json",$original)
        }
    }
} finally {
    $env:CARGO_TARGET_DIR = $priorTarget
    $env:PATH = $priorPath
    $env:CARGO_ENCODED_RUSTFLAGS = $priorFlags
    $env:CFLAGS_x86_64_pc_windows_msvc = $priorCFlags
    Pop-Location
}
