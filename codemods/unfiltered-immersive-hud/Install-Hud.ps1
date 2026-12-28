[CmdletBinding()]
param(
    [Parameter(Mandatory)]
    [string] $HomeDir,
    [switch] $Extended,
    [switch] $Uninstall
)

$ErrorActionPreference = 'Stop'
$root = (Get-Item -LiteralPath $HomeDir).FullName
if (-not (Test-Path -LiteralPath (Join-Path $root 'NVForever.ini') -PathType Leaf)) {
    throw 'HomeDir must be an existing NVForever home containing NVForever.ini.'
}
if ($Extended -and $Uninstall) {
    throw 'Use -Extended only when installing.'
}

$id = 'unfiltered-immersive-hud'
$codeMods = Join-Path $root 'codemods'
$target = Join-Path $codeMods $id
$existing = Get-Item -LiteralPath $target -ErrorAction SilentlyContinue
if ($existing -and (-not $existing.PSIsContainer -or $existing.Attributes.HasFlag([IO.FileAttributes]::ReparsePoint))) {
    throw "Expected an ordinary mod directory at $target."
}
if ($Uninstall -and -not $existing) {
    Write-Output 'HUD is already absent.'
    return
}

$work = Join-Path $root ('hud-backups/' + [DateTime]::UtcNow.ToString('yyyyMMddTHHmmssfffZ') + '-' + [guid]::NewGuid().ToString('N').Substring(0,8))
New-Item -ItemType Directory -Path $work -Force | Out-Null
$backup = Join-Path $work $id
$staged = Join-Path $work 'staged'
if (-not $Uninstall) {
    New-Item -ItemType Directory -Path $staged,$codeMods -Force | Out-Null
    $scripts = @('telemetry.luau','presentation.luau','digits.luau','main.luau','config.toml')
    if ($Extended) { $scripts += 'extended.luau' }
    foreach ($script in $scripts) {
        Copy-Item -LiteralPath (Join-Path $PSScriptRoot $script) -Destination $staged
    }
    $manifest = if ($Extended) { 'codemod.extended.toml' } else { 'codemod.toml' }
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot $manifest) -Destination (Join-Path $staged 'codemod.toml')
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'assets') -Destination $staged -Recurse
}
if ($existing) {
    Move-Item -LiteralPath $target -Destination $backup
}
if ($Uninstall) {
    Write-Output "HUD archived at $backup."
    return
}
try {
    Move-Item -LiteralPath $staged -Destination $target
} catch {
    if ($existing -and -not (Test-Path -LiteralPath $target)) {
        Move-Item -LiteralPath $backup -Destination $target
    }
    throw
}
if ($existing) { Write-Output "Previous HUD archived at $backup." }
Write-Output "HUD installed at $target. Review its permissions in Settings > Code Mods."
