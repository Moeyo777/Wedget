param([string]$Dir, [string]$Config, [string]$Tag, [int[]]$At = @(400, 5000))
# Launches wedget with a config and screenshots the strip area at the given ms after launch (strip-<tag>-<ms>.png). UI only.
Add-Type -AssemblyName System.Drawing
while (Get-Process wedget -EA SilentlyContinue) { Start-Sleep 1 }
(Get-Content "$PSScriptRoot\backdrop.ps1") -replace '\[int\]\$Gray = \d+', "[int]`$Gray = 40" -replace 'Rectangle 0, 150, 520, 650', 'Rectangle 0, 0, 520, 1400' | Set-Content "$Dir\backdrop-z.ps1" -Encoding ascii
$bd = Start-Process powershell -ArgumentList @("-NoProfile","-ExecutionPolicy","Bypass","-WindowStyle","Hidden","-File","$Dir\backdrop-z.ps1") -PassThru
Start-Sleep 2
$sw = [Diagnostics.Stopwatch]::StartNew()
$q = Start-Process "C:\Users\User\Documents\wedget\app\target\release\wedget.exe" -ArgumentList @("--capturable", "--exit=7", "--config=$Config") -PassThru
foreach ($t in $At) {
  while ($sw.ElapsedMilliseconds -lt $t) { Start-Sleep -Milliseconds 10 }
  $b = New-Object System.Drawing.Bitmap 130, 1400
  [System.Drawing.Graphics]::FromImage($b).CopyFromScreen(0, 0, 0, 0, $b.Size)
  $b.Save("$Dir\strip-$Tag-$t.png"); $b.Dispose()
}
$q | Wait-Process -Timeout 30; $bd | Stop-Process -EA SilentlyContinue
"ok $Tag"
