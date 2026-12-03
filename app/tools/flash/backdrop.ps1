param([int]$Seconds = 25, [int]$Gray = 40)
# Plain grey test window behind wedget's popover area, shown WITHOUT taking focus (so the current foreground app
# stays foreground and later comes back in front of it). Closed by a timer. UI only.
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type -Name W -Namespace B -MemberDefinition '[DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int c); [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr h, IntPtr a, int x, int y, int cx, int cy, uint f);'
$f = New-Object System.Windows.Forms.Form
$f.FormBorderStyle = 'None'; $f.ShowInTaskbar = $false; $f.StartPosition = 'Manual'
$f.Bounds = New-Object System.Drawing.Rectangle 0, 150, 520, 650
$f.BackColor = [System.Drawing.Color]::FromArgb($Gray, $Gray, $Gray)
$h = $f.Handle
[void][B.W]::ShowWindow($h, 4)                       # SW_SHOWNOACTIVATE
[void][B.W]::SetWindowPos($h, [IntPtr]::Zero, 0, 0, 0, 0, 0x13)  # HWND_TOP, NOSIZE|NOMOVE|NOACTIVATE
$t = New-Object System.Windows.Forms.Timer; $t.Interval = $Seconds * 1000; $t.Add_Tick({ [System.Windows.Forms.Application]::ExitThread() }); $t.Start()
[System.Windows.Forms.Application]::Run()
