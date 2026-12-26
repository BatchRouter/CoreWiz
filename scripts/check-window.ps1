# Opens a program and checks that its window appears. A message box does not count.
param([Parameter(Mandatory)] [string] $Program)
$ErrorActionPreference = 'Stop'

Add-Type -Namespace Wiz -Name Window -MemberDefinition @'
[DllImport("user32.dll", CharSet = CharSet.Unicode)]
public static extern int GetClassName(IntPtr window, System.Text.StringBuilder name, int size);
'@

$app = Start-Process -FilePath $Program -PassThru
try {
    for ($try = 0; $try -lt 60 -and -not $app.HasExited -and $app.MainWindowHandle -eq 0; $try++) {
        Start-Sleep -Milliseconds 500
        $app.Refresh()
    }
    if ($app.HasExited) { throw "$Program ended with code $($app.ExitCode) and showed no window." }
    $class = [Text.StringBuilder]::new(256)
    [void][Wiz.Window]::GetClassName($app.MainWindowHandle, $class, $class.Capacity)
    if ("$class" -in '', '#32770') { throw "$Program showed a message box or nothing." }
    Write-Output "$Program opened a window: $($app.MainWindowTitle)"
} finally {
    if (-not $app.HasExited) { $app.Kill(); $app.WaitForExit() }
}
