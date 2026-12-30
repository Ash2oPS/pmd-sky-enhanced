#requires -Version 7.2
# Resolve the exact release targets. Never read or package local player data.
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
Push-Location -LiteralPath (Resolve-Path "$PSScriptRoot/../..").Path
try {
    $selected = @{}
    foreach ($pair in @(
        @{ Player = 'sky-desktop'; Target = 'x86_64-pc-windows-msvc' },
        @{ Player = 'sky-player'; Target = 'aarch64-linux-android' }
    )) {
        $target = $pair.Target
        $tree = cargo tree --locked -p $pair.Player --target $target --edges normal --prefix none --format '{p}'
        if ($LASTEXITCODE) { throw "Dependency tree failed for $target." }
        $json = cargo metadata --format-version 1 --locked --filter-platform $target
        if ($LASTEXITCODE) { throw "Cargo metadata failed for $target." }
        $metadata = $json | ConvertFrom-Json
        foreach ($line in $tree) {
            if ($line -cnotmatch '^([A-Za-z0-9_-]+) v([^ ]+)') { throw 'Unexpected Cargo tree format.' }
            $name = $Matches[1]
            $version = $Matches[2]
            $key = "$name $version"
            if ($selected.ContainsKey($key)) { continue }
            $packages = @($metadata.packages | Where-Object { $_.name -ceq $name -and $_.version -ceq $version })
            if ($packages.Count -ne 1) { throw "Ambiguous dependency: $key." }
            $package = $packages[0]
            if ($metadata.workspace_members -ccontains $package.id) { continue }
            if ($package.source -cne 'registry+https://github.com/rust-lang/crates.io-index' -or !$package.license) {
                throw "Review dependency origin and license for $key."
            }
            $selected[$key] = $package
        }
    }

    $output = [Text.StringBuilder]::new()
    [void]$output.AppendLine('Third-party notices for the Windows x64 and Android ARM64 players')
    [void]$output.AppendLine('Rust dependencies from crates.io. Identical texts are collected once below.')
    $texts = [Collections.Generic.List[string]]::new()
    foreach ($key in ($selected.Keys | Sort-Object -CaseSensitive)) {
        $package = $selected[$key]
        $source = $package
        if ($package.name -ceq 'jni-sys-macros') {
            # The proc-macro subcrate omits the repository-root licenses.
            $source = $selected["jni-sys $($package.version)"]
            if (!$source -or $package.repository -cne 'https://github.com/jni-rs/jni-sys' -or
                $source.repository -cne $package.repository -or $source.license -cne $package.license) {
                throw 'Review jni-sys-macros repository licenses.'
            }
        }
        $directory = Split-Path -Parent $source.manifest_path
        $files = @(Get-ChildItem -LiteralPath $directory -File -Recurse:($package.name -ceq 'aws-lc-sys') |
            Where-Object Name -Match '^(LICEN[CS]E|COPYRIGHT|COPYING|NOTICE|UNLICENSE)([-_.].*)?$' |
            Sort-Object FullName)
        if (!$files.Count) { throw "No packaged license for $key." }
        [void]$output.AppendLine()
        [void]$output.AppendLine("$key - $($package.license)")
        foreach ($file in $files) {
            $text = [IO.File]::ReadAllText($file.FullName, [Text.UTF8Encoding]::new($false,$true)).Replace("`r`n","`n").TrimEnd()
            if (!$text) { throw "Empty license for $key." }
            $index = $texts.IndexOf($text)
            if ($index -lt 0) { $index = $texts.Count; $texts.Add($text) }
            $relative = [IO.Path]::GetRelativePath($directory,$file.FullName).Replace('\','/')
            [void]$output.AppendLine("  $($source.name)/$relative  [$($index+1)]")
        }
    }
    for ($i=0; $i -lt $texts.Count; $i++) {
        [void]$output.AppendLine()
        [void]$output.AppendLine("---------- [$($i+1)] ----------")
        [void]$output.AppendLine($texts[$i])
    }
    $dir = [IO.Directory]::CreateDirectory($metadata.target_directory)
    $path = Join-Path $dir.FullName 'THIRD-PARTY-NOTICES.txt'
    [IO.File]::WriteAllText($path,$output.ToString().Replace("`r`n","`n"),[Text.UTF8Encoding]::new($false))
    Write-Host "$($selected.Count) dependencies, $($texts.Count) license texts."
} finally {
    Pop-Location
}
