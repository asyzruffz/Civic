Add-Type -AssemblyName System.Drawing
$ErrorActionPreference = 'Stop'
$root = $PSScriptRoot
$scale = 3

function Color([string]$hex) { [System.Drawing.ColorTranslator]::FromHtml($hex) }
function RoundedPath([float]$x, [float]$y, [float]$w, [float]$h, [float]$r) {
    $p = [System.Drawing.Drawing2D.GraphicsPath]::new()
    $d = 2 * $r
    $p.AddArc($x, $y, $d, $d, 180, 90); $p.AddArc($x + $w - $d, $y, $d, $d, 270, 90)
    $p.AddArc($x + $w - $d, $y + $h - $d, $d, $d, 0, 90); $p.AddArc($x, $y + $h - $d, $d, $d, 90, 90)
    $p.CloseFigure(); return $p
}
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
function Surface([string]$name, [string]$fill, [string]$border, [int]$radius, [string]$top = '', [string]$bottom = '') {
    $c = Canvas 64; $g = $c.Graphics
    $p = RoundedPath 1 1 62 62 $radius
    $brush = [System.Drawing.SolidBrush]::new((Color $fill)); $g.FillPath($brush, $p); $brush.Dispose()
    $pen = [System.Drawing.Pen]::new((Color $border), 1); $g.DrawPath($pen, $p); $pen.Dispose(); $p.Dispose()
    if ($top) { $pen = [System.Drawing.Pen]::new((Color $top), 1); $g.DrawLine($pen, $radius, 2, (64-$radius), 2); $pen.Dispose() }
    if ($bottom) { $pen = [System.Drawing.Pen]::new((Color $bottom), 1); $g.DrawLine($pen, $radius, 62, (64-$radius), 62); $pen.Dispose() }
    Save-Canvas $c "surfaces/$name.png" 64
}
New-Item -ItemType Directory -Force (Join-Path $root 'surfaces'), (Join-Path $root 'icons'), (Join-Path $root 'icons-light') | Out-Null
Surface 'base' '#F4EFE7' '#E4DBCE' 16
Surface 'raised' '#F8F4ED' '#E8DFD2' 16 '#FFFCF7' '#D8CCBD'
Surface 'inset' '#EAE2D6' '#CCBFAF' 16 '#CBBEAE' '#FAF6EF'
Surface 'pressed' '#DDD2C2' '#B9AA97' 16 '#B6A794' '#F3EBDD'
Surface 'primary' '#0E625F' '#094A49' 16 '#438B80' '#094A49'
Surface 'primary-hover' '#16766D' '#0C5D57' 16 '#69A99C' '#0C5D57'
Surface 'primary-pressed' '#094B49' '#073D3C' 16 '#073D3C' '#337C74'
Surface 'disabled' '#D8D1C8' '#CEC7BE' 16
Surface 'outline' '#F8F4ED' '#377F70' 16
Surface 'field' '#F8F5EF' '#C8BFB2' 8
Surface 'field-focus' '#F8F5EF' '#267B70' 8
Surface 'field-error' '#FFF8F4' '#B7433F' 8
Surface 'field-valid' '#F8F5EF' '#318065' 8
Surface 'success' '#E6EDD9' '#BCCEB0' 12
Surface 'warning' '#F9EBD6' '#E5C99E' 12
Surface 'danger' '#F8DFDA' '#E4B7AC' 12
Surface 'tooltip' '#35342F' '#282824' 8
Surface 'skeleton' '#D6CDC1' '#D6CDC1' 12

