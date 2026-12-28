$ErrorActionPreference = "Stop"

$exe = Join-Path $PSScriptRoot "target\release\litebrowser-rs.exe"
if (-not (Test-Path $exe)) {
    throw "Executable not found at $exe. Build first with .\build.ps1"
}

$appId = "LiteBrowserRS"
$progId = "LiteBrowserRSHTML"
$regClient = "HKCU:\Software\Clients\StartMenuInternet\$appId"
$regCap = "$regClient\Capabilities"
$regProg = "HKCU:\Software\Classes\$progId"

# 1. StartMenuInternet client registration
New-Item -Path "$regClient\DefaultIcon" -Force | Out-Null
New-Item -Path "$regClient\shell\open\command" -Force | Out-Null
New-Item -Path "$regCap\URLAssociations" -Force | Out-Null
New-Item -Path "$regCap\FileAssociations" -Force | Out-Null
New-Item -Path "$regCap\Startmenu" -Force | Out-Null

Set-ItemProperty -Path $regClient -Name "(Default)" -Value "LiteBrowser RS"
Set-ItemProperty -Path "$regClient\DefaultIcon" -Name "(Default)" -Value "$exe,0"
Set-ItemProperty -Path "$regClient\shell\open\command" -Name "(Default)" -Value "`"$exe`" `"%1`""

Set-ItemProperty -Path $regCap -Name "ApplicationName" -Value "LiteBrowser RS"
Set-ItemProperty -Path $regCap -Name "ApplicationDescription" -Value "Ultra-low-RAM native Rust + WebView2 browser with built-in adblock-rust"
Set-ItemProperty -Path $regCap -Name "ApplicationIcon" -Value "$exe,0"
Set-ItemProperty -Path "$regCap\Startmenu" -Name "StartMenuInternet" -Value $appId

Set-ItemProperty -Path "$regCap\URLAssociations" -Name "http" -Value $progId
Set-ItemProperty -Path "$regCap\URLAssociations" -Name "https" -Value $progId

foreach ($ext in @(".htm", ".html", ".shtml", ".xhtml", ".webp", ".svg", ".pdf")) {
    Set-ItemProperty -Path "$regCap\FileAssociations" -Name $ext -Value $progId
}

# 2. ProgID handler
New-Item -Path "$regProg\DefaultIcon" -Force | Out-Null
New-Item -Path "$regProg\shell\open\command" -Force | Out-Null
Set-ItemProperty -Path $regProg -Name "(Default)" -Value "LiteBrowser RS HTML Document"
Set-ItemProperty -Path "$regProg\DefaultIcon" -Name "(Default)" -Value "$exe,0"
Set-ItemProperty -Path "$regProg\shell\open\command" -Name "(Default)" -Value "`"$exe`" `"%1`""

# 3. RegisteredApplications entry (makes it show up in Windows Settings -> Default apps)
New-Item -Path "HKCU:\Software\RegisteredApplications" -Force | Out-Null
Set-ItemProperty -Path "HKCU:\Software\RegisteredApplications" -Name $appId -Value "Software\Clients\StartMenuInternet\$appId\Capabilities"

Write-Host "Registered LiteBrowser RS as an available Windows default browser!" -ForegroundColor Green
Write-Host "Opening Windows Default Apps settings..." -ForegroundColor Cyan
Start-Process "ms-settings:defaultapps"
