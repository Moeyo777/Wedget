param([string]$Dir, [string]$Tag)
# Per frame: brightest pixel in a band along the weather tile's top edge and right edge (between the corners).
# A frame is "line" when either band is brighter than the settled last frame by more than 6 levels.
Add-Type -AssemblyName System.Drawing
function BandMax($b, $x0, $x1, $y0, $y1) { $m = 0; for ($y = $y0; $y -le $y1; $y++) { for ($x = $x0; $x -le $x1; $x++) { $c = $b.GetPixel($x, $y); $v = ($c.R + $c.G + $c.B) / 3; if ($v -gt $m) { $m = $v } } }; [int]$m }
$all = @(Get-ChildItem "$Dir\oz-$Tag-[0-9]*.png" | Sort-Object Name)
$rows = foreach ($f in $all) { $b = [System.Drawing.Bitmap]::FromFile($f.FullName); [pscustomobject]@{ n = $f.BaseName.Substring($Tag.Length + 4); top = BandMax $b 45 100 206 216; right = BandMax $b 106 120 225 255 }; $b.Dispose() }
$ref = $rows[-1]; $bad = @($rows | Where-Object { $_.top -gt $ref.top + 6 -or $_.right -gt $ref.right + 6 })
"settled top=$($ref.top) right=$($ref.right); frames=$($rows.Count); line-frames=$($bad.Count)"
if ($bad.Count) { "first=$($bad[0].n) last=$($bad[-1].n) peak top=$(($bad | Measure-Object top -Max).Maximum) right=$(($bad | Measure-Object right -Max).Maximum)" }
