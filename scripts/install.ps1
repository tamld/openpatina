# Installs recall on Windows from a release on GitHub. Refuses a file whose checksum is wrong.
#
#   irm https://raw.githubusercontent.com/tamld/agent-recall/main/scripts/install.ps1 | iex
#
# $env:RECALL_VERSION      for example v0.2.1 [default: the latest]
# $env:RECALL_INSTALL_DIR  [default: %LOCALAPPDATA%\Programs\agent-recall]
# $env:RECALL_URL          address of a folder with the files of the release, for a mirror or a test
$ErrorActionPreference = "Stop"
$repo = "tamld/agent-recall"
# Not RuntimeInformation::OSArchitecture: Windows PowerShell 5.1 on ARM64 answers X64 there.
$machine = [Environment]::GetEnvironmentVariable("PROCESSOR_ARCHITECTURE", "Machine")
$arch = switch ($machine) {
    "AMD64" { "amd64" }
    "ARM64" { "arm64" }
    default { throw "no ready-made file for $machine" }
}
$version = $env:RECALL_VERSION
if (-not $version) { $version = (Invoke-RestMethod "https://api.github.com/repos/$repo/releases/latest").tag_name }
if ($version -notmatch '^v\d') { throw "cannot find the latest version; set RECALL_VERSION=vX.Y.Z" }
$file = "agent-recall_$($version.TrimStart('v'))_windows_$arch.zip"
$from = if ($env:RECALL_URL) { $env:RECALL_URL } else { "https://github.com/$repo/releases/download/$version" }
$to = if ($env:RECALL_INSTALL_DIR) { $env:RECALL_INSTALL_DIR } else { Join-Path $env:LOCALAPPDATA "Programs\agent-recall" }

$dir = Join-Path ([System.IO.Path]::GetTempPath()) ("recall-" + [guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory $dir | Out-Null
try {
    Invoke-WebRequest "$from/$file" -OutFile "$dir\$file" -UseBasicParsing
    Invoke-WebRequest "$from/checksums.txt" -OutFile "$dir\checksums.txt" -UseBasicParsing
    $line = Get-Content "$dir\checksums.txt" | Where-Object { ($_ -split '\s+')[1] -eq $file } | Select-Object -First 1
    if (-not $line) { throw "$file is not in checksums.txt; nothing installed" }
    if ((Get-FileHash "$dir\$file" -Algorithm SHA256).Hash -ne ($line -split '\s+')[0]) { throw "wrong checksum for $file; nothing installed" }
    Expand-Archive "$dir\$file" $dir
    New-Item -ItemType Directory $to -Force | Out-Null
    # Windows does not replace a running program, but it lets it be renamed.
    if (Test-Path "$to\recall.exe") {
        Remove-Item "$to\recall.old.exe" -ErrorAction SilentlyContinue
        Rename-Item "$to\recall.exe" "recall.old.exe"
    }
    Copy-Item "$dir\recall.exe" "$to\recall.exe"
    $path = [Environment]::GetEnvironmentVariable("Path", "User")
    if (($path -split ';') -notcontains $to) {
        [Environment]::SetEnvironmentVariable("Path", "$to;$path", "User")
        $env:Path = "$to;$env:Path"
        Write-Host "added $to to your Path"
    }
    Write-Host "installed $(& "$to\recall.exe" --version) in $to"
    Write-Host "next: recall guide"
} finally {
    Remove-Item $dir -Recurse -Force -ErrorAction SilentlyContinue
}
