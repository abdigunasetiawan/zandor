<# : bagian batch (cmd melihat baris ini sebagai label; PowerShell sebagai awal komentar)
@echo off
rem ============================================================================================
rem  dev.cmd - SATU-SATUNYA skrip development Zandor GPUI (batch + PowerShell dalam satu berkas).
rem    dev.cmd               mode jeda: build otomatis saat file disimpan, restart setelah Enter
rem    dev.cmd -Auto         restart otomatis tiap build sukses
rem    dev.cmd -NoMonitor    tanpa jendela monitor CPU/RAM
rem    dev.cmd -Monitor      hanya monitor CPU/RAM (tanpa build)
rem    dev.cmd -DebounceMs 2000
rem  Hentikan dengan Ctrl+C; jendela monitor ikut ditutup.
rem  Hanya mengelola Zandor Dev (target\run\zandor-gpui.exe di repo ini), tidak pernah Zandor terpasang.
rem ============================================================================================
title Zandor Dev
set "ZANDOR_DEV_SELF=%~f0"
powershell -NoProfile -ExecutionPolicy Bypass -Command "& ([scriptblock]::Create([IO.File]::ReadAllText($env:ZANDOR_DEV_SELF))) %*"
exit /b %errorlevel%
: akhir bagian batch, mulai PowerShell #>

param(
  [switch]$Auto,
  [switch]$NoMonitor,
  [switch]$Monitor,
  [switch]$IncludeBuild,
  [int]$DebounceMs = 1500,
  [double]$IntervalSec = 1,
  [string[]]$Name = @('zandor-gpui')
)

$self = $env:ZANDOR_DEV_SELF
$root = Split-Path -Parent $self
$app = Join-Path $root 'apps\desktop-gpui'
$built = Join-Path $app 'target\debug\zandor-gpui.exe'
$runDir = Join-Path $app 'target\run'
$exe = Join-Path $runDir 'zandor-gpui.exe'
$procName = 'zandor-gpui'

# --------------------------------------------------------------------------------------------
# Mode monitor: pantau CPU & RAM Zandor Dev + semua proses anaknya (sidecar, shell, node, ...).
# CPU% = persen dari total kapasitas semua core (100% = seluruh CPU penuh), sama seperti Task Manager.
# --------------------------------------------------------------------------------------------
function Start-Monitor {
  $Host.UI.RawUI.WindowTitle = 'Zandor Dev - monitor'
  $ErrorActionPreference = 'SilentlyContinue'
  $cores = [Environment]::ProcessorCount
  $prev = @{}   # pid -> TotalProcessorTime (ms) sampel sebelumnya
  $prevAt = Get-Date

  function Get-Tree {
    $all = Get-CimInstance Win32_Process -Property ProcessId, ParentProcessId, Name
    $byParent = @{}
    foreach ($p in $all) {
      $k = [int]$p.ParentProcessId
      if (-not $byParent.ContainsKey($k)) { $byParent[$k] = New-Object System.Collections.ArrayList }
      [void]$byParent[$k].Add($p)
    }
    $rootNames = @($Name | ForEach-Object { "$_.exe".ToLower() })
    if ($IncludeBuild) { $rootNames += @('cargo.exe', 'rustc.exe') }
    $roots = $all | Where-Object { $rootNames -contains $_.Name.ToLower() }

    $result = New-Object System.Collections.ArrayList
    $seen = @{}
    $stack = New-Object System.Collections.Stack
    foreach ($r in $roots) { $stack.Push(@($r, 0)) }
    while ($stack.Count -gt 0) {
      $item = $stack.Pop(); $p = $item[0]; $depth = $item[1]
      $id = [int]$p.ProcessId
      if ($seen.ContainsKey($id)) { continue }
      $seen[$id] = $true
      [void]$result.Add([pscustomobject]@{ Id = $id; Name = $p.Name; Depth = $depth })
      if ($byParent.ContainsKey($id)) {
        foreach ($c in $byParent[$id]) { $stack.Push(@($c, ($depth + 1))) }
      }
    }
    $result
  }

  [Console]::CursorVisible = $false
  try {
    while ($true) {
      $now = Get-Date
      $elapsedMs = [math]::Max(1, ($now - $prevAt).TotalMilliseconds)
      $tree = Get-Tree
      $rows = @(); $cur = @{}
      $sumCpu = 0.0; $sumWs = 0; $sumPriv = 0

      foreach ($t in $tree) {
        $gp = Get-Process -Id $t.Id
        if (-not $gp) { continue }
        $cpuMs = $gp.TotalProcessorTime.TotalMilliseconds
        $cur[$t.Id] = $cpuMs
        $cpu = if ($prev.ContainsKey($t.Id)) { ($cpuMs - $prev[$t.Id]) / $elapsedMs / $cores * 100 } else { 0 }
        if ($cpu -lt 0) { $cpu = 0 }
        $ws = $gp.WorkingSet64; $priv = $gp.PrivateMemorySize64
        $sumCpu += $cpu; $sumWs += $ws; $sumPriv += $priv
        $rows += [pscustomobject]@{
          PID       = $t.Id
          Proses    = ('. ' * $t.Depth) + $t.Name
          'CPU %'   = '{0,6:N1}' -f $cpu
          'RAM MB'  = '{0,8:N0}' -f ($ws / 1MB)
          'Privat MB' = '{0,8:N0}' -f ($priv / 1MB)
          Thread    = $gp.Threads.Count
        }
      }
      $prev = $cur; $prevAt = $now

      $os = Get-CimInstance Win32_OperatingSystem -Property TotalVisibleMemorySize, FreePhysicalMemory
      $totalMb = $os.TotalVisibleMemorySize / 1KB
      $usedMb = ($os.TotalVisibleMemorySize - $os.FreePhysicalMemory) / 1KB

      $out = New-Object System.Text.StringBuilder
      [void]$out.AppendLine(("Zandor monitor  {0}  (interval {1}s, {2} core)  Ctrl+C untuk berhenti" -f $now.ToString('HH:mm:ss'), $IntervalSec, $cores))
      [void]$out.AppendLine(("Sistem: RAM terpakai {0:N0} / {1:N0} MB" -f $usedMb, $totalMb))
      [void]$out.AppendLine('')
      if ($rows.Count -eq 0) {
        [void]$out.AppendLine("Zandor tidak berjalan (mencari: $($Name -join ', ')). Menunggu...")
      } else {
        [void]$out.Append(($rows | Format-Table -AutoSize | Out-String -Width 200))
        [void]$out.AppendLine(("TOTAL {0} proses   CPU {1:N1}%   RAM {2:N0} MB   Privat {3:N0} MB" -f $rows.Count, $sumCpu, ($sumWs / 1MB), ($sumPriv / 1MB)))
      }
      Clear-Host
      Write-Host $out.ToString()
      Start-Sleep -Milliseconds ([int]($IntervalSec * 1000))
    }
  } finally {
    [Console]::CursorVisible = $true
  }
}

