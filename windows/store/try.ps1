# Installs the Store package on a CI machine, opens it, starts the assistants' helper by its name,
# and uninstalls it. Only on CI: it makes the machine trust a certificate of its own.
#   windows\store\try.ps1 -Package <the .msix>
param(
  [Parameter(Mandatory)][string]$Package
)
$ErrorActionPreference = 'Stop'
$Process = 'hitechcloud-mail'
if (-not $env:CI) { throw 'Only on CI' }
# PowerShell 7 loads the Appx module only through Windows PowerShell on some machines.
if ($PSVersionTable.PSEdition -eq 'Core') { Import-Module Appx -UseWindowsPowerShell -WarningAction SilentlyContinue }
function Check([string]$what, [bool]$ok) {
  if (-not $ok) { throw "failed: $what" }
  "ok: $what"
}
function Count { @(Get-Process $Process -ErrorAction Ignore).Count }

$zip = [IO.Compression.ZipFile]::OpenRead((Resolve-Path $Package))
$reader = [IO.StreamReader]::new($zip.GetEntry('AppxManifest.xml').Open())
$manifest = [xml]$reader.ReadToEnd()
$reader.Dispose(); $zip.Dispose()
$name = $manifest.Package.Identity.Name

# A signed copy, which Windows installs. The one for the Store stays unsigned.
$signed = Join-Path ([IO.Path]::GetTempPath()) 'try.msix'
Copy-Item $Package $signed -Force
$cert = New-SelfSignedCertificate -Type CodeSigningCert -Subject $manifest.Package.Identity.Publisher -CertStoreLocation Cert:\CurrentUser\My
$file = "$signed.cer"
Export-Certificate -Cert $cert -FilePath $file | Out-Null
Import-Certificate $file -CertStoreLocation Cert:\LocalMachine\TrustedPeople | Out-Null
$signtool = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\10.*\x64\signtool.exe" | Select-Object -Last 1
& $signtool sign /fd SHA256 /sha1 $cert.Thumbprint $signed | Out-Host
Check 'signed' ($LASTEXITCODE -eq 0)

Add-AppxPackage $signed
$app = Get-AppxPackage $name
Check 'installs' ($null -ne $app)
try {
  Start-Process "shell:AppsFolder\$($app.PackageFamilyName)!App"
  Start-Sleep 12
  Check 'opens' ((Count) -eq 1)
  $folder = "$env:LOCALAPPDATA\Packages\$($app.PackageFamilyName)\LocalState"
  Check 'keeps its files in the package' ((Test-Path "$folder\Data") -and -not (Test-Path "$env:APPDATA\HiTechCloud Mail"))
  # Assistants on, as Settings leaves it, and the app started again.
  Get-Process $Process | Stop-Process -Force
  Start-Sleep 2
  [IO.File]::WriteAllText("$folder\Data\assistants.json", '{"on":true}')
  Start-Process "shell:AppsFolder\$($app.PackageFamilyName)!App"
  Start-Sleep 12
  Check 'listens for assistants' (@([IO.Directory]::GetFiles('\\.\pipe\') -match 'HiTechCloudMail\.MCP').Count -gt 0)
  # What Settings > Assistants tells people to run (src/store_windows.rs). It gives up within
  # half a minute if it can't reach the app; reached, it waits for the user to allow it.
  $start = [Diagnostics.ProcessStartInfo]::new("$env:LOCALAPPDATA\Microsoft\WindowsApps\hitechcloud-mail-mcp.exe")
  $start.UseShellExecute = $false
  $start.RedirectStandardInput = $true
  $start.RedirectStandardError = $true
  $helper = [Diagnostics.Process]::Start($start)
  $ended = $helper.WaitForExit(35000)
  if ($ended) { $helper.StandardError.ReadToEnd() } else { $helper.Kill() }
  Check 'the helper reaches the app' (-not $ended)
  Check 'one HiTechCloud Mail runs' ((Count) -eq 1)
} finally {
  Get-Process $Process -ErrorAction Ignore | Stop-Process -Force
  Get-WinEvent -FilterHashtable @{ LogName = 'Application'; Level = 2; StartTime = (Get-Date).AddMinutes(-3) } -ErrorAction Ignore |
    Select-Object -First 5 | ForEach-Object { $_.Message } | Out-Host
}
Remove-AppxPackage $app.PackageFullName
Check 'uninstalls' ($null -eq (Get-AppxPackage $name) -and -not (Test-Path "$env:LOCALAPPDATA\Packages\$($app.PackageFamilyName)\LocalState"))