function Icon([string]$name, [scriptblock]$draw) {
    foreach ($variant in @(@('icons', '#145C52'), @('icons-light', '#FFFCF7'))) {
        $c = Canvas 64; $g = $c.Graphics
        $pen = [System.Drawing.Pen]::new((Color $variant[1]), 3)
        $pen.StartCap = 'Round'; $pen.EndCap = 'Round'; $pen.LineJoin = 'Round'
        & $draw $g $pen
        $pen.Dispose(); Save-Canvas $c "$($variant[0])/$name.png" 64
    }
}
Icon 'search' { param($g,$p) $g.DrawEllipse($p, 12, 10, 30, 30); $g.DrawLine($p, 38, 37, 52, 51) }
Icon 'home' { param($g,$p) $g.DrawLines($p, [System.Drawing.PointF[]]@([System.Drawing.PointF]::new(11,29),[System.Drawing.PointF]::new(32,12),[System.Drawing.PointF]::new(53,29))); $g.DrawLines($p, [System.Drawing.PointF[]]@([System.Drawing.PointF]::new(16,27),[System.Drawing.PointF]::new(16,50),[System.Drawing.PointF]::new(27,50),[System.Drawing.PointF]::new(27,37),[System.Drawing.PointF]::new(37,37),[System.Drawing.PointF]::new(37,50),[System.Drawing.PointF]::new(48,50),[System.Drawing.PointF]::new(48,27))) }
Icon 'user' { param($g,$p) $g.DrawEllipse($p, 25, 11, 14, 14); $g.DrawArc($p, 16, 30, 32, 28, 180, 180); $g.DrawLine($p, 16, 44, 48, 44) }
Icon 'calendar' { param($g,$p) $g.DrawRectangle($p, 15, 17, 34, 33); $g.DrawLine($p, 15, 26, 49, 26); $g.DrawLine($p, 23, 12, 23, 21); $g.DrawLine($p, 41, 12, 41, 21); $g.DrawLine($p, 22, 34, 42, 34); $g.DrawLine($p, 22, 41, 36, 41) }
Icon 'heart' { param($g,$p) $path = [System.Drawing.Drawing2D.GraphicsPath]::new(); $path.AddBezier(32, 49, 23, 42, 11, 34, 11, 23); $path.AddBezier(11, 23, 11, 11, 25, 9, 32, 20); $path.AddBezier(32, 20, 39, 9, 53, 11, 53, 23); $path.AddBezier(53, 23, 53, 34, 41, 42, 32, 49); $g.DrawPath($p, $path); $path.Dispose() }
Icon 'location' { param($g,$p) $path = [System.Drawing.Drawing2D.GraphicsPath]::new(); $path.AddBezier(32, 52, 28, 46, 16, 34, 16, 26); $path.AddBezier(16, 26, 16, 5, 48, 5, 48, 26); $path.AddBezier(48, 26, 48, 34, 36, 46, 32, 52); $g.DrawPath($p, $path); $path.Dispose(); $g.DrawEllipse($p, 27, 21, 10, 10) }
Icon 'bell' { param($g,$p) $path = [System.Drawing.Drawing2D.GraphicsPath]::new(); $path.AddBezier(18, 41, 22, 37, 21, 32, 21, 26); $path.AddBezier(21, 26, 21, 10, 43, 10, 43, 26); $path.AddBezier(43, 26, 43, 32, 42, 37, 46, 41); $path.CloseFigure(); $g.DrawPath($p, $path); $path.Dispose(); $g.DrawArc($p, 27, 42, 10, 8, 0, 180) }
Icon 'settings' { param($g,$p) $pts = @(); for ($i=0; $i -lt 24; $i++) { $a = ($i*15-90)*[Math]::PI/180; $r = if (($i % 3) -eq 1) { 22 } else { 18 }; $pts += [System.Drawing.PointF]::new(32+$r*[Math]::Cos($a),32+$r*[Math]::Sin($a)) }; $g.DrawPolygon($p, [System.Drawing.PointF[]]$pts); $g.DrawEllipse($p, 25, 25, 14, 14) }
Icon 'check' { param($g,$p) $g.DrawLines($p, [System.Drawing.PointF[]]@([System.Drawing.PointF]::new(14,32),[System.Drawing.PointF]::new(27,44),[System.Drawing.PointF]::new(50,19))) }
Icon 'close' { param($g,$p) $g.DrawLine($p, 18, 18, 46, 46); $g.DrawLine($p, 46, 18, 18, 46) }
Icon 'chevron-left' { param($g,$p) $g.DrawLines($p, [System.Drawing.PointF[]]@([System.Drawing.PointF]::new(38,16),[System.Drawing.PointF]::new(22,32),[System.Drawing.PointF]::new(38,48))) }
Icon 'chevron-right' { param($g,$p) $g.DrawLines($p, [System.Drawing.PointF[]]@([System.Drawing.PointF]::new(26,16),[System.Drawing.PointF]::new(42,32),[System.Drawing.PointF]::new(26,48))) }
Icon 'info' { param($g,$p) $g.DrawEllipse($p, 12, 12, 40, 40); $g.DrawLine($p, 32, 29, 32, 42); $g.DrawEllipse($p, 31, 21, 2, 2) }
Icon 'warning' { param($g,$p) $g.DrawPolygon($p, [System.Drawing.PointF[]]@([System.Drawing.PointF]::new(32,10),[System.Drawing.PointF]::new(54,49),[System.Drawing.PointF]::new(10,49))); $g.DrawLine($p, 32, 23, 32, 36); $g.DrawEllipse($p, 31, 41, 2, 2) }
Icon 'mail' { param($g,$p) $g.DrawRectangle($p, 11, 18, 42, 29); $g.DrawLines($p, [System.Drawing.PointF[]]@([System.Drawing.PointF]::new(12,20),[System.Drawing.PointF]::new(32,35),[System.Drawing.PointF]::new(52,20))) }
