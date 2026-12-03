param([string]$Dir, [string]$Tag)
# Looks for the weather tile reappearing during close: counts frames in 3close-* whose weather spot
# (where the old weather tile sat) holds the tile's dark fill AND its white text, over a non-dark background.
Add-Type -AssemblyName System.Drawing
$frames = Get-ChildItem "$Dir\fl-$Tag-3close-*.png" | Sort-Object Name
$ghost = @()
foreach ($f in $frames) {
  $b = [System.Drawing.Bitmap]::FromFile($f.FullName)
  $white = 0; for ($y = 280; $y -lt 300; $y++) { for ($x = 150; $x -lt 192; $x++) { $c = $b.GetPixel($x, $y); if ($c.R -gt 220 -and $c.G -gt 220 -and $c.B -gt 220) { $white++ } } }
  $bg = $b.GetPixel(420, 500); $b.Dispose()
  "{0} spotWhite={1} bg={2},{3},{4}" -f $f.BaseName.Substring(5), $white, $bg.R, $bg.G, $bg.B
}
