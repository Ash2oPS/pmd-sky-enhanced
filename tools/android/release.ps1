# Both local installation preflights and distributed builds use the release identity.
$releaseConfig = Get-Content -LiteralPath "$root/release.json" -Raw | ConvertFrom-Json
$playerVersion = $releaseConfig.version
$playerCode = $releaseConfig.androidVersionCode
if ($playerVersion -cnotmatch '^(0|[1-9][0-9]{0,8})\.(0|[1-9][0-9]{0,8})\.(0|[1-9][0-9]{0,8})$' -or
    $playerCode -isnot [long] -or $playerCode -lt 17 -or $playerCode -gt 2100000000 -or
    $releaseConfig.repository -cnotmatch '^[A-Za-z0-9-]+/[A-Za-z0-9_-][A-Za-z0-9_.-]*$') {
    throw 'Invalid release identity.'
}
