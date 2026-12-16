# Starts the corrected squid-bonus run (target-sb2 build, bonuses in bb x10 chips)
# once every first-run solve (target-sb build) has exited. 16 processes, 4 threads each.
$d = 'C:\work\gtopen\gen3_sbspot'
$log = "$d\watch_sq.log"
function Write-Log($m) { "$((Get-Date).ToString('yyyy-MM-dd HH:mm:ss')) $m" | Out-File -Append -Encoding utf8 $log }
function Get-First { Get-CimInstance Win32_Process -Filter "Name='gen3sb.exe'" | Where-Object { $_.ExecutablePath -like 'C:\work\target-sb\*' } }
Write-Log "waiting for $(@(Get-First).Count) first-run solves to exit"
while (Get-First) { Start-Sleep 30 }
foreach ($k in 0..15) {
    $cmd = "cmd.exe /c set RAYON_NUM_THREADS=4&& C:\work\target-sb2\release\examples\gen3sb.exe spot.json boards.txt $k 16 sq-$k.jsonl 60 0.5 > sq-$k.out 2> sq-$k.log"
    $r = Invoke-CimMethod -ClassName Win32_Process -MethodName Create -Arguments @{ CommandLine = $cmd; CurrentDirectory = $d }
    Write-Log "started sq-$k rc $($r.ReturnValue)"
}
Write-Log "watch_sq done"
