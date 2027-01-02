# The Microsoft Store's version of a release. The Store keeps the fourth number for itself
# (always 0), takes no version starting with 0, and every package must be higher than the last.
# So one is added to the first number, and -hitechcloud.N goes into the third:
#   0.1.91-hitechcloud.5 is 1.1.9105.0, 1.1.0 is 2.1.0.0, 1.1.1 is 2.1.100.0
# The one added stays for good: without it 1.1.0 would be below what 0.1.91-hitechcloud.5 was.
# Dot-sourced by pack.ps1; version-tests.ps1 tries it.
function Get-StoreVersion([string]$Release) {
  if ($Release -notmatch '^(\d+)\.(\d+)\.(\d+)(?:-hitechcloud\.(\d+))?$') { throw "Not a release: $Release" }
  $major, $minor, $patch, $build = 1..4 | ForEach-Object { [int]$Matches[$_] }
  if ($build -gt 99 -or $patch -gt 654 -or $minor -gt 65535 -or $major -gt 65534) { throw "No Store version for $Release" }
  "$($major + 1).$minor.$($patch * 100 + $build).0"
}
