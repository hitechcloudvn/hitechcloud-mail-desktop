# Packs HiTechCloud Mail for the Microsoft Store: <Out>.msix and <Out>.msixupload, the file Partner Center takes.
#   windows\store\pack.ps1 -Source <folder with the programs> -Release 0.1.91-hitechcloud.4 -Out <path, no extension>
# Not signed: Microsoft signs it once approved. The identity is in identity.json; while that is empty the
# package is only good for trying out, and this says "ready=false".
param(
  [Parameter(Mandatory)][string]$Source,
  [Parameter(Mandatory)][string]$Release,
  [Parameter(Mandatory)][string]$Out
)
$ErrorActionPreference = 'Stop'
# The Store keeps the fourth number for itself and takes no version starting with 0, so
# 0.1.91-hitechcloud.4 is 1.1.9104.0: always higher for a later release.
if ($Release -notmatch '^(\d+)\.(\d+)\.(\d+)(?:-hitechcloud\.(\d+))?$') { throw "Not a release: $Release" }
$major, $minor, $patch, $build = 1..4 | ForEach-Object { [int]$Matches[$_] }
if ($build -gt 99 -or $patch -gt 654) { throw "No Store version for $Release" }
$Version = "$($major + 1).$minor.$($patch * 100 + $build).0"
"$Release is $Version in the Store"

$id = Get-Content -Raw -Encoding utf8 "$PSScriptRoot\identity.json" | ConvertFrom-Json
$given = @($id.name, $id.publisher, $id.publisherDisplayName | Where-Object { $_ })
if ($given.Count -notin 0, 3) { throw 'identity.json needs all three values, or none' }
$ready = $given.Count -eq 3
if (-not $ready) {
  $id = [pscustomobject]@{ name = 'HiTechCloud.MailTest'; publisher = 'CN=HiTechCloud Test'; publisherDisplayName = 'HiTechCloud' }
}

$kit = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\10.*\x64\makeappx.exe" |
  Sort-Object { [version]$_.Directory.Parent.Name } | Select-Object -Last 1
if (-not $kit) { throw 'No Windows SDK' }
$kit = $kit.DirectoryName
function Run($tool) {
  & "$kit\$tool" @args | Out-Host
  if ($LASTEXITCODE -ne 0) { throw "$tool failed: $LASTEXITCODE" }
}

$work = Join-Path ([IO.Path]::GetTempPath()) "store-$([guid]::NewGuid())"
$layout = "$work\package"
New-Item -ItemType Directory $layout | Out-Null
try {
  Copy-Item "$Source\*" $layout -Recurse
  Copy-Item "$PSScriptRoot\Assets" $layout -Recurse
  $xml = Get-Content -Raw -Encoding utf8 "$PSScriptRoot\AppxManifest.xml"
  $values = @{ NAME = $id.name; PUBLISHER = $id.publisher; PUBLISHERDISPLAYNAME = $id.publisherDisplayName; VERSION = $Version }
  foreach ($k in $values.Keys) { $xml = $xml.Replace("@$k@", [Security.SecurityElement]::Escape($values[$k])) }
  if ($xml -match '@[A-Z]+@') { throw "Not filled in: $($Matches[0])" }
  [IO.File]::WriteAllText("$layout\AppxManifest.xml", $xml)
  Run makepri.exe createconfig /cf "$work\pri.xml" /dq en-US /pv 10.0.0 /o
  # Every picture in one resources.pri: by default each size gets a file of its own, for a .msixbundle.
  $pri = [xml](Get-Content -Raw "$work\pri.xml")
  $pri.resources.SelectNodes('packaging') | ForEach-Object { [void]$pri.resources.RemoveChild($_) }
  $pri.Save("$work\pri.xml")
  Run makepri.exe new /pr $layout /cf "$work\pri.xml" /mn "$layout\AppxManifest.xml" /of "$layout\resources.pri" /o
  Run makeappx.exe pack /d $layout /p "$Out.msix" /o
  Remove-Item "$Out.msixupload", "$Out.zip" -ErrorAction Ignore
  Compress-Archive "$Out.msix" "$Out.zip" -CompressionLevel NoCompression
  Move-Item "$Out.zip" "$Out.msixupload"
} finally {
  Remove-Item $work -Recurse -Force
}
"ready=$($ready.ToString().ToLower())"
if ($env:GITHUB_OUTPUT) { "ready=$($ready.ToString().ToLower())" >> $env:GITHUB_OUTPUT }
