# Probe a visible main window in a disposable EWZ profile, then request normal close.
param([Parameter(Mandatory)][string]$Runtime)
$ErrorActionPreference = 'Stop'
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class WizWindow {
    [StructLayout(LayoutKind.Sequential)]
    public struct Rect { public int Left, Top, Right, Bottom; }
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr window, out Rect bounds);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr window);
}
'@
$root = [System.IO.Path]::GetFullPath($Runtime) + '\'
$clock = [Diagnostics.Stopwatch]::StartNew()
while ($clock.Elapsed.TotalSeconds -lt 40) {
    foreach ($app in Get-Process) {
        $path = $app.Path
        if (!$path -or !$path.StartsWith($root, [StringComparison]::OrdinalIgnoreCase)) { continue }
        $window = $app.MainWindowHandle
        if ($window -eq 0 -or ![WizWindow]::IsWindowVisible($window)) { continue }
        Start-Sleep -Milliseconds 1100
        $app.Refresh()
        if ($app.HasExited -or $app.MainWindowHandle -ne $window -or ![WizWindow]::IsWindowVisible($window)) { continue }
        $rect = [WizWindow+Rect]::new()
        if (![WizWindow]::GetWindowRect($window, [ref]$rect)) { continue }
        $width = $rect.Right - $rect.Left
        $height = $rect.Bottom - $rect.Top
        if ($width -lt 200 -or $height -lt 120) { continue }
        if (!$app.CloseMainWindow() -or !$app.WaitForExit(10000)) { throw 'App did not close normally' }
        ConvertTo-Json -Compress -InputObject @([IO.Path]::GetFileName($path), $width, $height)
        exit 0
    }
    Start-Sleep -Milliseconds 250
}
throw 'No visible main window from the staged app'
