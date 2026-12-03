param([string]$Exe = "C:\Users\User\Documents\wedget\app\target\release\wedget.exe", [string]$Config, [int]$Seconds = 10, [string]$Extra = "--none")
# 창 장식 지직거림 재발 확인(wedget --focus-cycle과 짝): 자홍 배경 창 위에서 wedget이 실제 경로로 펼치기/접기(--focus-cycle)를 반복하는 동안
# 알약 위쪽 6px 띠(투명이어야 하는 곳)를 연속 캡처해, 검정·자홍(과 둘의 섞임)이 아닌 픽셀이 있는 프레임을 센다.
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
$scr = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
$W = 618; $H = 6; $x0 = [int](($scr.Width - $W) / 2)
$bg = New-Object System.Windows.Forms.Form
$bg.FormBorderStyle = 'None'; $bg.StartPosition = 'Manual'; $bg.BackColor = [System.Drawing.Color]::FromArgb(255, 0, 255)
$bg.Bounds = New-Object System.Drawing.Rectangle ($x0 - 100), 0, ($W + 200), 420   # 전체 화면·최대화가 아닌 크기
$bg.Text = "nc-loop background"; $bg.Show(); $bg.Activate()
$end = (Get-Date).AddMilliseconds(400); while ((Get-Date) -lt $end) { [System.Windows.Forms.Application]::DoEvents(); Start-Sleep -Milliseconds 10 }
# 배경 창이 실제로 앞에 왔는지(띠 가운데가 자홍인지) 먼저 본다. 아니면 이 측정은 무효.
$chk = New-Object System.Drawing.Bitmap 1, 1; $cg = [System.Drawing.Graphics]::FromImage($chk); $cg.CopyFromScreen($x0 + 5, 2, 0, 0, $chk.Size); $px = $chk.GetPixel(0, 0); $cg.Dispose(); $chk.Dispose()
if (-not ($px.R -gt 200 -and $px.G -lt 50 -and $px.B -gt 200)) { $bg.Close(); "INVALID: background not in front (pixel $($px.R),$($px.G),$($px.B))"; return }
$p = Start-Process $Exe -ArgumentList "--capturable", "--focus-cycle", $Extra, "--config=$Config", "--exit=$($Seconds + 2)" -PassThru
$bmp = New-Object System.Drawing.Bitmap $W, $H
$g = [System.Drawing.Graphics]::FromImage($bmp)
$sw = [System.Diagnostics.Stopwatch]::StartNew()
$frames = 0; $bad = 0; $firstBad = $null; $badTimes = @()
while ($sw.ElapsedMilliseconds -lt $Seconds * 1000) {
  [System.Windows.Forms.Application]::DoEvents()
  $g.CopyFromScreen($x0, 0, 0, 0, $bmp.Size)
  $frames++
  $data = $bmp.LockBits((New-Object System.Drawing.Rectangle 0, 0, $W, $H), 'ReadOnly', 'Format32bppArgb')
  $bytes = New-Object byte[] ($data.Stride * $H)
  [System.Runtime.InteropServices.Marshal]::Copy($data.Scan0, $bytes, 0, $bytes.Length)
  $bmp.UnlockBits($data)
  $odd = 0
  for ($i = 0; $i -lt $bytes.Length; $i += 4) {
    $b = $bytes[$i]; $gg = $bytes[$i + 1]; $r = $bytes[$i + 2]
    # 검정~자홍 섞임은 (k,0,k). 초록 성분이 있거나 빨강·파랑이 어긋나면 다른 무언가가 그려진 것.
    if ($gg -gt 40 -or [math]::Abs([int]$r - [int]$b) -gt 40) { $odd++ }
  }
  if ($odd -gt 6) {
    $bad++; $badTimes += $sw.ElapsedMilliseconds
    if (-not $firstBad) { $firstBad = "$env:TEMP\nc-bad.png"; $bmp.Save($firstBad) }
  }
}
$g.Dispose(); $bmp.Dispose(); $bg.Close()
$p | Wait-Process -Timeout 20 -ErrorAction SilentlyContinue
"frames=$frames bad=$bad first-bad-saved=$firstBad"
"bad at ms: " + (($badTimes | Select-Object -First 40) -join ",")
