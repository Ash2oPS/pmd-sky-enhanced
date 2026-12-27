param([switch]$SelfTest)
# Android 13 SurfaceFlinger exposes 127 completed or pending entries. A window
# that shares no timestamp with its predecessor cannot prove a continuous rate.
function Add-LabFrameWindow([hashtable]$Series, [string]$Layer, [string[]]$Rows) {
    $incoming = [Collections.Generic.HashSet[long]]::new()
    foreach ($row in $Rows) {
        if ($row -notmatch '^\s*\d+\s+([0-9]+)\s+\d+\s*$') { continue }
        $ns = 0L
        if ([long]::TryParse($Matches[1], [ref]$ns) -and $ns -gt 0 -and $ns -lt [long]::MaxValue) {
            $null = $incoming.Add($ns)
        }
    }
    if ($incoming.Count -eq 0) { return }
    if (-not $Series.ContainsKey($Layer)) {
        $Series[$Layer] = @{ times = [Collections.Generic.HashSet[long]]::new(); gaps = 0 }
    }
    $entry = $Series[$Layer]
    if ($entry.times.Count -gt 0 -and -not $incoming.Overlaps($entry.times)) { $entry.gaps++ }
    $entry.times.UnionWith($incoming)
}

function Format-LabFrameSeries([hashtable]$Series) {
    foreach ($layer in ($Series.Keys | Sort-Object)) {
        $entry = $Series[$layer]
        [long[]]$samples = @($entry.times)
        if ($samples.Count -le 1) { continue }
        [Array]::Sort($samples)
        $prefix = "compositor layer=$layer samples=$($samples.Count) window_gaps=$($entry.gaps)"
        if ($entry.gaps -gt 0) {
            "$prefix observed_fps=unreliable"
            continue
        }
        $fps = ($samples.Count-1)*1e9/($samples[-1]-$samples[0])
        $intervals = [long[]]::new($samples.Count - 1)
        for ($n=1; $n -lt $samples.Count; $n++) { $intervals[$n-1] = $samples[$n]-$samples[$n-1] }
        [Array]::Sort($intervals)
        $quantiles = foreach ($q in @(0.5,0.95,0.99,0.999,1.0)) {
            [Math]::Round($intervals[[Math]::Ceiling($intervals.Count*$q)-1]/1000)
        }
        "$prefix observed_fps=$([Math]::Round($fps,3)) period_us=$($quantiles -join '/')"
    }
}

if ($SelfTest) {
    $test = @{}
    Add-LabFrameWindow $test 'first' @('16800000','1 0 0','5 9223372036854775807 1','1 10000000 2','2 20000000 3')
    Add-LabFrameWindow $test 'first' @('2 20000000 3','1 30000000 5','2 20000000 3')
    Add-LabFrameWindow $test 'first' @('3 99999999999999999999 0','')
    Add-LabFrameWindow $test 'lost' @('1 10000000 2')
    Add-LabFrameWindow $test 'lost' @('1 2000000000 2')
    $results = @(Format-LabFrameSeries $test)
    if ($results.Count -ne 2 -or
        $results[0] -ne 'compositor layer=first samples=3 window_gaps=0 observed_fps=100 period_us=10000/10000/10000/10000/10000' -or
        $results[1] -ne 'compositor layer=lost samples=2 window_gaps=1 observed_fps=unreliable') {
        throw 'Frame window self-test failed.'
    }
    'Frame window self-test passed.'
}
