param([string]$Dir, [string]$Config, [string]$Tag, [int]$Gray = 40, [int]$Ms = 1600, [int]$X = 0, [int]$Y = 0, [int]$W = 170, [int]$H = 1440)
# Starts wedget over a plain backdrop and captures the strip area from launch for $Ms ms (launch-<tag>-NNN-<ms>ms.png).
Add-Type -AssemblyName System.Drawing
while (Get-Process wedget -EA SilentlyContinue) { Start-Sleep 1 }
(Get-Content "$PSScriptRoot\backdrop.ps1") -replace '\[int\]\$Gray = \d+', "[int]`$Gray = $Gray" -replace 'Rectangle 0, 150, 520, 650', 'Rectangle 0, 0, 520, 1440' | Set-Content "$Dir\backdrop-z.ps1" -Encoding ascii
$bd = Start-Process powershell -ArgumentList @("-NoProfile","-ExecutionPolicy","Bypass","-WindowStyle","Hidden","-File","$Dir\backdrop-z.ps1") -PassThru
Start-Sleep 2
$sw = [Diagnostics.Stopwatch]::StartNew(); $i = 0
$q = Start-Process "C:\Users\User\Documents\wedget\app\target\release\wedget.exe" -ArgumentList @("--capturable", "--exit=6", "--config=$Config") -PassThru
while ($sw.ElapsedMilliseconds -lt $Ms) {
  $b = New-Object System.Drawing.Bitmap $W, $H
  [System.Drawing.Graphics]::FromImage($b).CopyFromScreen($X, $Y, 0, 0, $b.Size)
  $b.Save(("{0}\launch-{1}-{2:D3}-{3}ms.png" -f $Dir, $Tag, $i, $sw.ElapsedMilliseconds)); $b.Dispose(); $i++
}
$q | Wait-Process -Timeout 30; $bd | Stop-Process -EA SilentlyContinue
"frames $i"
