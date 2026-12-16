# Second rebalance (2026-12-14). One tail spot each from lean-0, 1, 2, 3, 9
# moved to lean-10 (new-10.jsonl). lean-0/1/2/9 are restarted with keep2-K.jsonl
# right after they finish their current flop; lean-3 is restarted by watch.ps1
# with the trimmed keep-3.jsonl. lean-10 starts when lean-6 has finished
# (its gen3 process is gone), so it takes lean-6's 8 threads.
$root = 'C:\work\gtopen'
$rb = "$root\gen3_lean\rebalance"
$log = "$rb\watch2.log"
function Write-Log($m) { "$((Get-Date).ToString('yyyy-MM-dd HH:mm:ss')) $m" | Out-File -Append -Encoding utf8 $log }
function Get-Count($k) { @(Get-Content "$root\gen3_lean\lean-$k.jsonl" -ErrorAction SilentlyContinue | Where-Object { $_ }).Count }
function Get-Gen3($k) { Get-CimInstance Win32_Process -Filter "Name='gen3.exe'" | Where-Object { $_.CommandLine -match "gen3_lean\\lean-$k\.jsonl" } }
function Start-Lean($k, $list) {
    $part = 1; while (Test-Path "$root\gen3_lean\lean-$k.part$part.log") { $part++ }
    if (Test-Path "$root\gen3_lean\lean-$k.log") { Move-Item "$root\gen3_lean\lean-$k.log" "$root\gen3_lean\lean-$k.part$part.log" }
    $cmd = "cmd.exe /c set RAYON_NUM_THREADS=8&& target-replay\release\examples\gen3.exe tools\squid\gen3_templates.json gen3_lean\lean-$k.jsonl 1 lean 60 0.5 `"replay=$list`:0:1`" > gen3_lean\lean-$k.out 2> gen3_lean\lean-$k.log"
    (Invoke-CimMethod -ClassName Win32_Process -MethodName Create -Arguments @{ CommandLine = $cmd; CurrentDirectory = $root }).ReturnValue
}
$pending = @{}
foreach ($k in 0, 1, 2, 9) { $pending[$k] = Get-Count $k }
$lean10 = $false
Write-Log "watching lean-0,1,2,9 for restart and lean-6 for exit; counts: $(($pending.GetEnumerator() | Sort-Object Name | ForEach-Object { "$($_.Name)=$($_.Value)" }) -join ' ')"
while ($pending.Count -gt 0 -or -not $lean10) {
    Start-Sleep 15
    foreach ($k in @($pending.Keys)) {
        $now = Get-Count $k
        if ($now -le $pending[$k]) { continue }
        $p = Get-Gen3 $k
        foreach ($x in $p) { Stop-Process -Id $x.ProcessId -Force }
        Start-Sleep 2
        $rc = Start-Lean $k "$rb\keep2-$k.jsonl"
        Write-Log "lean-$k finished a flop ($now done); stopped pid $(($p.ProcessId) -join ','), restarted with keep2-$k.jsonl rc $rc"
        $pending.Remove($k)
    }
    if (-not $lean10 -and -not (Get-Gen3 6)) {
        $rc = Start-Lean 10 "$rb\new-10.jsonl"
        Write-Log "lean-6 is done ($(Get-Count 6) flops); started lean-10 with new-10.jsonl rc $rc"
        $lean10 = $true
    }
}
Write-Log "watch2 done"
