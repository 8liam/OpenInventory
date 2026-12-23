# Updates a released Electron version to this app, as it happens on a user's machine, and back:
#
#   takeover.ps1 -Old <Electron installer> -New <folder with our installer and latest.yml> -Version 1.2.3 -Pictures <folder>
#
# For a CI machine only: it installs, ends and removes the app of whoever runs it.
param(
    [Parameter(Mandatory)] [string] $Old,
    [Parameter(Mandatory)] [string] $New,
    [Parameter(Mandatory)] [string] $Version,
    [Parameter(Mandatory)] [string] $Pictures
)
$ErrorActionPreference = "Stop"
if (-not $env:CI) { throw "This is for CI" }

$id = "4992a1eb-eb22-553e-9dd4-938504c955f7"
$uninstall = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall"
$folder = "$env:LOCALAPPDATA\Programs\openinventory"
$app = "$folder\OpenInventory.exe"
$cache = "$env:LOCALAPPDATA\openinventory-updater"
$userData = "$env:APPDATA\openinventory"
$startMenu = "$([Environment]::GetFolderPath('Programs'))\OpenInventory.lnk"
$desktop = "$([Environment]::GetFolderPath('Desktop'))\OpenInventory.lnk"
$installer = "$New\OpenInventory-$Version-win-x64.exe"
$port = 8123
$debugPort = 9333
$data = "$PSScriptRoot\..\..\tests\app\takeover.mjs"

function Check([bool] $Holds, [string] $What) {
    if (-not $Holds) { throw "Failed: $What" }
    Write-Host "ok: $What"
}

function Wait-Until([string] $What, [int] $Seconds, [scriptblock] $Probe) {
    $deadline = (Get-Date).AddSeconds($Seconds)
    while (-not (& $Probe)) {
        if ((Get-Date) -gt $deadline) { throw "Timed out after ${Seconds}s: $What" }
        Start-Sleep -Milliseconds 250
    }
    Write-Host "ok: $What"
}

function Get-Apps { @(Get-Process -Name OpenInventory -ErrorAction SilentlyContinue) }
function Close-App { taskkill /IM OpenInventory.exe | Out-Host }
function Get-Entries {
    @(Get-ChildItem $uninstall | Get-ItemProperty | Where-Object DisplayName -Like "OpenInventory*")
}

function Install([string] $Installer, [string[]] $Arguments) {
    $process = Start-Process $Installer -ArgumentList $Arguments -Wait -PassThru
    Check ($process.ExitCode -eq 0) "$(Split-Path -Leaf $Installer) $Arguments ends with 0"
}

# There is one app, it is the one expected, and the shortcuts start it.
function Check-Installed([string] $Expected, [bool] $IsElectron) {
    $entries = Get-Entries
    $entries | Format-List DisplayName, DisplayVersion, UninstallString, EstimatedSize | Out-Host
    Check ($entries.Count -eq 1) "Windows lists the app once"
    Check ($entries[0].PSChildName -eq $id) "under the id it always had"
    Check ($entries[0].DisplayVersion -eq $Expected) "as version $Expected"
    Check ((Get-ItemProperty "HKCU:\Software\$id").InstallLocation -eq $folder) "in the folder it always had"
    Check (Test-Path $app) "the program is there"
    Check ((Test-Path "$folder\resources") -eq $IsElectron) "Electron's files are there: $IsElectron"
    Check ((Test-Path "$folder\licenses\rust-crates.html") -eq (-not $IsElectron)) "ours are there: $(-not $IsElectron)"
    Check (-not (Test-Path "$folder.new")) "nothing is left of the unpacking"
    $shell = New-Object -ComObject WScript.Shell
    foreach ($link in $startMenu, $desktop) {
        Check ($shell.CreateShortcut($link).TargetPath -eq $app) "$link starts it"
    }
}

function Save-Screen([string] $Name) {
    Add-Type -AssemblyName System.Windows.Forms, System.Drawing
    $area = [System.Windows.Forms.SystemInformation]::VirtualScreen
    $picture = New-Object System.Drawing.Bitmap $area.Width, $area.Height
    [System.Drawing.Graphics]::FromImage($picture).CopyFromScreen($area.Location, [System.Drawing.Point]::Empty, $area.Size)
    $picture.Save("$Pictures\$Name.png")
}

New-Item -ItemType Directory -Force $Pictures | Out-Null
Get-AuthenticodeSignature $Old, $installer | Format-Table Status, Path | Out-Host

