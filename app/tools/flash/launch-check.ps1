param([string]$Dir, [string]$Tag)
# Launch check on launch-<tag>-*.png (strip area from x=0,y=0, 1x, dark backdrop):
#  - top: y of the first bright (>200) pixel in x 30..80 = top of the first icon glyph. It must not change once it appears.
#  - glass: first frame where the bar margin pixel (x=12, at the first glyph's y) is within 4 levels of the settled frame.
Add-Type -AssemblyName System.Drawing
$all = @(Get-ChildItem "$Dir\launch-$Tag-[0-9]*.png" | Sort-Object Name)
function Lum($c) { ($c.R + $c.G + $c.B) / 3 }
function TopGlyph($b) { for ($y = 0; $y -lt 1390; $y += 1) { for ($x = 30; $x -le 80; $x += 2) { if ((Lum $b.GetPixel($x, $y)) -gt 200) { return $y } } }; -1 }
$last = [System.Drawing.Bitmap]::FromFile($all[-1].FullName); $yRef = TopGlyph $last; $mRef = Lum $last.GetPixel(12, $yRef); $last.Dispose()
$first = $null; $moves = 0; $glassAt = $null; $prev = $null
foreach ($f in $all) {
  $b = [System.Drawing.Bitmap]::FromFile($f.FullName); $y = TopGlyph $b; $ms = [int]($f.BaseName -replace '.*-(\d+)ms$', '$1')
  if ($y -ge 0) {
    if ($null -eq $first) { $first = $ms }
    if ($null -ne $prev -and $y -ne $prev) { $moves++ }; $prev = $y
    if ($null -eq $glassAt -and [math]::Abs((Lum $b.GetPixel(12, $yRef)) - $mRef) -le 4) { $glassAt = $ms }
  }
  $b.Dispose()
}
"settled top=$yRef; icons first seen=${first}ms; top changes after first=$moves; margin settled at=${glassAt}ms (gap $($glassAt - $first)ms)"
