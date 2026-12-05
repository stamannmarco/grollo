# Baut das Paket zum Weitergeben: dist\Grollo-Setup-<Version>.exe (Installer, braucht NSIS) und dist\Grollo-<Version>-windows.zip
# Inhalt: grollo.exe, data (Tabellen-Definitionen, Tipp-Regeln, Gewichte, Dungeon-Daten), Addon, LIESMICH, Lizenzen
param(
  [switch]$NoBuild,          # exe schon gebaut (z. B. in GitHub Actions)
  [string]$Version = ""      # sonst aus app\Cargo.toml
)
$ErrorActionPreference = "Stop"
$root = $PSScriptRoot
if (-not $Version) { $Version = (Select-String -Path "$root\app\Cargo.toml" -Pattern '^version = "(.+)"').Matches[0].Groups[1].Value }
if (-not $NoBuild) {
  Push-Location "$root\app"
  cargo build --release --bin grollo
  if ($LASTEXITCODE -ne 0) { throw "Build fehlgeschlagen" }
  Pop-Location
}
$stage = Join-Path ([System.IO.Path]::GetTempPath()) "grollo-pack"
if (Test-Path $stage) { Remove-Item $stage -Recurse -Force }
$out = "$stage\Grollo"
New-Item -ItemType Directory -Force "$out\data\dbd", "$out\data\tips", "$out\addon" | Out-Null
Copy-Item "$root\app\target\release\grollo.exe" "$out\"
Copy-Item "$root\data\dbd\*.dbd" "$out\data\dbd\"
Copy-Item "$root\data\tips\*.json" "$out\data\tips\"
Copy-Item "$root\data\statweights.json", "$root\data\dungeons.json" "$out\data\"
Copy-Item "$root\addon\Grollo" "$out\addon\Grollo" -Recurse
Copy-Item "$root\LIESMICH.txt" "$out\"
Copy-Item "$root\LICENSE" "$out\LICENSE.txt"
Copy-Item "$root\app\assets\fonts\OFL-*.txt" "$out\"
New-Item -ItemType Directory -Force "$root\dist" | Out-Null
$zip = "$root\dist\Grollo-$Version-windows.zip"
if (Test-Path $zip) { Remove-Item $zip }
Compress-Archive -Path $out -DestinationPath $zip
"Fertig: $zip ($([math]::Round((Get-Item $zip).Length / 1MB, 1)) MB)"

# Installer (NSIS): makensis aus dem PATH oder dem Standard-Installationsort
$nsis = (Get-Command makensis -ErrorAction SilentlyContinue).Source
if (-not $nsis) { foreach ($p in @("${env:ProgramFiles(x86)}\NSIS\makensis.exe", "$env:ProgramFiles\NSIS\makensis.exe")) { if (Test-Path $p) { $nsis = $p; break } } }
if ($nsis) {
  & $nsis /V2 "/DVERSION=$Version" "/DSRC=$out" "/DOUT=$root\dist" "$root\installer\grollo.nsi"
  if ($LASTEXITCODE -ne 0) { throw "Installer fehlgeschlagen" }
  "Fertig: $root\dist\Grollo-Setup-$Version.exe"
} else {
  "Hinweis: NSIS nicht gefunden (https://nsis.sourceforge.io), nur das Zip gebaut."
}
Remove-Item $stage -Recurse -Force
