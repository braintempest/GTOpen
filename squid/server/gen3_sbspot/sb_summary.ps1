param([string]$Pattern = 'sq-*.jsonl', [string]$Out = 'sb_ev_summary.txt')
# SB's flop EV for 22-66 in the SB vs CO open + BTN flat spot, weighted by board weight x reach.
# ev_bb_sq = gross bb SB gets back from the flop on (pot share + squid bonus), value x pot.
# Fold: SB loses the 0.5 blind and pays 0.5 to the winner (no tokens) = -1.0.
# Call: SB puts 2.5 in total, so net = ev_bb_sq - 2.5. Calling wins when ev_bb_sq > 1.5.
# Chips only (no bonus): net = ev_bb - 2.5 vs -0.5, so break-even ev_bb > 2.0.
$d = 'C:\work\gtopen\gen3_sbspot'
$fit = Get-Content C:\work\gtopen\cache\fit_lean2.json -Raw | ConvertFrom-Json
$cls = [ordered]@{ '22' = 0; '33' = 14; '44' = 28; '55' = 42; '66' = 56 }
$rows = @(); $flops = @()
foreach ($f in Get-ChildItem "$d\$Pattern") { foreach ($l in Get-Content $f) { if ($l.Trim()) { $flops += ($l | ConvertFrom-Json) } } }
$lines = @("SB vs CO open + BTN flat (5-max squid, no tokens, 100bb), $($flops.Count) flops: $(($flops | ForEach-Object { $_.board }) -join ' ')",
    "Exploitability % pot: $(($flops | ForEach-Object { '{0:N2}' -f $_.exploit_pct_pot }) -join ' ')", "",
    "class | EV with squid (gross bb) | net call vs fold (bb) | EV chips only | net chips (vs -0.5 fold) | eq | realization R | fit_lean2 first-player r | flops")
foreach ($c in $cls.Keys) {
    $k = $cls[$c]; $tw = 0; $sq = 0; $ch = 0; $eq = 0; $v = 0; $n = 0
    foreach ($o in $flops) {
        if ($null -eq $o.value[0][$k]) { continue }
        $w = [double]$o.board_weight * [double]$o.reach[0][$k]; if ($w -le 0) { continue }
        $tw += $w; $sq += $w * $o.ev_bb_sq[0][$k]; $ch += $w * $o.ev_bb[0][$k]; $eq += $w * $o.eq[0][$k]; $v += $w * $o.value[0][$k]; $n++
    }
    if ($tw -le 0) { $lines += "$c | no data"; continue }
    $lines += "{0} | {1:N2} | {2:+0.00;-0.00} | {3:N2} | {4:+0.00;-0.00} | {5:N3} | {6:N3} | {7:N4} | {8}" -f $c, ($sq / $tw), ($sq / $tw - 2.5 + 1.0), ($ch / $tw), ($ch / $tw - 2.0), ($eq / $tw), ($v / $eq), $fit.r[0][$k], $n
}
$lines += ""
$lines += "Per flop, SB EV with squid (gross bb) for 22/33/44/55/66:"
foreach ($o in $flops) { $lines += "{0} (w {1}): {2}" -f $o.board, $o.board_weight, (($cls.Values | ForEach-Object { $x = $o.ev_bb_sq[0][$_]; if ($null -eq $x) { '-' } else { '{0:N2}' -f $x } }) -join ' / ') }
$lines += ""
$lines += "Set-corrected (the 16 boards over- or under-sample boards that pair each class; real chance of a set or better = 11.76%):"
$lines += "class | boards with set | EV squid set / no set | corrected EV squid | net call vs fold | corrected EV chips | net chips | corrected R"
$RC = '23456789TJQKA'
foreach ($c in $cls.Keys) {
    $k = $cls[$c]; $rank = $RC[[math]::Floor($k / 13)]
    $g = @{ $true = [double[]](0, 0, 0, 0, 0, 0); $false = [double[]](0, 0, 0, 0, 0, 0) }
    foreach ($o in $flops) {
        if ($null -eq $o.value[0][$k]) { continue }
        $w = [double]$o.board_weight * [double]$o.reach[0][$k]; if ($w -le 0) { continue }
        $hit = $o.board.Contains([string]$rank)
        $a = $g[$hit]; $a[0] += $w; $a[1] += $w * $o.ev_bb_sq[0][$k]; $a[2] += $w * $o.ev_bb[0][$k]; $a[3] += $w * $o.value[0][$k]; $a[4] += $w * $o.eq[0][$k]; $a[5] += 1
    }
    $h = $g[$true]; $m = $g[$false]
    if ($h[0] -le 0 -or $m[0] -le 0) { $lines += "$c | cannot correct (set boards $($h[5]), others $($m[5]))"; continue }
    $p = 0.1176
    $esq = $p * $h[1] / $h[0] + (1 - $p) * $m[1] / $m[0]
    $ech = $p * $h[2] / $h[0] + (1 - $p) * $m[2] / $m[0]
    $val = $p * $h[3] / $h[0] + (1 - $p) * $m[3] / $m[0]
    $eqc = $p * $h[4] / $h[0] + (1 - $p) * $m[4] / $m[0]
    $lines += "{0} | {1} of {2} | {3:N2} / {4:N2} | {5:N2} | {6:+0.00;-0.00} | {7:N2} | {8:+0.00;-0.00} | {9:N3}" -f $c, $h[5], ($h[5] + $m[5]), ($h[1] / $h[0]), ($m[1] / $m[0]), $esq, ($esq - 1.5), $ech, ($ech - 2.0), ($val / $eqc)
}
$lines | Out-File -Encoding utf8 "$d\$Out"
$lines


