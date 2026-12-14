Add-Type -AssemblyName System.Drawing
$ErrorActionPreference = 'Stop'
$root = $PSScriptRoot
$scale = 3

function Color([string]$hex) { [System.Drawing.ColorTranslator]::FromHtml($hex) }
function Canvas([int]$size) {
    $bmp = [System.Drawing.Bitmap]::new($size * $scale, $size * $scale, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.SmoothingMode = 'AntiAlias'; $g.ScaleTransform($scale, $scale)
    return @{ Bitmap = $bmp; Graphics = $g }
}
function Save-Canvas($canvas, [string]$path, [int]$size) {
    $out = [System.Drawing.Bitmap]::new($size, $size, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $g = [System.Drawing.Graphics]::FromImage($out)
    $g.CompositingMode = 'SourceCopy'; $g.InterpolationMode = 'HighQualityBicubic'; $g.PixelOffsetMode = 'HighQuality'
    $g.DrawImage($canvas.Bitmap, 0, 0, $size, $size)
    $out.Save((Join-Path $root $path), [System.Drawing.Imaging.ImageFormat]::Png)
    $g.Dispose(); $out.Dispose(); $canvas.Graphics.Dispose(); $canvas.Bitmap.Dispose()
}
New-Item -ItemType Directory -Force (Join-Path $root 'icons'), (Join-Path $root 'icons-light') | Out-Null

function Icon([string]$name, [scriptblock]$draw) {
        $directory = if ($name -eq 'check') { 'icons-light' } else { 'icons' }
        $color = if ($name -eq 'check') { '#FFFCF7' } else { '#145C52' }
        $c = Canvas 64; $g = $c.Graphics
        $pen = [System.Drawing.Pen]::new((Color $color), 3)
        $pen.StartCap = 'Round'; $pen.EndCap = 'Round'; $pen.LineJoin = 'Round'
        & $draw $g $pen
        $pen.Dispose(); Save-Canvas $c "$directory/$name.png" 64
}
Icon 'search' { param($g,$p) $g.DrawEllipse($p, 12, 10, 30, 30); $g.DrawLine($p, 38, 37, 52, 51) }
Icon 'calendar' { param($g,$p) $g.DrawRectangle($p, 15, 17, 34, 33); $g.DrawLine($p, 15, 26, 49, 26); $g.DrawLine($p, 23, 12, 23, 21); $g.DrawLine($p, 41, 12, 41, 21); $g.DrawLine($p, 22, 34, 42, 34); $g.DrawLine($p, 22, 41, 36, 41) }
Icon 'check' { param($g,$p) $g.DrawLines($p, [System.Drawing.PointF[]]@([System.Drawing.PointF]::new(14,32),[System.Drawing.PointF]::new(27,44),[System.Drawing.PointF]::new(50,19))) }
Icon 'info' { param($g,$p) $g.DrawEllipse($p, 12, 12, 40, 40); $g.DrawLine($p, 32, 29, 32, 42); $g.DrawEllipse($p, 31, 21, 2, 2) }
