param([string]$Dir, [string]$Config, [string]$Tag = "a", [int]$Frames = 45)
# Usage: flash-loop.ps1 -Dir <empty scratch folder for frames> -Config <test config.json> -Tag x ; then ghost-check.ps1 -Dir <same> -Tag x.
# Repro for the 2026-12-03 ghost (closed weather tile flashing for one frame when another window comes forward). Red = spotWhite>0 in 3close-001.
# Clicks icons on wedget's own strip (weather -> clock -> clock) and captures fast bursts after each click.
# Captures only wedget's popover area. Reports per frame: bright pixels (all channels > 235) inside the popover column.
Add-Type -AssemblyName System.Drawing, System.Windows.Forms
Add-Type -Name M -Namespace P -MemberDefinition '[DllImport("user32.dll")] public static extern void mouse_event(uint f, int x, int y, uint d, UIntPtr e);'
while (Get-Process wedget -EA SilentlyContinue) { Start-Sleep 1 }
$bd = Start-Process powershell -ArgumentList @("-NoProfile","-ExecutionPolicy","Bypass","-WindowStyle","Hidden","-File","$PSScriptRoot/backdrop.ps1") -PassThru
Start-Sleep 2
$q = Start-Process "C:\Users\User\Documents\wedget\app\target\release\wedget.exe" -ArgumentList @("--capturable", "--exit=22", "--config=$Config") -PassThru
Start-Sleep 6
$old = [System.Windows.Forms.Cursor]::Position
$box = New-Object System.Drawing.Rectangle 0, 200, 442, 520
function Click($x, $y) { [System.Windows.Forms.Cursor]::Position = New-Object System.Drawing.Point $x, $y; Start-Sleep -Milliseconds 120; [P.M]::mouse_event(2,0,0,0,[UIntPtr]::Zero); [P.M]::mouse_event(4,0,0,0,[UIntPtr]::Zero) }
function Burst($name, $count = $Frames) {
  $sw = [Diagnostics.Stopwatch]::StartNew()
  for ($i = 0; $i -lt $count; $i++) {
    $b = New-Object System.Drawing.Bitmap $box.Width, $box.Height
    [System.Drawing.Graphics]::FromImage($b).CopyFromScreen($box.X, $box.Y, 0, 0, $b.Size)
    $b.Save(("{0}\fl-{1}-{2}-{3:D3}-{4}ms.png" -f $Dir, $Tag, $name, $i, $sw.ElapsedMilliseconds)); $b.Dispose()
  }
}
# pre-frames of the plain background, for reference
Burst "0bg"
Click 56 490; Burst "1weather"
Start-Sleep -Milliseconds 900
Burst "1b-before-clock"
Click 56 410; Burst "2clock"
Start-Sleep -Milliseconds 900
Burst "2b-before-close"
Click 56 410; Burst "3close" 60
Start-Sleep -Milliseconds 800
[System.Windows.Forms.Cursor]::Position = New-Object System.Drawing.Point 700, 900
Start-Sleep -Milliseconds 400
[System.Windows.Forms.Cursor]::Position = New-Object System.Drawing.Point 56, 412
Burst "4rehover" 40
# After everything closed and the pointer left the strip: the old tile spots must click through again (region shrank).
[System.Windows.Forms.Cursor]::Position = New-Object System.Drawing.Point 700, 900
Start-Sleep -Milliseconds 500
Add-Type -Name WP -Namespace Q -MemberDefinition '[DllImport("user32.dll")] public static extern IntPtr WindowFromPoint(long p); [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);'
foreach ($pt in @(@(56, 410), @(200, 410), @(200, 490))) {
  $h = [Q.WP]::WindowFromPoint([long]$pt[0] + ([long]$pt[1] * 4294967296)); $o = 0; [void][Q.WP]::GetWindowThreadProcessId($h, [ref]$o)
  "point {0},{1} -> wedget={2}" -f $pt[0], $pt[1], ($o -eq $q.Id)
}
[System.Windows.Forms.Cursor]::Position = $old
$q | Wait-Process -Timeout 30
$bd | Stop-Process -EA SilentlyContinue
"done"
