param([double]$MaxEx = 3.0)
# Per hand category and position: realization ratio lean / no-raise on paired flops.
# R = sum(reach*value)/sum(reach*eq) over the category, summed over flops; ratio = R_lean / R_noraise.
$root = 'C:\work\gtopen'
$RC = '23456789TJQKA'
function Read-Flops($files) {
    $h = @{}
    foreach ($f in $files) { foreach ($l in Get-Content $f) { if ($l.Trim()) {
        $o = $l | ConvertFrom-Json
        if ($o.exploit_pct_pot -le $MaxEx) { $h["$($o.template)|$($o.board)"] = $o } } } }
    $h
}
$nr = Read-Flops (Get-ChildItem "$root\gen3_out\*.jsonl").FullName
$ln = Read-Flops (Get-ChildItem "$root\gen3_lean\lean-*.jsonl").FullName

function Get-Cat($k, $br, $bs) {
    $r = [math]::Floor($k / 13); $c = $k % 13
    if ($r -eq $c) { $hi = $r; $lo = $r; $su = $false } elseif ($r -gt $c) { $hi = $r; $lo = $c; $su = $true } else { $hi = $c; $lo = $r; $su = $false }
    $top = ($br | Measure-Object -Maximum).Maximum
    $cnt = @{}; foreach ($x in $br) { $cnt[$x] = 1 + [int]$cnt[$x] }
    $paired = ($cnt.Values | Measure-Object -Maximum).Maximum -ge 2
    # straight check by ranks (A low too)
    $all = @($br + @($hi, $lo)); $vals = @{}; foreach ($x in $all) { $vals[$x] = 1; if ($x -eq 12) { $vals[-1] = 1 } }
    $bv = @{}; foreach ($x in $br) { $bv[$x] = 1; if ($x -eq 12) { $bv[-1] = 1 } }
    $straight = $false; $sdraw = $false
    for ($s = -1; $s -le 8; $s++) {
        $n = 0; $nb = 0; for ($i = $s; $i -lt $s + 5; $i++) { if ($vals[$i]) { $n++ }; if ($bv[$i]) { $nb++ } }
        if ($n -ge 5) { $straight = $true } elseif ($n -eq 4 -and $nb -lt 4) { $sdraw = $true }
    }
    $maxSuit = ($bs.GetEnumerator() | ForEach-Object { $_.Value } | Measure-Object -Maximum).Maximum
    $fdraw = $su -and $maxSuit -ge 2
    if ($hi -eq $lo) {
        if ($cnt[$hi]) { return 'sets/trips+' }
        if ($hi -gt $top) { return 'overpair' }
        return 'underpair'
    }
    $h1 = [bool]$cnt[$hi]; $h2 = [bool]$cnt[$lo]
    if (($h1 -and $cnt[$hi] -ge 2) -or ($h2 -and $cnt[$lo] -ge 2)) { return 'sets/trips+' }
    if ($straight) { return 'two pair+/straight' }
    if ($h1 -and $h2) { return 'two pair+/straight' }
    if ($h1 -and $hi -eq $top) { return 'top pair' }
    if ($h2 -and $lo -eq $top) { return 'top pair' }
    if ($h1 -or $h2) { return 'middle/bottom pair' }
    if ($sdraw -or $fdraw) { return 'draws (no pair)' }
    return 'air'
}

$acc = @{}   # key "cat|p" -> [lv, le, nv, ne, w]
$pairs = 0
foreach ($key in $ln.Keys) {
    $a = $ln[$key]; $b = $nr[$key]; if (-not $b) { continue }
    $pairs++
    $bd = $a.board; $br = @(); $bs = @{}
    for ($i = 0; $i -lt 6; $i += 2) { $br += $RC.IndexOf($bd[$i]); $s = $bd[$i + 1]; $bs["$s"] = 1 + [int]$bs["$s"] }
    $cats = @{}; for ($k = 0; $k -lt 169; $k++) { $cats[$k] = Get-Cat $k $br $bs }
    for ($p = 0; $p -lt 3; $p++) {
        for ($k = 0; $k -lt 169; $k++) {
            $va = $a.value[$p][$k]; $vb = $b.value[$p][$k]; $ea = $a.eq[$p][$k]; $eb = $b.eq[$p][$k]
            if ($null -eq $va -or $null -eq $vb -or $null -eq $ea -or $null -eq $eb) { continue }
            $w = [double]$b.reach[$p][$k]; if ($w -le 0) { continue }
            foreach ($ck in @("$($cats[$k])|$p", "ALL|$p")) {
                if (-not $acc[$ck]) { $acc[$ck] = [double[]](0, 0, 0, 0, 0) }
                $acc[$ck][0] += $w * $va; $acc[$ck][1] += $w * $ea; $acc[$ck][2] += $w * $vb; $acc[$ck][3] += $w * $eb; $acc[$ck][4] += $w
            }
        }
    }
}
"paired flops: $pairs"
$order = 'sets/trips+', 'two pair+/straight', 'overpair', 'top pair', 'middle/bottom pair', 'underpair', 'draws (no pair)', 'air', 'ALL'
$tot = @(0, 0, 0); foreach ($p in 0..2) { $tot[$p] = $acc["ALL|$p"][4] }
"{0,-20} {1,22} {2,22} {3,22}" -f 'category', 'first (R_nr>R_lean x)', 'middle', 'last'
foreach ($c in $order) {
    $cells = foreach ($p in 0..2) {
        $x = $acc["$c|$p"]
        if (-not $x -or $x[1] -le 0 -or $x[3] -le 0) { '-'; continue }
        $rl = $x[0] / $x[1]; $rn = $x[2] / $x[3]
        $flag = if ([math]::Abs($rl / $rn - 1) -gt 0.10) { '*' } else { ' ' }
        "{0:N3}>{1:N3} x{2:N3}{3} {4,4:P0}" -f $rn, $rl, ($rl / $rn), $flag, ($x[4] / $tot[$p])
    }
    "{0,-20} {1,22} {2,22} {3,22}" -f $c, $cells[0], $cells[1], $cells[2]
}
