# Third rebalance (2026-12-14). Tail spots moved to lean-11 (new-11.jsonl):
# 34|TsJd5s from lean-0 and 7|6d7d3c from lean-3. lean-0 and lean-3 are
# restarted with keep3-K.jsonl right after they finish their current flop.
# lean-11 starts when lean-4 has finished (its gen3 process is gone), so it
# takes lean-4's 8 threads.
$root = 'C:\work\gtopen'
$rb = "$root\gen3_lean\rebalance"
$log = "$rb\watch3.log"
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
foreach ($k in 0, 3) { $pending[$k] = Get-Count $k }
$lean11 = $false
Write-Log "watching lean-0,3 for restart and lean-4 for exit; counts: $(($pending.GetEnumerator() | Sort-Object Name | ForEach-Object { "$($_.Name)=$($_.Value)" }) -join ' ')"
while ($pending.Count -gt 0 -or -not $lean11) {
    Start-Sleep 15
    foreach ($k in @($pending.Keys)) {
        $now = Get-Count $k
        if ($now -le $pending[$k]) { continue }
        $p = Get-Gen3 $k
        foreach ($x in $p) { Stop-Process -Id $x.ProcessId -Force }
        Start-Sleep 2
        $rc = Start-Lean $k "$rb\keep3-$k.jsonl"
        Write-Log "lean-$k finished a flop ($now done); stopped pid $(($p.ProcessId) -join ','), restarted with keep3-$k.jsonl rc $rc"
        $pending.Remove($k)
    }
    if (-not $lean11 -and -not (Get-Gen3 4)) {
        $rc = Start-Lean 11 "$rb\new-11.jsonl"
        Write-Log "lean-4 is done ($(Get-Count 4) flops); started lean-11 with new-11.jsonl rc $rc"
        $lean11 = $true
    }
}
Write-Log "watch3 done"
