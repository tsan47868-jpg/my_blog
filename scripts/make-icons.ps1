Add-Type -AssemblyName System.Drawing

$out = Join-Path (Split-Path $PSScriptRoot -Parent) "static"

function New-IconBitmap([int]$size) {
    $bmp = New-Object System.Drawing.Bitmap($size, $size)
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
    $g.Clear([System.Drawing.Color]::Transparent)

    $s = [float]($size / 64.0)
    $radius = [float](14 * $s)
    $diameter = [float](2 * $radius)
    $max = [float]($size - 1)

    $shape = New-Object System.Drawing.Drawing2D.GraphicsPath
    $shape.AddArc(0, 0, $diameter, $diameter, 180, 90)
    $shape.AddArc($max - $diameter, 0, $diameter, $diameter, 270, 90)
    $shape.AddArc($max - $diameter, $max - $diameter, $diameter, $diameter, 0, 90)
    $shape.AddArc(0, $max - $diameter, $diameter, $diameter, 90, 90)
    $shape.CloseFigure()

    $teal = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(30, 107, 102))
    $sun = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(224, 174, 76))
    $paper = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(244, 246, 243))
    $ink = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(23, 37, 43))

    $g.FillPath($teal, $shape)
    $g.FillEllipse($sun, [float](38 * $s), [float](12 * $s), [float](14 * $s), [float](14 * $s))

    $roof = [System.Drawing.PointF[]]@(
        (New-Object System.Drawing.PointF([float](10 * $s), [float](35 * $s))),
        (New-Object System.Drawing.PointF([float](32 * $s), [float](16 * $s))),
        (New-Object System.Drawing.PointF([float](54 * $s), [float](35 * $s))),
        (New-Object System.Drawing.PointF([float](54 * $s), [float](54 * $s))),
        (New-Object System.Drawing.PointF([float](10 * $s), [float](54 * $s)))
    )
    $g.FillPolygon($paper, $roof)
    $g.FillRectangle($ink, [float](27 * $s), [float](41 * $s), [float](10 * $s), [float](13 * $s))

    $teal.Dispose()
    $sun.Dispose()
    $paper.Dispose()
    $ink.Dispose()
    $shape.Dispose()
    $g.Dispose()
    return $bmp
}

foreach ($size in 180, 192, 512) {
    $bmp = New-IconBitmap $size
    $bmp.Save((Join-Path $out "icon-$size.png"), [System.Drawing.Imaging.ImageFormat]::Png)
    $bmp.Dispose()
}

$bmp = New-IconBitmap 32
$handle = $bmp.GetHicon()
$icon = [System.Drawing.Icon]::FromHandle($handle)
$stream = [System.IO.File]::Create((Join-Path $out "favicon.ico"))
$icon.Save($stream)
$stream.Dispose()
$icon.Dispose()
$bmp.Dispose()

Write-Host "Wrote favicon.ico, icon-180.png, icon-192.png and icon-512.png to $out"
