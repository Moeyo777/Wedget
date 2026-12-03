param([string]$Config, [string]$Ui = "", [int]$Warm = 8, [int]$Secs = 20, [string]$Exe = "C:\Users\User\Documents\wedget\app\target\release\wedget.exe", [string]$Log = "$env:TEMP\wedget-perf.log")
# Runs wedget with a config (UI-only test flags) and reports, over $Secs seconds after $Warm seconds of warm-up:
# frames drawn per minute, frame CPU (ms per frame, max), process CPU, working set (avg, peak), private bytes, threads.
# The app exits by itself (--exit), so the taskbar is restored normally.
while (Get-Process wedget -EA SilentlyContinue) { Start-Sleep 1 }
$a = @("--capturable", "--exit=$($Warm + $Secs + 3)", "--config=$Config", "--perf=$Log")
if ($Ui) { $a += "--ui=$Ui" }
$p = Start-Process $Exe -ArgumentList $a -PassThru
Start-Sleep $Warm
$p.Refresh(); $c0 = $p.TotalProcessorTime; $t0 = Get-Date
$ws = @(); for ($i = 0; $i -lt $Secs; $i++) { Start-Sleep 1; $p.Refresh(); $ws += $p.WorkingSet64 }
$p.Refresh(); $c1 = $p.TotalProcessorTime; $t1 = Get-Date; $peak = $p.PeakWorkingSet64; $priv = $p.PrivateMemorySize64; $th = $p.Threads.Count
$p | Wait-Process -Timeout 30
$rows = Get-Content $Log | ForEach-Object { $f = $_.Split(' '); [pscustomobject]@{ t = [int]$f[0]; n = [int]$f[1]; ms = [double]$f[2]; max = [double]$f[3] } }
$r0 = $rows | Where-Object t -eq $Warm; $r1 = $rows | Where-Object t -eq ($Warm + $Secs)
$n = $r1.n - $r0.n
"frames/min {0:N0}  ms/frame {1:N2}  max {2:N1}  proc cpu {3:N2}% of one core  ws {4:N1} MB peak {5:N1}  private {6:N1} MB  threads {7}" -f ($n * 60 / $Secs), $(if ($n) { ($r1.ms - $r0.ms) / $n } else { 0 }), $r1.max, (($c1 - $c0).TotalMilliseconds / ($t1 - $t0).TotalMilliseconds * 100), (($ws | Measure-Object -Average).Average / 1MB), ($peak / 1MB), ($priv / 1MB), $th
