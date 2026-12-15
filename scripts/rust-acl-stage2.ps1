# SPDX-License-Identifier: MIT OR Apache-2.0
<#
.SYNOPSIS
  Board 429 stage 2 (docs/RUST-ACL-STAGE2.md), one script: give every runner account its own CARGO_HOME, then
  close C:\rust so that only SYSTEM, Administrators and cires can write it.
  DRY RUN BY DEFAULT: without -Apply it only reads and prints. A lane never passes -Apply.
.DESCRIPTION
  -Apply (elevated pwsh), in this order, stopping at the first failure:
    1. every runner service (read from HKLM, not from a list) whose .env has no CARGO_HOME outside C:\rust gets one
       beside its runner directory; a running service is restarted, a stopped one stays stopped;
    2. the AntSpawn accounts get a per-user CARGO_HOME (takes effect when their task next starts);
    3. the current ACLs of C:\rust are saved to an admin-only folder; files owned by a runner or spawn account
       (an owner can re-grant itself access) are given to Administrators;
    4. C:\rust is tightened (explicit grants are added BEFORE inheritance is removed, so nobody loses access between);
    5. controls: no path under C:\rust still names Authenticated Users or Everyone, and a temporary local account
       (deleted again) can write its own folder and run rustc but cannot write into C:\rust.
  -Undo -Apply puts the C:\rust ACL back. -Undo -Runners -Apply also undoes steps 1 and 2.
#>
[CmdletBinding()]
param(
  [switch]$Apply,
  [switch]$Undo,
  [switch]$Runners
)
$ErrorActionPreference = 'Stop'

$Root       = 'C:\rust'
$Keep       = 'C:\ProgramData\rust-acl'          # ACL backups; SYSTEM and Administrators only
$SpawnHomes = 'C:\cargo-homes'
$Spawn      = 'antspawn-run', 'ghr-spawn1', 'ghr-spawn2'
$Cires      = "$env:COMPUTERNAME\cires"
$Sys        = '*S-1-5-18'
$Admins     = '*S-1-5-32-544'
$Users      = '*S-1-5-32-545'
$Bak        = '.bak-board429'

function Say([string]$s) { Write-Host ($(if ($Apply) { 'RUN   ' } else { 'WOULD ' }) + $s) }
function Native([string]$what) { if ($LASTEXITCODE -ne 0) { throw "$what failed (exit $LASTEXITCODE)" } }

function Get-Runners {
  foreach ($k in Get-ChildItem 'HKLM:\SYSTEM\CurrentControlSet\Services') {
    $p = Get-ItemProperty $k.PSPath -ErrorAction SilentlyContinue
    if ($p.ImagePath -notlike '*RunnerService.exe*') { continue }
    $dir = Split-Path (Split-Path $p.ImagePath.Trim().Trim('"'))
    [pscustomobject]@{
      Name = $k.PSChildName; Account = ($p.ObjectName -replace '^.*\\', ''); Dir = $dir
      EnvFile = "$dir\.env"; CargoHome = (Join-Path (Split-Path $dir) 'cargo-home')
    }
  }
}

# The CARGO_HOME a runner's .env names: '' when none, $null when the file cannot be read from this account.
function Get-EnvCargoHome([string]$file) {
  try { $lines = @(Get-Content -LiteralPath $file -ErrorAction Stop) }
  catch [System.Management.Automation.ItemNotFoundException] { return '' }
  catch { return $null }
  $hit = @($lines | Where-Object { $_ -match '^\s*CARGO_HOME\s*=' })
  if (-not $hit) { return '' }
  return ($hit[-1] -split '=', 2)[1].Trim()
}
function Test-Private([string]$dir) { [bool]$dir -and $dir -ne $Root -and $dir -notlike "$Root\*" }