# Starts the Electron version, which finds the update and asks about it.
function Start-Electron([string] $Log) {
    Set-Content "$folder\resources\app-update.yml" @"
provider: generic
url: http://127.0.0.1:$port
updaterCacheDirName: openinventory-updater
"@
    Start-Process $app -ArgumentList "--remote-debugging-port=$debugPort" `
        -RedirectStandardOutput "$Pictures\$Log.log" -RedirectStandardError "$Pictures\$Log-errors.log"
}

function Wait-Window([string] $Title, [int] $Seconds) {
    Wait-Until "the window in front is '$Title'" $Seconds { Get-Apps | Where-Object MainWindowTitle -EQ $Title }
}

function Use-Data([string[]] $Arguments) {
    node $data @Arguments | Out-Host
    Check ($LASTEXITCODE -eq 0) "data: $Arguments"
}

# The new app is open, as one process, with what the user had in the Electron version.
function Check-Data([string] $Picture) {
    Wait-Window "OpenInventory" 60
    Start-Sleep 10
    $process = Get-Apps
    Check ($process.Count -eq 1) "it is still running, as one process"
    Save-Screen $Picture
    $ports = (Get-NetTCPConnection -State Listen -OwningProcess $process[0].Id).LocalPort
    Use-Data (@("check") + $ports)
}

Write-Host "--- The Electron version finds the update and installs it as it ends"
Install $Old "/S"
# electron-builder puts a fourth number behind it in the program.
$oldVersion = (Get-Item $app).VersionInfo.ProductVersion -replace '^(\d+\.\d+\.\d+).*', '$1'
Check-Installed $oldVersion $true
$feed = Start-Process python -ArgumentList "-m http.server $port --bind 127.0.0.1 --directory `"$New`"" -PassThru `
    -RedirectStandardOutput "$Pictures\feed-out.log" -RedirectStandardError "$Pictures\feed.log"
Wait-Until "the feed answers" 60 { Test-Connection 127.0.0.1 -TcpPort $port -Quiet }
Use-Data "login"
Start-Electron "electron"
Use-Data "fill", $debugPort
Set-Content "$userData\data\made-up.txt" "kept"
# Closing the question means later, as in the button.
foreach ($title in "Update ready", "OpenInventory") {
    Wait-Window $title 180
    Close-App
}
Wait-Until "the new version is installed" 180 { (Get-Entries | Where-Object DisplayVersion -EQ $Version) }
Wait-Until "the installer has ended" 60 { -not (Get-Process -Name "OpenInventory-*" -ErrorAction SilentlyContinue) }
Check-Installed $Version $false
Check ((Get-Item $app).VersionInfo.ProductVersion -eq $Version) "the program knows its version"
Check ((Get-Apps).Count -eq 0) "it does not open after the user has closed it"
Check ((Get-Content "$userData\data\made-up.txt") -eq "kept") "the user's data is still there"

Write-Host "--- The new app starts from the old shortcut"
Start-Process $startMenu
Check-Data "started"
$first = (Get-Apps).Id

Write-Host "--- An update with Restart now, while the app is still ending"
$update = Start-Process $installer -ArgumentList "--updated", "--force-run" -PassThru
Start-Sleep 5
Check (-not $update.HasExited) "the installer waits for the app"
Check ((Get-Apps).Id -eq $first) "and does not end it"
Close-App
Wait-Until "the installer is done" 120 { $update.HasExited }
Check ($update.ExitCode -eq 0) "it ends with 0"
Check-Data "updated"
Check ((Get-Apps).Id -ne $first) "as another process"
Check-Installed $Version $false

Write-Host "--- An installer that somebody opens by hand closes the app"
Install $installer "/S"
Check ((Get-Apps).Count -eq 0) "the app was closed"
Check-Installed $Version $false

Write-Host "--- An Electron version can take over again, and Restart now in it opens the new one"
Install $Old "/S"
Check-Installed $oldVersion $true
Start-Electron "electron-again"
Wait-Window "Update ready" 180
Check ((New-Object -ComObject WScript.Shell).AppActivate("Update ready")) "the question has the keyboard"
Add-Type -AssemblyName System.Windows.Forms
[System.Windows.Forms.SendKeys]::SendWait("{ENTER}")
Wait-Until "the new version is installed" 180 { (Get-Entries | Where-Object DisplayVersion -EQ $Version) }
Check-Data "restarted"
Check-Installed $Version $false
Stop-Process $feed
Close-App
Wait-Until "it ends" 30 { (Get-Apps).Count -eq 0 }

Write-Host "--- Removing it leaves the user's data"
Start-Process "$folder\Uninstall OpenInventory.exe" -ArgumentList "/S"
Wait-Until "Windows does not list it any more" 60 { (Get-Entries).Count -eq 0 }
foreach ($path in $folder, $startMenu, $desktop, $cache, "HKCU:\Software\$id") {
    Wait-Until "$path is gone" 30 { -not (Test-Path $path) }
}
Check ((Get-Content "$userData\data\made-up.txt") -eq "kept") "the user's data is still there"
