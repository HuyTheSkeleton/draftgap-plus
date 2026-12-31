# Embedded in the native executable. No paths or manifest fields are interpolated into code.
$ErrorActionPreference = 'Stop'
$parent = [Diagnostics.Process]::GetProcessById([int]$env:OXIDE_PARENT)
$msi = $env:OXIDE_MSI
$lock = [IO.File]::Open($msi, 'Open', 'Read', 'Read')
$sha = [Security.Cryptography.SHA256]::Create()
if ([Convert]::ToBase64String($sha.ComputeHash($lock)) -cne $env:OXIDE_HASH) { throw 'MSI changed' }
$sha.Dispose()
Add-Type -AssemblyName System.Windows.Forms
$notice = $null
$restart = $false
try {
    [Console]::OpenStandardOutput().WriteByte(1)
    if (!$parent.WaitForExit(30000)) { throw 'OxideDraft did not exit' }
    $league = [Diagnostics.Process]::GetProcesses() | Where-Object { $_.ProcessName -in 'LeagueClient','LeagueClientUx','League of Legends' }
    if ($league) {
        $notice = 'Update postponed. Close League, reopen OxideDraft and check again.'
    } else {
        $installer = [Diagnostics.Process]::Start([Environment]::SystemDirectory + '\msiexec.exe', '/i "' + $msi + '" /passive /norestart')
        $installer.WaitForExit()
        switch ($installer.ExitCode) {
            0    { $restart = $true }
            1602 { $notice = 'Update cancelled. Reopen OxideDraft from Start when ready.' }
            1641 { $notice = 'Windows Installer initiated a reboot. Open OxideDraft after Windows restarts.' }
            3010 { $notice = 'Update installed. Restart Windows before opening OxideDraft.' }
            default { $notice = "Installer error $($installer.ExitCode). Reopen OxideDraft and retry, or repair with the original MSI." }
        }
    }
} catch {
    $notice = 'Update failed. Reopen OxideDraft from Start and retry, or repair with the original MSI.'
} finally {
    $lock.Dispose()
    try {
        [IO.File]::Delete($msi)
        [IO.Directory]::Delete([IO.Path]::GetDirectoryName($msi))
    } catch { $notice += " Remove the temporary installer manually: $msi" }
}
if ($restart) {
    try { [void][Diagnostics.Process]::Start($env:OXIDE_APP) }
    catch { $notice += ' Update installed. Open OxideDraft manually from Start.' }
}
if ($notice) { [void][Windows.Forms.MessageBox]::Show($notice, 'OxideDraft') }