# Rewrites .env with exactly one CARGO_HOME line (appending could join it to a last line with no newline).
function Set-EnvCargoHome([string]$file, [string]$value) {
  $lines = @()
  if (Test-Path -LiteralPath $file) { $lines = @(Get-Content -LiteralPath $file | Where-Object { $_ -notmatch '^\s*CARGO_HOME\s*=' }) }
  Set-Content -LiteralPath $file -Value ($lines + "CARGO_HOME=$value") -Encoding Ascii
}

function New-PrivateDir([string]$dir, [string]$account) {
  New-Item -ItemType Directory -Force -Path $dir | Out-Null
  icacls $dir /inheritance:r /grant:r "${Sys}:(OI)(CI)F" "${Admins}:(OI)(CI)F" "$env:COMPUTERNAME\${account}:(OI)(CI)M" | Out-Null
  Native "icacls $dir"
}

# Runs $sb with the registry path of one account's Environment key, loading its hive if it is not loaded.
function Invoke-UserEnv([string]$account, [scriptblock]$sb) {
  $sid = (Get-LocalUser -Name $account).SID.Value
  $loaded = $false
  if (-not (Test-Path "Registry::HKEY_USERS\$sid")) {
    $profileDir = (Get-ItemProperty "HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\ProfileList\$sid" -ErrorAction SilentlyContinue).ProfileImagePath
    if (-not $profileDir) { throw "$account has no profile yet: start its task once, then run this again" }
    reg load "HKU\$sid" "$profileDir\NTUSER.DAT" | Out-Null
    Native "reg load for $account"
    $loaded = $true
  }
  try { & $sb "HKU\$sid\Environment" }
  finally {
    if ($loaded) { [GC]::Collect(); [GC]::WaitForPendingFinalizers(); reg unload "HKU\$sid" | Out-Null }
  }
}

# Stopping a runner service kills its job: refuse while one of these runners has a worker process.
function Assert-NoJob($svcs) {
  foreach ($w in @(Get-Process Runner.Worker -ErrorAction SilentlyContinue)) {
    foreach ($s in $svcs) {
      if (-not $w.Path -or $w.Path -like "$($s.Dir)\*") {
        throw "a job is running (Runner.Worker pid $($w.Id) $($w.Path)); run this again when it has finished"
      }
    }
  }
}

