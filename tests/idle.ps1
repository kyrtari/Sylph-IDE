param([int]$AppId, [string]$OutputFile)
$ErrorActionPreference = 'Stop'
$timer = [Diagnostics.Stopwatch]::StartNew()
$last = @{}
$samples = foreach ($i in 0..60) {
  $wait = 1000 * $i - $timer.ElapsedMilliseconds
  if ($wait -gt 0) { Start-Sleep -Milliseconds $wait }
  $tree = Get-CimInstance Win32_PerfRawData_PerfProc_Process -Filter "Name LIKE 'msedgewebview2%' OR Name LIKE 'sylph%'"
  # The first CIM query can take several seconds while the provider loads.
  if ($i -eq 0) { $timer.Restart() }
  $ids = @($AppId)
  do {
    $more = @($tree | Where-Object { $_.CreatingProcessID -in $ids -and $_.IDProcess -notin $ids } | Select-Object -ExpandProperty IDProcess)
    $ids += $more
  } while ($more.Count)
  $procs = @($tree | Where-Object { $_.IDProcess -in $ids })
  if ($procs.Count -lt 3) { throw "Incomplete process tree: $($procs.Count)" }
  $delta = 0
  $current = @{}
  foreach ($proc in $procs) {
    $key = [string]$proc.IDProcess
    $current[$key] = [long]$proc.PercentProcessorTime
    if ($last.ContainsKey($key)) { $delta += [Math]::Max(0L, $current[$key] - $last[$key]) }
  }
  $last = $current
  [pscustomobject]@{
    sec = $timer.Elapsed.TotalSeconds
    count = $procs.Count
    mib = ($procs | Measure-Object WorkingSetPrivate -Sum).Sum / 1MB
    cpuTicks = $delta
  }
}
$samples | Export-Csv -NoTypeInformation -LiteralPath $OutputFile
$elapsed = $samples[-1].sec - $samples[0].sec
if ($elapsed -lt 59 -or $elapsed -gt 62) { throw "Invalid sample duration: $elapsed s" }
$sorted = $samples[1..60].mib | Sort-Object
[pscustomobject]@{
  medianMiB = ($sorted[29] + $sorted[30]) / 2
  cpu = 100 * ($samples | Measure-Object cpuTicks -Sum).Sum / 1e7 / $elapsed / [Environment]::ProcessorCount
  seconds = $elapsed
  processes = $samples[-1].count
} | ConvertTo-Json
