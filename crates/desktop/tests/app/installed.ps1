# Checks that this app is installed once, and that nothing of the Electron version is left but the
# user's data.
param([Parameter(Mandatory)] [string] $Version)

$ErrorActionPreference = "Stop"
$electronId = "4992a1eb-eb22-553e-9dd4-938504c955f7"
$uninstall = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall"

function Check([bool] $Holds, [string] $What) {
    if (-not $Holds) { throw "Failed: $What" }
    Write-Host "ok: $What"
}

$entries = @(Get-ChildItem $uninstall | Get-ItemProperty | Where-Object DisplayName -Like "OpenInventory*")
$entries | Format-List DisplayName, DisplayVersion, InstallLocation, UninstallString
Check ($entries.Count -eq 1) "Windows lists the app once"
Check ($entries[0].DisplayVersion -eq $Version) "it lists version $Version"
Check (-not (Test-Path "$uninstall\$electronId")) "the old entry is gone"
Check (-not (Test-Path "HKCU:\Software\$electronId")) "the old install location is gone"
Check (-not (Test-Path "$env:LOCALAPPDATA\Programs\openinventory")) "the old folder is gone"
Check (Test-Path "$env:APPDATA\openinventory\data") "the user's data is still there"

$installed = "$env:LOCALAPPDATA\OpenInventory"
foreach ($file in "OpenInventory.exe", "web\index.html", "CREDITS.md", "licenses\steam-user.txt") {
    Check (Test-Path "$installed\$file") "$file is installed"
}

$shell = New-Object -ComObject WScript.Shell
$folders = [Environment]::GetFolderPath("Desktop"), [Environment]::GetFolderPath("Programs")
foreach ($folder in $folders) {
    $links = @(Get-ChildItem $folder -Recurse -Filter "OpenInventory*.lnk")
    Check ($links.Count -eq 1) "one shortcut in $folder"
    $target = $shell.CreateShortcut($links[0].FullName).TargetPath
    Check ($target -eq "$installed\OpenInventory.exe") "it starts the new app"
}
