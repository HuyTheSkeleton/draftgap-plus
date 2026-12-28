param([Parameter(Mandatory)][string]$Path, [Parameter(Mandatory)][string]$Version)
$ErrorActionPreference = 'Stop'
$installer = New-Object -ComObject WindowsInstaller.Installer
$db = $installer.OpenDatabase((Resolve-Path -LiteralPath $Path).Path, 0)
function Read-Column([string]$Query) {
    $view = $db.OpenView($Query)
    # Discard COM method return values; only database rows belong in the pipeline.
    [void]$view.Execute()
    while ($row = $view.Fetch()) { $row.StringData(1) }
    [void]$view.Close()
}
function PropertyValue([string]$Name) {
    Read-Column ("SELECT ``Value`` FROM ``Property`` WHERE ``Property`` = '$Name'")
}
if ($db.SummaryInformation(0).Property(7) -notlike 'x64;*') { throw 'Expected an x64 MSI' }
if (PropertyValue 'ALLUSERS') { throw 'Expected a per-user MSI' }
if ((PropertyValue 'ProductVersion') -ne $Version) { throw 'Wrong MSI version' }
if ((PropertyValue 'ProductName') -cne 'DraftGap+') { throw 'Expected DraftGap+ in Apps & Features' }
$shortcut = Read-Column "SELECT ``Name`` FROM ``Shortcut`` WHERE ``Directory_`` = 'ProgramMenuFolder'"
if (($shortcut -split '\|')[-1] -cne 'DraftGap+') { throw 'Expected DraftGap+ in the Start menu' }
if ((PropertyValue 'UpgradeCode') -ne '{B554BB31-3E47-4795-ADAD-D06BE04B0351}') { throw 'Wrong upgrade family' }
$product = [guid](PropertyValue 'ProductCode')
if ($product -eq [guid]::Empty) { throw 'Missing ProductCode' }
$files = @(Read-Column 'SELECT `FileName` FROM `File`' | ForEach-Object { ($_ -split '\|')[-1] })
if (Compare-Object @('draftgap-native.exe', 'FONT-LICENSE.txt') $files) { throw "Unexpected MSI payload: $files" }
Write-Output "Verified MSI $Version ($product): $files"