if ($Monitor) { Start-Monitor; return }

# --------------------------------------------------------------------------------------------
# Mode watch: rebuild inkremental + restart Zandor Dev saat src/ atau assets/ berubah.
# Aplikasi dijalankan dari salinan di target\run\ (bukan target\debug\) karena Windows mengunci exe
# yang sedang berjalan sehingga cargo tidak bisa menimpanya.
# --------------------------------------------------------------------------------------------
$ErrorActionPreference = 'Stop'

function Write-Stamp($msg, $color) { Write-Host "[$(Get-Date -Format HH:mm:ss)] $msg" -ForegroundColor $color }

function Stop-App {
  # Hanya matikan Zandor Dev di dalam repo ini; JANGAN pernah menyentuh Zandor produksi yang terpasang.
  $running = @(Get-Process -Name $procName -ErrorAction SilentlyContinue | Where-Object {
    try { $_.Path -like "$root*" } catch { $false }
  })
  if ($running.Count -eq 0) { return }
  foreach ($p in $running) {
    $where = try { $p.Path } catch { '?' }
    Write-Stamp "Zandor Dev masih berjalan (PID $($p.Id), $where). Mematikan..." Yellow
  }
  $running | Stop-Process -Force -ErrorAction SilentlyContinue
  $deadline = (Get-Date).AddSeconds(10)
  while ((Get-Process -Name $procName -ErrorAction SilentlyContinue | Where-Object {
    try { $_.Path -like "$root*" } catch { $false }
  }) -and (Get-Date) -lt $deadline) {
    Start-Sleep -Milliseconds 200
  }
  if (Get-Process -Name $procName -ErrorAction SilentlyContinue | Where-Object {
    try { $_.Path -like "$root*" } catch { $false }
  }) {
    throw "Zandor Dev tidak bisa dimatikan. Tutup manual lalu jalankan ulang skrip ini."
  }
  Write-Stamp 'Zandor Dev lama sudah mati.' DarkGray
}

function Test-CargoLinkerConfigured {
  # Pastikan tidak menyetel env linker sepihak bila sudah dikonfigurasi di .cargo/config.toml
  # (global maupun proyek), agar hash fingerprint identik dengan `cargo test` / `cargo check`.
  if ($env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER) { return $true }
  foreach ($cfg in @(
    (Join-Path $app '.cargo\config.toml'),
    (Join-Path $root '.cargo\config.toml'),
    (Join-Path $env:USERPROFILE '.cargo\config.toml')
  )) {
    if ((Test-Path $cfg) -and (Select-String -Path $cfg -Pattern '^\s*linker\s*=' -Quiet)) {
      return $true
    }
  }
  return $false
}

