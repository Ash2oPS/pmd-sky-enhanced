# Host only. Reuse the same linked test executable for both dispatch paths.
param([Parameter(Mandatory)][string]$Image, [Parameter(Mandatory)][string]$ExpectedSha256)
$ErrorActionPreference='Stop'
$root=(Resolve-Path "$PSScriptRoot/../..").Path
$work=Join-Path $root 'target/dispatch-check'
$source=(Resolve-Path -LiteralPath $Image).Path
if ($ExpectedSha256 -notmatch '^[0-9a-fA-F]{64}$' -or
    (Get-FileHash -LiteralPath $source).Hash -ne $ExpectedSha256) {throw 'Image mismatch'}
$artifact=cargo test --manifest-path "$root/Cargo.toml" --target-dir $work --locked --offline --jobs 2 --release -p sky-nds --lib --no-run --message-format=json-render-diagnostics |
    ConvertFrom-Json | Where-Object { $_.executable -and $_.target.name -eq 'sky_nds' }
if ($LASTEXITCODE -or @($artifact).Count -ne 1){throw 'Missing unique host executable'}
$exe=Get-Item -LiteralPath $artifact.executable
Write-Output "linked_test_bytes=$($exe.Length)"
$names='SKY_DISPATCH_IMAGE','SKY_DISPATCH_SHA','SKY_DISPATCH_REVERSE'
$previous=@{}
foreach($name in $names){$previous[$name]=[Environment]::GetEnvironmentVariable($name,'Process')}
try {
    $env:SKY_DISPATCH_IMAGE=$source
    $env:SKY_DISPATCH_SHA=$ExpectedSha256
    foreach($pass in 1..3){
        $env:SKY_DISPATCH_REVERSE=if($pass -eq 2){'1'}else{$null}
        Write-Output "process=$pass"
        & $exe.FullName 'tests::block_dispatch::' --include-ignored --nocapture --test-threads=1
        if($LASTEXITCODE){throw 'Block comparison failed'}
    }
} finally {
    foreach($name in $names){[Environment]::SetEnvironmentVariable($name,$previous[$name],'Process')}
    if((Get-FileHash -LiteralPath $source).Hash -ne $ExpectedSha256){throw 'Image changed'}
}
