param([string]$Glob, [int]$X0, [int]$X1, [int]$Y0, [int]$Y1, [int]$Tol = 6)
# Brightest pixel in one band per frame vs the last (settled) frame; counts frames brighter by more than $Tol.
Add-Type -AssemblyName System.Drawing
$all = @(Get-ChildItem $Glob | Sort-Object Name)
$m = foreach ($f in $all) { $b = [System.Drawing.Bitmap]::FromFile($f.FullName); $v = 0; for ($y = $Y0; $y -le $Y1; $y++) { for ($x = $X0; $x -le $X1; $x++) { $c = $b.GetPixel($x, $y); $l = ($c.R + $c.G + $c.B) / 3; if ($l -gt $v) { $v = $l } } }; $b.Dispose(); [pscustomobject]@{ n = $f.BaseName; v = [int]$v } }
$ref = $m[-1].v; $bad = @($m | Where-Object { $_.v -gt $ref + $Tol })
"frames=$($m.Count) settled=$ref line-frames=$($bad.Count)" + $(if ($bad.Count) { " first=$($bad[0].n) last=$($bad[-1].n) peak=$(($bad | Measure-Object v -Max).Maximum)" })
