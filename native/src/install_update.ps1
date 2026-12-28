# Embedded in the native executable. No paths or manifest fields are interpolated into code.
$ErrorActionPreference = 'Stop'
$parent = [Diagnostics.Process]::GetProcessById([int]$env:DG_PARENT)
$msi = $env:DG_MSI
$lock = [IO.File]::Open($msi, 'Open', 'Read', 'Read')
$sha = [Security.Cryptography.SHA256]::Create()
if ([Convert]::ToBase64String($sha.ComputeHash($lock)) -cne $env:DG_HASH) { throw 'MSI changed' }
$sha.Dispose()
Add-Type -AssemblyName System.Windows.Forms
$notice = $null
$restart = $false
try {
    [Console]::OpenStandardOutput().WriteByte(1)
    if (!$parent.WaitForExit(30000)) { throw 'DraftGap+ did not exit' }
    $league = [Diagnostics.Process]::GetProcesses() | Where-Object { $_.ProcessName -in 'LeagueClient','LeagueClientUx','League of Legends' }
    if ($league) {
        $notice = 'Update postponed. Close League, reopen DraftGap+ and check again.'
    } else {
        $installer = [Diagnostics.Process]::Start([Environment]::SystemDirectory + '\msiexec.exe', '/i "' + $msi + '" /passive /norestart')
        $installer.WaitForExit()
        switch ($installer.ExitCode) {
            0    { $restart = $true }
            1602 { $notice = 'Update cancelled. Reopen DraftGap+ from Start when ready.' }
            1641 { $notice = 'Windows Installer initiated a reboot. Open DraftGap+ after Windows restarts.' }
            3010 { $notice = 'Update installed. Restart Windows before opening DraftGap+.' }
            default { $notice = "Installer error $($installer.ExitCode). Reopen DraftGap+ and retry, or repair with the original MSI." }
        }
    }
} catch {
    $notice = 'Update failed. Reopen DraftGap+ from Start and retry, or repair with the original MSI.'
} finally {
    $lock.Dispose()
    try {
        [IO.File]::Delete($msi)
        [IO.Directory]::Delete([IO.Path]::GetDirectoryName($msi))
    } catch { $notice += " Remove the temporary installer manually: $msi" }
}
if ($restart) {
    try { [void][Diagnostics.Process]::Start($env:DG_APP) }
    catch { $notice += ' Update installed. Open DraftGap+ manually from Start.' }
}
if ($notice) { [void][Windows.Forms.MessageBox]::Show($notice, 'DraftGap+') }
