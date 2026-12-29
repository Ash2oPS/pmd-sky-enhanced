#requires -Version 7.2
# Offline design export only. Never write to the source, a save or an existing set.
[CmdletBinding()]
param([Parameter(Mandatory)][ValidatePattern('^[a-zA-Z0-9_-]{1,48}$')][string]$SetName)
Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
$root = (Get-Item -LiteralPath "$PSScriptRoot/../../private" -Force)
if (!$root.PSIsContainer -or $root.LinkType) { throw 'Expected a local private folder.' }
$output = Join-Path $root.FullName "balance-$SetName"
if (Test-Path -LiteralPath $output) { throw 'Choose a new set name.' }
$plan = Get-Content -Raw -Encoding utf8 -LiteralPath "$PSScriptRoot/families.json" |
    ConvertFrom-Json -AsHashtable

# Read only the two tables needed for French move labels and move properties.
$source = Get-Item -LiteralPath (Join-Path $root.FullName 'game.nds')
if ($source.Length -ne 128MB -or $source.LinkType) { throw 'Expected the original cartridge.' }
$rom = [IO.File]::ReadAllBytes($source.FullName)
$digest = (Get-Content -Raw -LiteralPath (Join-Path $root.FullName 'game.sha256')).Trim()
if ([Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($rom)) -ne $digest -or
    [Text.Encoding]::ASCII.GetString($rom,12,4) -cne 'C2SP' -or $rom[30] -ne 0) {
    throw 'Cartridge fingerprint or revision mismatch.'
}
function Read-Word([byte[]]$Data, [int]$At) { [BitConverter]::ToUInt32($Data,$At) }
function Read-Half([byte[]]$Data, [int]$At) { [BitConverter]::ToUInt16($Data,$At) }
$fnt = Read-Word $rom 0x40
$fat = Read-Word $rom 0x48
function Find-Entry([int]$Directory, [string]$Name, [bool]$Folder) {
    if ($Directory -lt 0 -or $Directory -ge (Read-Half $rom ($fnt+6))) { throw 'Bad directory.' }
    $header = $fnt + 8*$Directory
    $pos = $fnt + (Read-Word $rom $header)
    $id = Read-Half $rom ($header+4)
    for ($i=0; $i -lt 1024 -and $rom[$pos]; $i++) {
        $tag = $rom[$pos++]
        $key = [Text.Encoding]::ASCII.GetString($rom,$pos,($tag -band 127))
        $pos += $tag -band 127
        if ($tag -band 128) {
            if ($Folder -and $key -ceq $Name) { return (Read-Half $rom $pos) - 0xf000 }
            $pos += 2
        } else {
            if (!$Folder -and $key -ceq $Name) { return $id }
            $id++
        }
    }
    throw 'Missing cartridge table.'
}
function Read-Table([string]$Directory, [string]$Name) {
    $id = Find-Entry (Find-Entry 0 $Directory $true) $Name $false
    $start = Read-Word $rom ($fat + 8*$id)
    $end = Read-Word $rom ($fat + 8*$id + 4)
    if ($end -le $start -or $end -gt $rom.Length -or $end-$start -gt 8MB) { throw 'Invalid table.' }
    $bytes = [byte[]]::new($end-$start)
    [Array]::Copy($rom,$start,$bytes,0,$bytes.Length)
    return ,$bytes
}
$moves = Read-Table BALANCE waza_p.bin
$strings = Read-Table MESSAGE text_f.str
$moveStart = Read-Word $moves (Read-Word $moves 4)
function Get-MoveName([int]$Id) {
    $offset = 4*(8175+$Id)
    $start = Read-Word $strings $offset
    $length = (Read-Word $strings ($offset+4)) - $start - 1
    if ($length -lt 1 -or $length -gt 40) { throw 'Bad move label.' }
    [Text.Encoding]::Latin1.GetString($strings,$start,$length)
}
if ((Get-MoveName 154) -cne 'Charge' -or (Get-MoveName 190) -cne 'Vive-Attaque') {
    throw 'Unexpected French move table.'
}

# All stages share gains. Keep the evolution bonus out of each level's delta.
function Get-Curve($Family) {
    $xpLevels = [int[]]$plan.experience.Keys | Sort-Object
    $previous = $null
    $j = $k = 1
    for ($level=1; $level -le 100; $level++) {
        while ($level -gt $plan.levels[$j]) { $j++ }
        while ($level -gt $xpLevels[$k]) { $k++ }
        $a = $plan.levels[$j-1]
        $t = ($level-$a)/($plan.levels[$j]-$a)
        $stats = foreach ($n in 0..4) {
            $start = $Family.stats[$j-1][$n]
            [int][Math]::Floor(0.5+$start+$t*($Family.stats[$j][$n]-$start))
        }
        $a = $xpLevels[$k-1]
        $b = $xpLevels[$k]
        $low = $plan.experience["$a"]
        $high = $plan.experience["$b"]
        $exp = if ($level -eq 1) { 0 } elseif ($level -eq $b) { $high } else {
            [int][Math]::Round($low * [Math]::Pow($high/$low, ($level-$a)/($b-$a)))
        }
        $gain = foreach ($n in 0..4) {
            if ($null -eq $previous) { 0 } else { $stats[$n]-$previous.stats[$n] }
        }
        if ($null -ne $previous -and ($exp -le $previous.exp -or ($gain -lt 0))) {
            throw 'Non-monotonic progression.'
        }
        $previous = @{level=$level; exp=$exp; stats=$stats; gain=$gain}
        $previous
    }
}

