<#
.SYNOPSIS
  Renders the website's app screenshots off-screen, in light and dark.

.DESCRIPTION
  Every picture comes from `Spectrum.exe --render`: the windows' own drawing code paints into an off-screen
  bitmap and is saved as PNG. No window opens, nothing takes focus or draws on the screen, and a running
  Spectrum is left alone. The data is the fixed showcase state (src/showcase.rs), so the output is the same
  on any machine and at any display scale.

  Per theme <t>, into site\src\shots:
    <surface>-<t>.png   2x client area, for main, gamut and hdr (the site draws the title strip in CSS)
    traymenu-<t>.png    the tray menu replica at 1x, like the real menu at 100%
  plus site\src\data\layout.json (main window callouts, HDR crop rows, gamut plot).
  The Store screenshots are separate: `cd site; npm run store-shots`.

.PARAMETER Theme    light, dark or both.
.PARAMETER Out      Output folder (relative to the repo root).
.PARAMETER Exe      Path to Spectrum.exe (default: target\release\Spectrum.exe).
#>
[CmdletBinding()]
param(
    [ValidateSet('light', 'dark', 'both')][string]$Theme = 'both',
    [string]$Out = 'site\src\shots',
    [string]$Exe = 'target\release\Spectrum.exe',
    [string]$Layout = 'site\src\data\layout.json'
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
function Resolve-Repo([string]$p) { if ([System.IO.Path]::IsPathRooted($p)) { $p } else { Join-Path $root $p } }
$Exe = Resolve-Repo $Exe
$Out = Resolve-Repo $Out
$Layout = Resolve-Repo $Layout
if (-not (Test-Path $Exe)) { throw "Spectrum.exe not found at $Exe (run cargo build --release)" }
New-Item -ItemType Directory -Force -Path $Out | Out-Null

# The exe is GUI-subsystem: wait for it, check the exit code and the file it should have written.
function Render([string[]]$Arguments, [string]$Path) {
    if (Test-Path $Path) { Remove-Item $Path -Force }
    $p = Start-Process -FilePath $Exe -ArgumentList ($Arguments + @('--out', "`"$Path`"")) -Wait -PassThru -WindowStyle Hidden
    if ($p.ExitCode -ne 0 -or -not (Test-Path $Path)) { throw "Spectrum.exe $($Arguments -join ' ') failed (exit $($p.ExitCode))" }
    Write-Host "  $Path"
}

$themes = if ($Theme -eq 'both') { @('light', 'dark') } else { @($Theme) }
foreach ($t in $themes) {
    Write-Host "== $t"
    foreach ($s in 'main', 'gamut', 'hdr') {
        Render @('--render', $s, '--theme', $t, '--scale', '2') (Join-Path $Out "$s-$t.png")
    }
    Render @('--render', 'traymenu', '--theme', $t, '--scale', '1') (Join-Path $Out "traymenu-$t.png")
}
Render @('--render', 'layout') $Layout
Write-Host "done: $Out (run 'cd site; npm run images' or 'npm run build' next)"
