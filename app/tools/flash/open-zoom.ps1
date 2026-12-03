param([string]$Dir, [string]$Config, [string]$Tag, [int]$Gray = 40, [int]$X = 100, [int]$Y = 440, [int]$W = 150, [int]$H = 100)
# Usage (wedget closed, release build present):
#   .\open-zoom.ps1 -Dir <empty out dir> -Config "C:\Users\User\Documents\wedget\app\tools\flash\icons.json" -Tag t1 -Gray 40 -X 90 -Y 250 -W 560 -H 520
#   .\edge-check.ps1 -Dir <same dir> -Tag t1     # line-frames=0 is clean; bands assume the weather icon at (56,490), 1x scale, that -X/-Y, dark backdrop only
# Opens the weather tile once by clicking wedget's own strip icon and captures only the tile area for ~600ms.
Add-Type -AssemblyName System.Drawing, System.Windows.Forms
Add-Type -Name M -Namespace P -MemberDefinition '[DllImport("user32.dll")] public static extern void mouse_event(uint f, int x, int y, uint d, UIntPtr e);'
while (Get-Process wedget -EA SilentlyContinue) { Start-Sleep 1 }
(Get-Content "$PSScriptRoot\backdrop.ps1") -replace '\[int\]\$Gray = \d+', "[int]`$Gray = $Gray" | Set-Content "$Dir\backdrop-z.ps1" -Encoding ascii
$bd = Start-Process powershell -ArgumentList @("-NoProfile","-ExecutionPolicy","Bypass","-WindowStyle","Hidden","-File","$Dir\backdrop-z.ps1") -PassThru
Start-Sleep 2
$q = Start-Process "C:\Users\User\Documents\wedget\app\target\release\wedget.exe" -ArgumentList @("--capturable", "--exit=12", "--config=$Config") -PassThru
Start-Sleep 6
$old = [System.Windows.Forms.Cursor]::Position
[System.Windows.Forms.Cursor]::Position = New-Object System.Drawing.Point 56, 490
Start-Sleep -Milliseconds 150
[P.M]::mouse_event(2,0,0,0,[UIntPtr]::Zero); [P.M]::mouse_event(4,0,0,0,[UIntPtr]::Zero)
$sw = [Diagnostics.Stopwatch]::StartNew(); $i = 0
while ($sw.ElapsedMilliseconds -lt 650) {
  $b = New-Object System.Drawing.Bitmap $W, $H
  [System.Drawing.Graphics]::FromImage($b).CopyFromScreen($X, $Y, 0, 0, $b.Size)
  $b.Save(("{0}\oz-{1}-{2:D3}-{3}ms.png" -f $Dir, $Tag, $i, $sw.ElapsedMilliseconds)); $b.Dispose(); $i++
}
[System.Windows.Forms.Cursor]::Position = $old
$q | Wait-Process -Timeout 30; $bd | Stop-Process -EA SilentlyContinue
"frames $i"