if ($Apply) {
  $me = [Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()
  if (-not $me.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) { throw '-Apply needs an ELEVATED PowerShell' }
} else { Write-Host 'DRY RUN: nothing is changed (add -Apply, elevated, to run it)' }

$restoreLine = "icacls $Root /inheritance:e; icacls $Root /remove:g `"$Sys`" `"$Admins`" `"$Users`" `"$Cires`""

if ($Undo) {
  Say $restoreLine
  if ($Apply) {
    icacls $Root /inheritance:e | Out-Null; Native 'icacls /inheritance:e'
    icacls $Root /remove:g $Sys $Admins $Users $Cires | Out-Null; Native 'icacls /remove:g'
    icacls $Root
  }
  if ($Runners) {
    $svcs = @(Get-Runners)
    if ($Apply) { Assert-NoJob $svcs }
    foreach ($s in $svcs) {
      $old = "$($s.EnvFile)$Bak"
      if (-not (Test-Path -LiteralPath $old -ErrorAction SilentlyContinue)) { continue }
      Say "restore $($s.EnvFile) from $old and restart $($s.Name)"
      if (-not $Apply) { continue }
      $was = (Get-Service $s.Name).Status
      if ($was -eq 'Running') { Stop-Service $s.Name -Force }
      Move-Item -LiteralPath $old -Destination $s.EnvFile -Force
      if ($was -eq 'Running') { Start-Service $s.Name }
    }
    foreach ($a in $Spawn) {
      Say "remove the per-user CARGO_HOME of $a"
      if (-not $Apply) { continue }
      Invoke-UserEnv $a {
        param($key)
        reg query $key /v CARGO_HOME 2>$null | Out-Null
        if ($LASTEXITCODE -eq 0) { reg delete $key /v CARGO_HOME /f | Out-Null; Native "reg delete $key" }
      }
    }
  }
  return
}

# --- 1. runner accounts ------------------------------------------------------------------------------------------
$svcs = @(Get-Runners)
if (-not $svcs) { throw 'no runner service found in the registry: refusing to go on' }
Write-Host "runner services: $($svcs.Count)"
$todo = @()
foreach ($s in $svcs) {
  $have = Get-EnvCargoHome $s.EnvFile
  if ($null -eq $have) {
    if ($Apply) { throw "cannot read $($s.EnvFile) even elevated" }
    Write-Host "  $($s.Account): .env not readable from this account; decided at -Apply (sets $($s.CargoHome) if it has none)"
  } elseif (Test-Private $have) {
    Write-Host "  $($s.Account): already CARGO_HOME=$have"
  } else {
    Write-Host "  $($s.Account): needs CARGO_HOME=$($s.CargoHome)"
    $todo += $s
  }
}
if ($Apply) { Assert-NoJob $todo }
foreach ($s in $todo) {
  Say "$($s.Name): stop if running, back up .env, set CARGO_HOME=$($s.CargoHome), create it, start again if it was running"
  if (-not $Apply) { continue }
  $was = (Get-Service $s.Name).Status
  if ($was -eq 'Running') { Stop-Service $s.Name -Force }
  if ((Test-Path -LiteralPath $s.EnvFile) -and -not (Test-Path -LiteralPath "$($s.EnvFile)$Bak")) {
    Copy-Item -LiteralPath $s.EnvFile -Destination "$($s.EnvFile)$Bak"
  }
  New-PrivateDir $s.CargoHome $s.Account
  Set-EnvCargoHome $s.EnvFile $s.CargoHome
  if ($was -eq 'Running') { Start-Service $s.Name }
  Write-Host "  $($s.Name): $((Get-Service $s.Name).Status)"
}

# --- 2. AntSpawn accounts ----------------------------------------------------------------------------------------
foreach ($a in $Spawn) {
  $dir = "$SpawnHomes\$a"
  Say "$a : create $dir and set the per-user variable CARGO_HOME=$dir"
  if (-not $Apply) { continue }
  New-PrivateDir $dir $a
  Invoke-UserEnv $a { param($key) reg add $key /v CARGO_HOME /t REG_SZ /d $dir /f | Out-Null; Native "reg add $key" }
}

# Gate: the ACL is not touched while any runner still writes under C:\rust.
if ($Apply) {
  foreach ($s in $svcs) {
    if (-not (Test-Private (Get-EnvCargoHome $s.EnvFile))) { throw "gate: $($s.Account) has no private CARGO_HOME; C:\rust is unchanged" }
  }
}

# --- 3. backup and ownership -------------------------------------------------------------------------------------
$backup = "$Keep\rust-acl-$(Get-Date -Format yyyyMMdd-HHmmss).txt"
Say "create $Keep (SYSTEM and Administrators only) and: icacls $Root /save $backup /t /c   (over a million files: several minutes; keep the file)"
if ($Apply) {
  New-Item -ItemType Directory -Force -Path $Keep | Out-Null
  icacls $Keep /inheritance:r /grant:r "${Sys}:(OI)(CI)F" "${Admins}:(OI)(CI)F" | Out-Null; Native "icacls $Keep"
  icacls $Root /save $backup /t /c | Select-Object -Last 1; Native 'icacls /save'
  if (-not (Test-Path -LiteralPath $backup) -or (Get-Item -LiteralPath $backup).Length -eq 0) { throw "no backup at $backup : not tightening" }
}
Say "look for files under $Root owned by a runner or spawn account; if any, give the tree to Administrators"
if ($Apply) {
  $list = "$Keep\owners.txt"
  cmd /c "dir /q /s /a $Root > $list"; Native 'dir /q'
  if (Select-String -LiteralPath $list -Pattern "$env:COMPUTERNAME\\(ghr-|gh-runner|antspawn)" -List) {
    icacls $Root /setowner $Admins /t /c | Select-Object -Last 1; Native 'icacls /setowner'
  } else { Write-Host '  none' }
}

# --- 4. tighten --------------------------------------------------------------------------------------------------
Say "icacls $Root /grant:r SYSTEM:F Administrators:F $Cires`:M Users:RX ; then icacls $Root /inheritance:r"
Write-Host "RESTORE LINE: $restoreLine"
if ($Apply) {
  icacls $Root /grant:r "${Sys}:(OI)(CI)F" "${Admins}:(OI)(CI)F" "${Cires}:(OI)(CI)M" "${Users}:(OI)(CI)RX" | Out-Null; Native 'icacls /grant:r'
  icacls $Root /inheritance:r | Out-Null; Native 'icacls /inheritance:r'
  icacls $Root
}

# --- 5. controls -------------------------------------------------------------------------------------------------
Say "check: no path under $Root names Authenticated Users or Everyone"
if ($Apply) {
  foreach ($sid in '*S-1-5-11', '*S-1-1-0') {
    $out = @(icacls $Root /findsid $sid /t /c)
    Native "icacls /findsid $sid"
    $found = @($out | Where-Object { $_ -match '^SID Found:' })
    if ($found) { $found | Select-Object -First 20; throw "$($found.Count) paths still grant $sid (their own entry). Restore with: $restoreLine" }
  }
}
Say 'deny control: a temporary local account writes its own folder and runs rustc, and is refused in C:\rust'
if ($Apply) {
  $name = 'aclprobe' + (Get-Random -Maximum 99999)
  $pw = ConvertTo-SecureString ('Aa1!' + [guid]::NewGuid().ToString('N')) -AsPlainText -Force
  $own = "C:\ProgramData\$name"
  New-LocalUser -Name $name -Password $pw -Description 'temporary, board 429 deny control' | Out-Null
  try {
    # New-LocalUser adds no group; the account is in Users through Authenticated Users.
    New-PrivateDir $own $name
    $cred = [pscredential]::new("$env:COMPUTERNAME\$name", $pw)
    $run = { param($line) (Start-Process cmd.exe -ArgumentList "/c $line" -Credential $cred -WorkingDirectory $own -WindowStyle Hidden -Wait -PassThru).ExitCode }
    $null = & $run "echo x> $own\ok.txt"
    if (-not (Test-Path -LiteralPath "$own\ok.txt")) { throw 'positive control failed: the probe account cannot write its own folder, so a refusal would prove nothing' }
    foreach ($t in "$Root\$name.txt", "$Root\.cargo\$name.txt", "$Root\.rustup\$name.txt") {
      $null = & $run "echo x> $t"
      if (Test-Path -LiteralPath $t) { Remove-Item -LiteralPath $t -Force; throw "DENY CONTROL FAILED: the probe account wrote $t. Restore with: $restoreLine" }
      Write-Host "  refused: $t"
    }
    $code = & $run "set RUSTUP_HOME=$Root\.rustup&& $Root\.cargo\bin\rustc.exe --version > $own\rustc.txt"
    if ($code -ne 0) { throw "the probe account cannot run rustc (exit $code): runners would fail. Restore with: $restoreLine" }
    Write-Host "  runs: $(Get-Content -LiteralPath "$own\rustc.txt")"
  } finally {
    Remove-LocalUser -Name $name
    Remove-Item -LiteralPath $own -Recurse -Force -ErrorAction SilentlyContinue
  }
  Write-Host "DONE. Backup: $backup"
  Write-Host "Restore: $restoreLine   (or this script with -Undo -Apply; last resort: icacls C:\ /restore $backup)"
  Write-Host 'Now as cires: rustup show and one cargo build must work; then dispatch one cargo job per Rust runner.'
}
