param([string]$Dir, [string]$Tag, [int]$Scale = 1, [int]$Cols = 4, [int[]]$Pick = @(0,3,6,10,15,25,40,-1), [int]$SX = 0, [int]$SY = 0, [int]$SW = 0, [int]$SH = 0)
# Lays chosen frames of one capture run side by side (optionally a crop, nearest-neighbour scaled) with their time labels.
Add-Type -AssemblyName System.Drawing
$all = @(Get-ChildItem "$Dir\oz-$Tag-[0-9]*.png" | Sort-Object Name)
$first = [System.Drawing.Bitmap]::FromFile($all[0].FullName)
if ($SW -eq 0) { $SW = $first.Width; $SH = $first.Height }; $first.Dispose()
$files = $Pick | ForEach-Object { if ($_ -lt 0) { $all[$all.Count + $_] } elseif ($_ -lt $all.Count) { $all[$_] } }
$cw = $SW * $Scale; $ch = $SH * $Scale; $rows = [math]::Ceiling($files.Count / $Cols)
$sheet = New-Object System.Drawing.Bitmap ($cw * $Cols), (($ch + 16) * $rows)
$g = [System.Drawing.Graphics]::FromImage($sheet); $g.InterpolationMode = 'NearestNeighbor'; $g.PixelOffsetMode = 'Half'; $g.Clear([System.Drawing.Color]::White)
$i = 0
foreach ($f in $files) {
  $b = [System.Drawing.Bitmap]::FromFile($f.FullName); $c = $i % $Cols; $r = [math]::Floor($i / $Cols)
  $g.DrawImage($b, (New-Object System.Drawing.Rectangle ($c * $cw), ($r * ($ch + 16) + 16), $cw, $ch), (New-Object System.Drawing.Rectangle $SX, $SY, $SW, $SH), 'Pixel')
  $g.DrawString($f.BaseName.Substring($Tag.Length + 4), (New-Object System.Drawing.Font "Arial", 9), [System.Drawing.Brushes]::Red, ($c * $cw + 2), ($r * ($ch + 16) + 1))
  $b.Dispose(); $i++
}
$sheet.Save("$Dir\oz-$Tag-sheet.png"); "sheet $($files.Count) of $($all.Count)"
