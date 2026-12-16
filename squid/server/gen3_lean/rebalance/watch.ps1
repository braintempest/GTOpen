# Restart lean-0..3 with their shortened spot lists (keep-K.jsonl) right after
# each finishes its current flop, so the spots moved to lean-8/9 are not solved
# twice. gen3 skips pairs already in its own OUT file. Exits when all 4 are done.
$root = 'C:\work\gtopen'
$rb = "$root\gen3_lean\rebalance"
$log = "$rb\watch.log"
function Write-Log($m) { "$((Get-Date).ToString('yyyy-MM-dd HH:mm:ss')) $m" | Out-File -Append -Encoding utf8 $log }
function Get-Count($k) { @(Get-Content "$root\gen3_lean\lean-$k.jsonl" | Where-Object { $_ }).Count }
$pending = @{}
foreach ($k in 0..3) { $pending[$k] = Get-Count $k }
Write-Log "watching lean-0..3, start counts: $(($pending.GetEnumerator() | Sort-Object Name | ForEach-Object { "$($_.Name)=$($_.Value)" }) -join ' ')"
while ($pending.Count -gt 0) {
    Start-Sleep 15
    foreach ($k in @($pending.Keys)) {
        $now = Get-Count $k
        if ($now -le $pending[$k]) { continue }
        $p = Get-CimInstance Win32_Process -Filter "Name='gen3.exe'" | Where-Object { $_.CommandLine -match "gen3_lean\\lean-$k\.jsonl" }
        foreach ($x in $p) { Stop-Process -Id $x.ProcessId -Force }
        Start-Sleep 2
        $part = 1; while (Test-Path "$root\gen3_lean\lean-$k.part$part.log") { $part++ }
        Move-Item "$root\gen3_lean\lean-$k.log" "$root\gen3_lean\lean-$k.part$part.log"
        $cmd = "cmd.exe /c set RAYON_NUM_THREADS=8&& target-replay\release\examples\gen3.exe tools\squid\gen3_templates.json gen3_lean\lean-$k.jsonl 1 lean 60 0.5 `"replay=$rb\keep-$k.jsonl:0:1`" > gen3_lean\lean-$k.out 2> gen3_lean\lean-$k.log"
        $r = Invoke-CimMethod -ClassName Win32_Process -MethodName Create -Arguments @{ CommandLine = $cmd; CurrentDirectory = $root }
        Write-Log "lean-$k finished a flop ($now done); stopped pid $(($p.ProcessId) -join ','), restarted with keep-$k.jsonl rc $($r.ReturnValue)"
        $pending.Remove($k)
    }
}
Write-Log "all 4 restarted; watcher done"