function Invoke-Build {
  Write-Stamp 'Membangun (incremental + lld)...' Cyan
  Push-Location $app
  $env:CARGO_INCREMENTAL = '1'
  if (-not (Test-CargoLinkerConfigured)) {
    $sysroot = (rustc --print sysroot 2>$null | Out-String).Trim()
    if ($sysroot) {
      $lld = Join-Path $sysroot 'lib\rustlib\x86_64-pc-windows-msvc\bin\rust-lld.exe'
      if (Test-Path $lld) {
        $env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER = $lld
        Write-Stamp 'Tips: pasang linker rust-lld di %USERPROFILE%\.cargo\config.toml agar cargo test tidak rebuild ulang dependensi.' DarkYellow
      }
    }
  }
  $exit = 1
  $prevEap = $ErrorActionPreference
  try {
    $ErrorActionPreference = 'Continue'
    $lines = [System.Collections.Generic.List[string]]::new()
    & cargo build --offline 2>&1 | ForEach-Object {
      $line = if ($_ -is [System.Management.Automation.ErrorRecord]) { $_.Exception.Message } else { $_.ToString() }
      Write-Host $line
      $lines.Add($line)
    }
    $exit = $LASTEXITCODE
    if ($exit -ne 0) {
      $joined = $lines -join "`n"
      # Hanya bersihkan cache crate utama bila ada indikasi korupsi incremental / ICE,
      # JANGAN lakukan untuk error kompilasi biasa (mis. error[E0...]) agar tidak membuang waktu & menahan lock 2x.
      if ($joined -match 'internal compiler error|incremental compilation|corrupt|failed to load') {
        Write-Stamp 'Cache inkremental bermasalah; membersihkan cache crate utama lalu mencoba ulang...' Yellow
        & cargo clean -p zandor-gpui
        & cargo build --offline
        $exit = $LASTEXITCODE
      }
    }
  } finally {
    $ErrorActionPreference = $prevEap
    Pop-Location
  }
  if ($exit -ne 0) {
    Write-Host 'Build gagal. Perbaiki lalu simpan lagi.' -ForegroundColor Red
    return $false
  }
  return $true
}

function Start-App {
  Stop-App
  New-Item -ItemType Directory -Force $runDir | Out-Null
  Copy-Item $built $exe -Force
  $pdb = Join-Path $app 'target\debug\zandor_gpui.pdb'
  if (Test-Path $pdb) { Copy-Item $pdb $runDir -Force }
  Write-Stamp 'Menjalankan Zandor.' Green
  Start-Process -FilePath $exe -WorkingDirectory $app | Out-Null
}

function Get-Stamp {
  # Tanda perubahan: jumlah file + waktu tulis terbaru di src/, assets/, dan dev-build.txt.
  $files = @(foreach ($dir in @('src', 'assets')) {
    $path = Join-Path $app $dir
    if (Test-Path $path) { Get-ChildItem -Path $path -Recurse -File -ErrorAction SilentlyContinue }
  })
  $devBuild = Join-Path $app 'dev-build.txt'
  if (Test-Path $devBuild) { $files += Get-Item $devBuild }
  $max = ($files | Measure-Object -Property LastWriteTimeUtc -Maximum).Maximum
  "$($files.Count)|$($max.Ticks)"
}

function Test-EnterPressed {
  # Cek tombol tanpa memblokir loop; abaikan tombol selain Enter.
  try {
    while ([Console]::KeyAvailable) {
      if ([Console]::ReadKey($true).Key -eq 'Enter') { return $true }
    }
  } catch {}
  return $false
}

$monitorProc = $null
try {
  if (-not $NoMonitor) {
    $monitorProc = Start-Process powershell -PassThru -ArgumentList @(
      '-NoProfile', '-ExecutionPolicy', 'Bypass', '-Command',
      '"& ([scriptblock]::Create([IO.File]::ReadAllText($env:ZANDOR_DEV_SELF))) -Monitor -IncludeBuild"'
    )
  }
  Stop-App   # pastikan tidak ada instance lama (mis. cargo run) yang mengunci exe sebelum build pertama
  $stamp = Get-Stamp
  if (Invoke-Build) { Start-App }
  $pending = $false   # build baru siap tapi belum dijalankan (mode jeda)
  if ($Auto) {
    Write-Host 'Memantau perubahan di src/ dan assets/ (mode otomatis) ... (Ctrl+C untuk berhenti)'
  } else {
    Write-Host 'Memantau perubahan di src/ dan assets/ (mode jeda: restart hanya setelah Enter) ... (Ctrl+C untuk berhenti)'
  }
  while ($true) {
    Start-Sleep -Milliseconds 500
    if ($pending -and (Test-EnterPressed)) {
      $pending = $false
      Start-App
    }
    $now = Get-Stamp
    if ($now -ne $stamp) {
      Start-Sleep -Milliseconds $DebounceMs   # tunggu simpanan beruntun selesai
      $stamp = Get-Stamp
      $ok = Invoke-Build
      $stamp = Get-Stamp
      if (-not $ok) { continue }
      $running = [bool](Get-Process -Name $procName -ErrorAction SilentlyContinue | Where-Object {
        try { $_.Path -like "$root*" } catch { $false }
      })
      if ($Auto -or -not $running) {
        $pending = $false
        Start-App
      } else {
        $pending = $true
        while (Test-EnterPressed) {}   # buang Enter yang ditekan selama build
        Write-Stamp 'Build baru siap. Zandor tetap berjalan; tekan Enter untuk restart.' Yellow
      }
    }
  }
} finally {
  Stop-App
  if ($monitorProc -and -not $monitorProc.HasExited) { Stop-Process -Id $monitorProc.Id -Force -ErrorAction SilentlyContinue }
}
