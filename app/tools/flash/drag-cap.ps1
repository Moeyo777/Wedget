param([string]$Dir, [string]$Config, [string]$Tag, [int]$Gray = 40, [int]$SX = 56, [int]$SY = 660, [int]$DY = 40)
# Reorder mode (--ui=reorder) on a throwaway config copy: presses on a strip icon, drags it down $DY px and holds,
# capturing the lifted tile (drag-<tag>-NNN-<ms>ms.png), then releases. UI only; the config copy's order may change.
Add-Type -AssemblyName System.Drawing, System.Windows.Forms
Add-Type -Name M -Namespace P -MemberDefinition '[DllImport("user32.dll")] public static extern void mouse_event(uint f, int x, int y, uint d, UIntPtr e);'
while (Get-Process wedget -EA SilentlyContinue) { Start-Sleep 1 }
(Get-Content "$PSScriptRoot\backdrop.ps1") -replace '\[int\]\$Gray = \d+', "[int]`$Gray = $Gray" -replace 'Rectangle 0, 150, 520, 650', 'Rectangle 0, 0, 1100, 1400' | Set-Content "$Dir\backdrop-z.ps1" -Encoding ascii
$bd = Start-Process powershell -ArgumentList @("-NoProfile","-ExecutionPolicy","Bypass","-WindowStyle","Hidden","-File","$Dir\backdrop-z.ps1") -PassThru
Start-Sleep 2
$q = Start-Process "C:\Users\User\Documents\wedget\app\target\release\wedget.exe" -ArgumentList @("--capturable", "--exit=8", "--ui=reorder", "--config=$Config") -PassThru
Start-Sleep -Milliseconds 3000
$old = [System.Windows.Forms.Cursor]::Position
[System.Windows.Forms.Cursor]::Position = New-Object System.Drawing.Point $SX, $SY
Start-Sleep -Milliseconds 150
[P.M]::mouse_event(2,0,0,0,[UIntPtr]::Zero)
for ($k = 1; $k -le 10; $k++) { [System.Windows.Forms.Cursor]::Position = New-Object System.Drawing.Point $SX, ($SY + [int]($DY * $k / 10)); Start-Sleep -Milliseconds 25 }
$sw = [Diagnostics.Stopwatch]::StartNew(); $i = 0
while ($sw.ElapsedMilliseconds -lt 700) {
  $b = New-Object System.Drawing.Bitmap 160, 200
  [System.Drawing.Graphics]::FromImage($b).CopyFromScreen(0, $SY - 60, 0, 0, $b.Size)
  $b.Save(("{0}\drag-{1}-{2:D3}-{3}ms.png" -f $Dir, $Tag, $i, $sw.ElapsedMilliseconds)); $b.Dispose(); $i++
}
[P.M]::mouse_event(4,0,0,0,[UIntPtr]::Zero)
[System.Windows.Forms.Cursor]::Position = $old
$q | Wait-Process -Timeout 30; $bd | Stop-Process -EA SilentlyContinue
"frames $i"
