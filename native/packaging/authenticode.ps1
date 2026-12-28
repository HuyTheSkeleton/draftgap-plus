param([Parameter(Mandatory)][string]$Path)
$ErrorActionPreference = 'Stop'
if (!$env:NATIVE_PFX_BASE64 -or !$env:NATIVE_PFX_PASSWORD) {
    throw 'Configure both Authenticode secrets or neither.'
}
$cert = [System.Security.Cryptography.X509Certificates.X509Certificate2]::new(
    [Convert]::FromBase64String($env:NATIVE_PFX_BASE64), $env:NATIVE_PFX_PASSWORD,
    [System.Security.Cryptography.X509Certificates.X509KeyStorageFlags]::UserKeySet)
try {
    $result = Set-AuthenticodeSignature -LiteralPath $Path -Certificate $cert -HashAlgorithm SHA256 -TimestampServer 'http://timestamp.digicert.com'
    $check = Get-AuthenticodeSignature -LiteralPath $Path
    if ($result.Status -ne 'Valid' -or $check.Status -ne 'Valid' -or !$check.TimeStamperCertificate) {
        throw "Authenticode signing or timestamp verification failed: $Path"
    }
} finally {
    $cert.Dispose()
}
