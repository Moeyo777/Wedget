param([string]$Dir, [string]$Out, [string[]]$Crops, [int]$K = 4, [int]$W = 110, [int]$H = 90, [int]$Cols = 4)
# Each crop "file|top|label" (file = strip png base name, x fixed 5): nearest-neighbour zoom into one labelled sheet.
Add-Type -AssemblyName System.Drawing
$cw = $W * $K; $ch = $H * $K; $rows = [math]::Ceiling($Crops.Count / $Cols)
$sheet = New-Object System.Drawing.Bitmap ($cw * $Cols), (($ch + 18) * $rows)
$gr = [System.Drawing.Graphics]::FromImage($sheet); $gr.InterpolationMode = 'NearestNeighbor'; $gr.PixelOffsetMode = 'Half'
$gr.FillRectangle([System.Drawing.Brushes]::White, 0, 0, $sheet.Width, $sheet.Height)
$i = 0
foreach ($c in $Crops) {
  $f, $top, $label = $c -split '\|'
  $b = [System.Drawing.Bitmap]::FromFile("$Dir\$f.png"); $col = $i % $Cols; $row = [math]::Floor($i / $Cols)
  $gr.DrawImage($b, (New-Object System.Drawing.Rectangle ($col * $cw), ($row * ($ch + 18) + 18), $cw, $ch), (New-Object System.Drawing.Rectangle 5, ([int]$top), $W, $H), 'Pixel')
  $gr.DrawString($label, (New-Object System.Drawing.Font "Arial", 10), [System.Drawing.Brushes]::Red, ($col * $cw + 2), ($row * ($ch + 18) + 2))
  $b.Dispose(); $i++
}
$sheet.Save("$Dir\$Out"); "ok $Out"
