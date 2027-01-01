<#
.SYNOPSIS
Send books, the home app or firmware to the reader over Wi-Fi.

.DESCRIPTION
On the reader, open File Transfer > Join Network and leave it open. File Transfer has no
password: use it on your home network and close it when done.

.EXAMPLE
.\send-to-x3.ps1 -Book "C:\Books\Dune.epub","C:\New\*.epub"
.EXAMPLE
.\send-to-x3.ps1 -App
.EXAMPLE
.\send-to-x3.ps1 -Firmware .\firmware\x3-home.bin -Reader 192.168.1.50
#>
[CmdletBinding()]
param(
  [string[]]$Book,                       # files or wildcards, to /Books
  [switch]$App,                          # build\app.bin and its manifest, to /plugins/x3-home
  [string[]]$Firmware,                   # to the top of the card; the install is confirmed on the reader
  [string]$Reader = 'crosspoint.local',  # the address File Transfer shows
  [switch]$Overwrite                     # replace books that are already there
)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Net.Http
$MaxFirmware = 6553600  # the X3's app slot

function Invoke-Reader([string]$Method, [string]$Path, $Content) {
  $request = New-Object System.Net.Http.HttpRequestMessage ([System.Net.Http.HttpMethod]$Method), "http://$Reader$Path"
  $request.Headers.ExpectContinue = $false
  $request.Content = $Content
  $response = $client.SendAsync($request).GetAwaiter().GetResult()
  $text = [Text.Encoding]::UTF8.GetString($response.Content.ReadAsByteArrayAsync().GetAwaiter().GetResult())
  [pscustomobject]@{ Ok = $response.IsSuccessStatusCode; Text = $text }
}

function Add-Folder([string]$Parent, [string]$Name) {
  $form = 'name=' + [uri]::EscapeDataString($Name) + '&path=' + [uri]::EscapeDataString($Parent)
  $body = New-Object System.Net.Http.StringContent $form, ([Text.Encoding]::ASCII), 'application/x-www-form-urlencoded'
  $r = Invoke-Reader 'POST' '/mkdir' $body
  if (-not $r.Ok -and $r.Text -ne 'Folder already exists') { throw "Could not create the folder ${Name}: $($r.Text)" }
}

function Send-File([string]$File, [string]$Folder, [string]$Name, [bool]$Replace) {
  $size = (Get-Item -LiteralPath $File).Length
  $query = '?path=' + [uri]::EscapeDataString($Folder)
  $stream = [IO.File]::OpenRead($File)
  try {
    $part = New-Object System.Net.Http.StreamContent $stream
    # .NET writes headers as Latin-1, so this puts the name's UTF-8 bytes on the wire.
    $wire = [Text.Encoding]::GetEncoding(28591).GetString([Text.Encoding]::UTF8.GetBytes($Name))
    [void]$part.Headers.TryAddWithoutValidation('Content-Disposition', "form-data; name=`"file`"; filename=`"$wire`"")
    [void]$part.Headers.TryAddWithoutValidation('Content-Type', 'application/octet-stream')
    $body = New-Object System.Net.Http.MultipartFormDataContent
    $body.Add($part)
    $upload = '/upload' + $query
    if ($Replace) { $upload += '&overwrite=1' }
    $r = Invoke-Reader 'POST' $upload $body
  } finally { $stream.Dispose() }
  if (-not $r.Ok) { throw $r.Text }
  $rows = (Invoke-Reader 'GET' "/api/files$query").Text | ConvertFrom-Json
  $there = $rows | Where-Object { $_.name -eq $Name } | Select-Object -First 1
  if (-not $there -or $there.size -ne $size) { throw "$Name did not arrive whole. Send it again." }
  Write-Host ("Sent {0} to {1} ({2:N0} KB)" -f $Name, $Folder, [math]::Ceiling($size / 1KB))
}

function Resolve-Book([string]$Path) {
  if (Test-Path -LiteralPath $Path -PathType Leaf) { return (Get-Item -LiteralPath $Path).FullName }
  $found = @(Get-ChildItem -Path $Path -File -ErrorAction SilentlyContinue)
  if (-not $found) { throw "No such book: $Path" }
  $found.FullName
}

function Test-Firmware([string]$File) {
  $size = (Get-Item -LiteralPath $File).Length
  $head = New-Object byte[] 14
  $stream = [IO.File]::OpenRead($File)
  try { $read = $stream.Read($head, 0, 14) } finally { $stream.Dispose() }
  # ESP image header: magic byte 0xE9, chip id at byte 12 (5 = ESP32-C3).
  if ($read -lt 14 -or $head[0] -ne 0xE9 -or $head[12] -ne 5 -or $head[13] -ne 0) { throw "$File is not X3 firmware." }
  if ($size -gt $MaxFirmware) { throw "$File is too big for the X3 ($size bytes, limit $MaxFirmware)." }
}

$failed = 0
$client = New-Object System.Net.Http.HttpClient
try {
  if (-not ($Book -or $App -or $Firmware)) { throw 'Nothing to send. Use -Book, -App or -Firmware.' }
  # Check everything on this PC before talking to the reader.
  $books = @($Book | Where-Object { $_ } | ForEach-Object { Resolve-Book $_ })
  $appFiles = @()
  if ($App) {
    $appFiles = @('app.bin', 'manifest.json' | ForEach-Object { Join-Path $PSScriptRoot "build\$_" })
    foreach ($f in $appFiles) { if (-not (Test-Path -LiteralPath $f)) { throw "$f is missing. Run build.sh first." } }
  }
  $images = @($Firmware | Where-Object { $_ } | ForEach-Object { (Resolve-Path -LiteralPath $_).ProviderPath })
  foreach ($image in $images) { Test-Firmware $image }

  $client.Timeout = [TimeSpan]::FromMinutes(20)
  try { $status = (Invoke-Reader 'GET' '/api/status').Text | ConvertFrom-Json } catch { $status = $null }
  if (-not $status.version) {
    throw "No reader at $Reader. Open File Transfer > Join Network on it, or pass the address it shows with -Reader."
  }
  Write-Host "Reader: $($status.device), CrossPoint $($status.version)"
  if ($images -and $status.device -ne 'X3') { throw "That reader is a $($status.device), not an X3. Firmware not sent." }

  if ($books) { Add-Folder '/' 'Books' }
  foreach ($b in $books) {
    try { Send-File $b '/Books' (Split-Path $b -Leaf) $Overwrite.IsPresent }
    catch { $failed++; Write-Host "Not sent: $(Split-Path $b -Leaf): $($_.Exception.Message)" -ForegroundColor Red }
  }
  if ($App) {
    Add-Folder '/' 'plugins'
    Add-Folder '/plugins' 'x3-home'
    foreach ($f in $appFiles) { Send-File $f '/plugins/x3-home' (Split-Path $f -Leaf) $true }
    Write-Host 'Leave File Transfer on the reader to load the new home screen.'
  }
  if ($images) {
    foreach ($image in $images) { Send-File $image '/' (Split-Path $image -Leaf) $true }
    Write-Host 'To install it, open Settings > System > SD Card Firmware Update on the reader.'
  }
} catch {
  $failed++
  Write-Host $_.Exception.Message -ForegroundColor Red
} finally { $client.Dispose() }
exit [int]($failed -gt 0)
