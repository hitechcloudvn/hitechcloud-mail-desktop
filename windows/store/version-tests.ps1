# Tries version.ps1, on any system with PowerShell: pwsh windows/store/version-tests.ps1
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot/version.ps1"
function Check([string]$what, [bool]$ok) {
  if (-not $ok) { throw "failed: $what" }
  "ok: $what"
}

Check 'what the Store has had' ((Get-StoreVersion '0.1.91-hitechcloud.5') -eq '1.1.9105.0')
Check '1.1.0' ((Get-StoreVersion '1.1.0') -eq '2.1.0.0')

# In the order they come out, each is higher than the one before, with a last part of 0.
$releases = '0.1.91-hitechcloud.4', '0.1.91-hitechcloud.5', '0.1.94-hitechcloud.1', '1.1.0',
  '1.1.1', '1.1.1-hitechcloud.1', '1.1.2', '1.1.10', '1.2.0', '1.10.0', '2.0.0'
$last = [version]'0.0.0.0'
foreach ($release in $releases) {
  $version = [version](Get-StoreVersion $release)
  Check "$release is $version, higher than $last" ($version -gt $last)
  Check "$release ends in 0 and does not start with it" ($version.Revision -eq 0 -and $version.Major -gt 0)
  Check "$release fits in 16 bits" (@($version.Major, $version.Minor, $version.Build | Where-Object { $_ -gt 65535 }).Count -eq 0)
  $last = $version
}

foreach ($bad in 'v1.1.0', '1.1', '1.1.0-beta', '1.1.655', '1.1.0-hitechcloud.100') {
  $refused = $false
  try { Get-StoreVersion $bad | Out-Null } catch { $refused = $true }
  Check "$bad is refused" $refused
}

# The release being built, as Cargo.toml has it, is above the last one in the Store.
$cargo = Get-Content "$PSScriptRoot/../../Cargo.toml" | Select-String '^version = "(.+)"' | Select-Object -First 1
$now = $cargo.Matches[0].Groups[1].Value
Check "Cargo.toml's $now is above 1.1.9105.0" ([version](Get-StoreVersion $now) -gt [version]'1.1.9105.0')
