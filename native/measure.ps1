# Run with both apps closed. Only close the windows launched here.
param([Parameter(Mandatory)][string[]]$Executables, [int]$Seconds = 15)
$ErrorActionPreference = 'Stop'
Add-Type -Namespace OxideDraft -Name Window -MemberDefinition @'
[System.Runtime.InteropServices.DllImport("user32.dll")]
public static extern bool ShowWindowAsync(System.IntPtr window, int command);
[System.Runtime.InteropServices.DllImport("user32.dll")]
public static extern bool IsIconic(System.IntPtr window);
'@
function Get-TreeIds([int]$RootId) {
    $all = Get-CimInstance Win32_Process -Property ProcessId,ParentProcessId
    $ids = @($RootId)
    for ($i = 0; $i -lt $ids.Count; $i++) {
        $ids += @($all | Where-Object ParentProcessId -eq $ids[$i] | Select-Object -ExpandProperty ProcessId)
    }
    $ids | Sort-Object
}
foreach ($exe in $Executables) {
    $path = (Resolve-Path $exe).Path
    if (Get-Process -Name ([IO.Path]::GetFileNameWithoutExtension($path)) -ErrorAction SilentlyContinue) { throw "Close $exe first" }
    $window = [IntPtr]::Zero
    $app = Start-Process -FilePath $path -PassThru
    try {
        Start-Sleep 20
        $app.Refresh()
        $window = $app.MainWindowHandle
        if (!$window.ToInt64()) { throw "No window for $exe" }
        foreach ($state in 'Idle','Minimized') {
            if ($state -eq 'Minimized') {
                [void][OxideDraft.Window]::ShowWindowAsync($window, 6)
                Start-Sleep 3
            }
            if ([OxideDraft.Window]::IsIconic($window) -ne ($state -eq 'Minimized')) { throw 'Unexpected window state' }
            $ids = @(Get-TreeIds $app.Id)
            $start = (Get-Process -Id $ids | Measure-Object CPU -Sum).Sum
            $timer = [Diagnostics.Stopwatch]::StartNew()
            $samples = foreach ($n in 1..$Seconds) {
                Start-Sleep 1
                $processes = Get-Process -Id $ids
                ($processes | Measure-Object PrivateMemorySize64 -Sum).Sum / 1MB
            }
            $cpu = ($processes | Measure-Object CPU -Sum).Sum - $start
            $percent = 100 * $cpu / $timer.Elapsed.TotalSeconds
            if (Compare-Object $ids @(Get-TreeIds $app.Id)) { throw 'Process tree changed; repeat measurement' }
            [pscustomobject]@{App=$app.ProcessName; State=$state; Processes=$ids.Count;
                PrivateMiB=[math]::Round(($samples | Measure-Object -Average).Average,1);
                CorePercent=[math]::Round($percent,2)}
        }
    } finally {
        if (!$app.HasExited) {
            # A minimized tray window is hidden, so CloseMainWindow may not find it.
            if ($window -and [OxideDraft.Window]::IsIconic($window)) {
                [void][OxideDraft.Window]::ShowWindowAsync($window, 9)
                Start-Sleep -Milliseconds 300
            }
            $app.Refresh()
            if (!$app.CloseMainWindow() -or !$app.WaitForExit(5000)) {
                Write-Warning "Benchmark process $($app.Id) did not exit. Close it manually."
            }
        }
    }
}