$forms = [Collections.Generic.List[object]]::new()
$rows = [Collections.Generic.List[object]]::new()
$learn = [Collections.Generic.List[object]]::new()
$bench = @(16,28,30,53,62,63,154,167,174,190,250,251,260,262,310,336,432,436,451,491)
$types = 'Neutre','Normal','Feu','Eau','Plante','Électrik','Glace','Combat','Poison','Sol','Vol','Psy','Insecte','Roche','Spectre','Dragon','Ténèbres','Acier'
$categories = 'Physique','Spéciale','Statut'
$ranges = @{0='Face'; 1='Éventail'; 2='Autour'; 3='Salle'; 4='Deux cases'; 5='Ligne';
    6='Étage'; 7='Soi'; 8='Face avec angles'; 9='Deux cases avec angles'; 15='Spéciale'}
$abilities = @{Engrais=26; Brasier=70; Torrent=16; 'Regard Vif'=30; 'Esprit Vital'=73; 'Griffe Dure'=0; Illusion=0}
foreach ($family in $plan.families) {
    $curve = Get-Curve $family
    for ($i=0; $i -lt $family.forms.Count; $i++) {
        $form = $family.forms[$i]
        $name = $form.name
        # Item evolutions are sibling branches of the root. Others are sequential.
        $stage = if ($form.Contains('item')) { 1 } else { $i }
        $line = @($family.forms[0..$stage])
        $line[$stage] = $form
        $parent = if ($stage) { $line[$stage-1].name } else { '' }
        if (($forms.Count -and $name -in $forms.Forme) -or !$abilities.Contains($form.ability) -or
            $abilities[$form.ability] -ne $form.native -or $stage -gt 2 -or
            ($stage -eq 0 -and $form.level -ne 1) -or $form.level -gt 100 -or
            ($stage -gt 0 -and $form.level -le $line[$stage-1].level)) { throw "Bad form: $name" }
        $forms.Add([pscustomobject]@{
            Forme=$name; National=$form.dex; Types=$form.types; Talent=$form.ability
            QI=$family.iq; Origine=$parent; Niveau=$form.level; Objet=$form['item']
            Banc=if ($form.native) { "Natif $($form.native)" } else { 'Adaptation' }
        })
        foreach ($point in $curve) {
            $s = $point.stats
            $g = $point.gain
            $hp = 10*$stage
            $bonus = 5*$stage
            if ($s[0] -lt 1 -or $s[0]+$hp -gt 999 -or @($s[1..4] -lt 1).Count -or ($s[1..4] -gt (255-$bonus))) {
                throw "Stat out of bounds: $name"
            }
            $rows.Add([pscustomobject]@{
                Forme=$name; National=$form.dex; Niveau=$point.level; EXP=$point.exp
                PV=$s[0]; Atq=$s[1]; AtqSpe=$s[2]; Def=$s[3]; DefSpe=$s[4]
                GainPV=$g[0]; GainAtq=$g[1]; GainAtqSpe=$g[2]; GainDef=$g[3]; GainDefSpe=$g[4]
                Evolutions=$stage; Accessible=[int]($point.level -ge $form.level)
                PVFinal=$s[0]+$hp; AtqFinal=$s[1]+$bonus; AtqSpeFinal=$s[2]+$bonus
                DefFinal=$s[3]+$bonus; DefSpeFinal=$s[4]+$bonus
            })
        }
        $known = @{}
        $counts = @{}
        $compatible = $false
        foreach ($ancestor in $line) {
            foreach ($pair in $ancestor.moves) {
                $level,$id = $pair
                $at = $moveStart+26*$id
                $counts[$level] = 1 + $counts[$level]
                if ($pair.Count -ne 2 -or $level -lt $ancestor.level -or $level -gt 100 -or
                    $counts[$level] -gt 4 -or $known.Contains($id) -or $id -notin 1..558 -or
                    (Read-Half $moves ($at+22)) -ne $id -or !$moves[$at+8]) {
                    throw "Invalid move: $name / $id"
                }
                $known[$id] = $true
                if ($id -in $bench -and $level -le [Math]::Max(13,[int]$form.level)) { $compatible = $true }
                $learn.Add([pscustomobject]@{
                    Forme=$name; Niveau=$level; ID=$id; Capacite=Get-MoveName $id
                    Type=$types[$moves[$at+2]]; Classe=$categories[$moves[$at+3]]
                    Portee=$ranges[[int]($moves[$at+4] -shr 4)]; PP=$moves[$at+8]
                    Puissance=Read-Half $moves $at; Banc=[int]($id -in $bench)
                })
            }
        }
        if (!$compatible) { throw "Missing early bench attack: $name" }
    }
}
if ($plan.families.Count -ne 5 -or $forms.Count -ne 15 -or $rows.Count -ne 1500) {
    throw 'Incomplete families.'
}

function Write-DesignTable($Records,[string]$Name,[int]$Columns) {
    $file = Join-Path $output "$Name.csv"
    foreach ($record in $Records) {
        if (@($record.PSObject.Properties).Count -ne $Columns -or
            ($record.PSObject.Properties.Value -match '[;\r\n\x00"]')) { throw "Invalid fields: $Name" }
    }
    $Records | Export-Csv -LiteralPath $file -NoClobber -NoTypeInformation -UseQuotes Never -Delimiter ';' -Encoding utf8NoBOM
    $read = @(Import-Csv -LiteralPath $file -Delimiter ';' -Encoding utf8)
    if ($read.Count -ne $Records.Count -or @($read[0].PSObject.Properties).Count -ne $Columns) {
        throw "Table did not round-trip: $Name"
    }
}
$null = New-Item -ItemType Directory -Path $output
Write-DesignTable $forms Formes 9
Write-DesignTable $rows Progression 21
Write-DesignTable ($learn | Sort-Object Forme,Niveau,ID) Apprentissage 10
Write-Output "Exported $($forms.Count) forms, $($rows.Count) levels, $($learn.Count) moves."
