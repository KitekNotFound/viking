<#
.SYNOPSIS
Plays one session through the launcher and summarizes where the CPU time of a frame went.

.DESCRIPTION
Starts viking-launcher.exe with the frame-time breakdown on (LARP_HITCH_MS, LARP_THIN_TRACE_MS),
waits until the launcher is closed, then reads only the new part of the launcher log and prints
the median and 90th percentile of the frame interval and of each part of it.

Play the same route for two or three minutes in each run, then close the game and the launcher.
Compare runs that differ in one thing only, for example -ThinThreads 4, 6 and 8.

.EXAMPLE
.\measure-cpu.ps1 -Launcher 'unused' -Log '<data folder>\launcher\logs\launcher.log' -Label earlier -SummaryOnly
.EXAMPLE
.\measure-cpu.ps1 -Launcher '<VIking folder>\viking-launcher.exe' -Log '<data folder>\launcher\logs\launcher.log' -Label default
.\measure-cpu.ps1 -Launcher '<VIking folder>\viking-launcher.exe' -Log '<data folder>\launcher\logs\launcher.log' -Label thin4 -ThinThreads 4
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$Launcher,
    [Parameter(Mandatory)][string]$Log,
    [string]$Label = 'run',
    # Threads that translate the title's command lists (LARP_THIN_THREADS); 0 keeps the default.
    [ValidateRange(0, 16)][int]$ThinThreads = 0,
    # Their priority (LARP_THIN_PRIORITY): demand is the default, above keeps them above normal.
    [ValidateSet('', 'demand', 'above', 'normal')][string]$ThinPriority = '',
    # Frames shorter than this are not logged; keep it under the usual frame time.
    [ValidateRange(1, 1000)][int]$HitchMs = 20,
    # Summarize the whole log as it is, without starting the launcher (an earlier session).
    [switch]$SummaryOnly
)
$ErrorActionPreference = 'Stop'

if ($SummaryOnly) { $start = 0 } elseif (Get-Process -Name 'viking-launcher', 'viking' -ErrorAction SilentlyContinue) {
    throw 'Close VIking and its launcher first: a launcher that is already open keeps its old settings.'
}
if (-not $SummaryOnly) {
$start = if (Test-Path -LiteralPath $Log) { (Get-Item -LiteralPath $Log).Length } else { 0 }

$saved = @{}
$set = @{ LARP_HITCH_MS = "$HitchMs"; LARP_THIN_TRACE_MS = "$HitchMs" }
if ($ThinThreads -gt 0) { $set.LARP_THIN_THREADS = "$ThinThreads" }
if ($ThinPriority) { $set.LARP_THIN_PRIORITY = $ThinPriority }
foreach ($name in $set.Keys) {
    $saved[$name] = [Environment]::GetEnvironmentVariable($name, 'Process')
    [Environment]::SetEnvironmentVariable($name, $set[$name], 'Process')
}
try {
    Write-Host "[$Label] Play the usual route for 2-3 minutes, then close the game and the launcher."
    Start-Process -FilePath $Launcher -Wait
} finally {
    foreach ($name in $saved.Keys) { [Environment]::SetEnvironmentVariable($name, $saved[$name], 'Process') }
}
}

$stream = [IO.File]::Open($Log, 'Open', 'Read', 'ReadWrite')
try {
    $stream.Seek($start, 'Begin') | Out-Null
    $text = (New-Object IO.StreamReader($stream)).ReadToEnd()
} finally { $stream.Dispose() }

function Get-Fields([string]$line) {
    $fields = @{}
    foreach ($m in [regex]::Matches($line, '(\w+)=([\d.]+)')) { $fields[$m.Groups[1].Value] = [double]$m.Groups[2].Value }
    $fields
}
function Get-Quantile([double[]]$values, [double]$q) {
    if ($values.Count -eq 0) { return 0 }
    $sorted = $values | Sort-Object
    $sorted[[Math]::Min($sorted.Count - 1, [int]($sorted.Count * $q))]
}

$lines = $text -split "`n"
# In-world frames only: menus and loading screens draw a few hundred times at most.
$frames = @($lines | Where-Object { $_ -match 'hitch: frame interval' } | ForEach-Object { Get-Fields $_ } |
    Where-Object { $_.draws -ge 500 })
$lists = @($lines | Where-Object { $_ -match 'deferred lists: submission time' } | ForEach-Object { Get-Fields $_ })

$report = @("VIking CPU summary: $Label (thin threads: $(if ($ThinThreads) { $ThinThreads } else { 'default' }), priority: $(if ($ThinPriority) { $ThinPriority } else { 'default' }))",
    "frames logged: $($frames.Count) ($(if ($SummaryOnly) { 'as the session logged them' } else { "only frames over $HitchMs ms are logged" }))")
foreach ($key in 'dt_ms', 'thin_wait_ms', 'prep_ms', 'pre_prep_ms', 'present_ms', 'pso_wait_ms', 'gpu_wait_ms', 'draws') {
    $values = [double[]]@($frames | ForEach-Object { $_[$key] })
    $report += '{0,-14} p50 {1,8:N1}   p90 {2,8:N1}' -f $key, (Get-Quantile $values 0.5), (Get-Quantile $values 0.9)
}
if ($frames.Count) {
    $fps = 1000 / (Get-Quantile ([double[]]@($frames | ForEach-Object { $_.dt_ms })) 0.5)
    $report += 'median FPS     {0:N1}' -f $fps
}
if ($lists.Count) { $report += 'waiting for list translation (inline: done on the game thread; sleep: waited for the workers):' }
foreach ($key in @(if ($lists.Count) { 'inline_us', 'sleep_us', 'closed_us', 'other_us' })) {
    $values = [double[]]@($lists | ForEach-Object { $_[$key] / 1000 })
    $report += '  {0,-12} p50 {1,8:N1} ms' -f $key, (Get-Quantile $values 0.5)
}
$out = Join-Path (Split-Path -Parent $Log) 'measure-cpu.txt'
Add-Content -LiteralPath $out -Value ($report + '')
$report
Write-Host "Saved to $out"
