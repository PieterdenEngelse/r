# The MSI on real Windows, silently: install to a chosen folder, upgrade to
# patch+1 (which must keep that folder), uninstall. Run by the GitHub
# workflow on its Windows runner, after build-msi.ps1 built both MSIs:
#
#   scripts\build-msi.ps1; scripts\build-msi.ps1 -Version <patch+1>
#   scripts\test-msi.ps1 -Version <v> -Up <patch+1>
#
# Needs an elevated shell, and changes the machine (it installs r and
# starts it on 127.0.0.1:3400): meant for a throwaway runner, not a PC in
# use. The wizard's pages are not tested here; silent installs skip them.
param(
    [Parameter(Mandatory)] [string] $Version,
    [Parameter(Mandatory)] [string] $Up,
    [string] $Out = 'dist\out'
)
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path -Parent $PSScriptRoot)
$folder = 'C:\r-test\'
$runKey = 'HKLM:\Software\Microsoft\Windows\CurrentVersion\Run'
$failed = 0

function Check([string] $what, [scriptblock] $test) {
    $ok = try { [bool](& $test) } catch { $false }
    if ($ok) { Write-Host "  PASS $what" } else { Write-Host "  FAIL $what"; $script:failed++ }
}
function Msi([string] $arguments) {
    $log = Join-Path $env:TEMP "r-msi-$([guid]::NewGuid()).log"
    $p = Start-Process msiexec.exe -ArgumentList "$arguments /qn /l*v `"$log`"" -Wait -PassThru
    if ($p.ExitCode -ne 0) { Get-Content $log -Tail 60 | Write-Host }
    $p.ExitCode -eq 0
}
function Serving {
    for ($k = 0; $k -lt 30; $k++) {
        try { if ((Invoke-WebRequest 'http://127.0.0.1:3400/' -UseBasicParsing -TimeoutSec 2).StatusCode -eq 200) { return $true } } catch {}
        Start-Sleep 1
    }
    $false
}
# GetValue, not Get-ItemProperty: one malformed entry of another program makes that throw.
function Products { @(Get-ChildItem 'HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall' | Where-Object { $_.GetValue('DisplayName') -ceq 'r' } | ForEach-Object { $_.GetValue('DisplayVersion') }) }

$msi = (Resolve-Path "$Out\r-$Version-x64.msi").Path
$msiUp = (Resolve-Path "$Out\r-$Up-x64.msi").Path

Write-Host "== install $Version to $folder"
Check 'installs' { Msi "/i `"$msi`" INSTALLFOLDER=$folder" }
Check 'files in the chosen folder' { (Test-Path "$folder\r-backend.exe") -and (Test-Path "$folder\web\index.html") -and (Test-Path "$folder\install.md") }
Check 'Start menu link' { Test-Path "$env:ProgramData\Microsoft\Windows\Start Menu\Programs\r-app\R.url" }
Check 'Run value starts it from there, without opening the page' { (Get-ItemProperty $runKey).r -eq "`"${folder}r-backend.exe`" serve" }
Check 'folder remembered' { (Get-ItemProperty 'HKLM:\Software\r-app\r').InstallFolder -eq $folder }
Check "folder has Program Files' rights, not C:\'s" {
    $acl = Get-Acl $folder
    $users = $acl.Access | Where-Object { $_.IdentityReference -eq 'BUILTIN\Users' }
    $acl.AreAccessRulesProtected -and $users -and -not ($users | Where-Object { $_.FileSystemRights -match 'Write|Modify|FullControl|CreateFiles' }) -and
        -not ($acl.Access | Where-Object { $_.IdentityReference -match 'Authenticated Users' })
}
Check 'started after install' { Serving }

Write-Host "== upgrade to $Up"
Check 'upgrades (running copy stopped first)' { Msi "/i `"$msiUp`"" }
Check 'kept the folder' { (Test-Path "$folder\r-backend.exe") -and -not (Test-Path 'C:\Program Files\r-app') }
Check 'one product registered, the new one' { $p = @(Products); $p.Count -eq 1 -and $p[0] -eq $Up }
Check 'serving after the upgrade' { Serving }

Write-Host '== uninstall'
Check 'uninstalls' { Msi "/x `"$msiUp`"" }
Check 'stopped' { -not (Get-Process r-backend -ErrorAction SilentlyContinue) }
Check 'files, Run value and folder record gone' { -not (Test-Path $folder) -and -not (Get-ItemProperty $runKey).r -and -not (Test-Path 'HKLM:\Software\r-app\r') }
Check 'no product registered' { @(Products).Count -eq 0 }
Check 'settings kept' { Test-Path "$env:APPDATA\r\env" }

# R's own installer puts R in C:\Program Files\R, and Windows ignores case:
# this app's default folder must not be that one.
Write-Host '== default folder'
$rBefore = @(Get-ChildItem 'C:\Program Files\R' -ErrorAction SilentlyContinue | ForEach-Object Name) -join '|'
Check 'installs without a folder given' { Msi "/i `"$msi`"" }
Check 'goes to Program Files\r-app' { Test-Path 'C:\Program Files\r-app\r-backend.exe' }
Check 'serving from there' { (Serving) -and (Get-Process r-backend).Path -eq 'C:\Program Files\r-app\r-backend.exe' }
Check 'uninstalls' { Msi "/x `"$msi`"" }
Check "its folder gone, R's own untouched" {
    -not (Test-Path 'C:\Program Files\r-app') -and
        (@(Get-ChildItem 'C:\Program Files\R' -ErrorAction SilentlyContinue | ForEach-Object Name) -join '|') -eq $rBefore
}

if ($failed) { throw "$failed check(s) failed" }
Write-Host 'all passed'
