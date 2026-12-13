# Embedded in the executable. No profile, network or administrator access needed.
$ErrorActionPreference = 'Stop'
function Get-AgentSpacesDigest([string]$Path) {
    $sha = [Security.Cryptography.SHA256]::Create()
    try { return [BitConverter]::ToString($sha.ComputeHash([IO.File]::ReadAllBytes($Path))) }
    finally { $sha.Dispose() }
}
$source = $env:AGENTSPACES_INSTALL_SOURCE
$bin = Join-Path ([Environment]::GetFolderPath('LocalApplicationData')) 'Programs\AgentSpaces\bin'
if ($bin.Contains(';')) { throw 'Install directory cannot contain a semicolon.' }
$target = Join-Path $bin 'agentspaces.exe'
$marker = Join-Path $bin '.agentspaces-sha256'
$hash = (Get-AgentSpacesDigest $source)
$existing = Get-Command agentspaces.exe -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1
if ($existing -and $existing.Source -ne $target) { throw ('Another agentspaces.exe is already on PATH at ' + $existing.Source) }
[IO.Directory]::CreateDirectory($bin) | Out-Null
if ([IO.File]::Exists($target)) {
    $old = (Get-AgentSpacesDigest $target)
    if ($hash -ne $old -and (![IO.File]::Exists($marker) -or [IO.File]::ReadAllText($marker) -ne $old)) {
        throw ('Refusing to replace an unmanaged executable at ' + $target)
    }
}
if ($hash -ne $old) {
    $stage = Join-Path $bin ([Guid]::NewGuid().ToString() + '.tmp')
    [IO.File]::Copy($source, $stage)
    try {
        if ((Get-AgentSpacesDigest $stage) -ne $hash) { throw 'Installation copy failed verification.' }
        if ($old) { [IO.File]::Replace($stage, $target, ($target + '.previous')) }
        else { [IO.File]::Move($stage, $target) }
    } finally {
        if ([IO.File]::Exists($stage)) { [IO.File]::Delete($stage) }
    }
}
[IO.File]::WriteAllText($marker, $hash)
# Preserve unexpanded tokens, value type and every unrelated user PATH entry.
$key = [Microsoft.Win32.Registry]::CurrentUser.CreateSubKey('Environment')
try {
    $raw = $key.GetValue('Path', '', [Microsoft.Win32.RegistryValueOptions]::DoNotExpandEnvironmentNames)
    $entries = $raw.Split(';') | ForEach-Object { [Environment]::ExpandEnvironmentVariables($_.Trim().Trim([char]34)).TrimEnd('\') }
    if ($entries -notcontains $bin) {
        $kind = if ($key.GetValueNames() -contains 'Path') { $key.GetValueKind('Path') } else { [Microsoft.Win32.RegistryValueKind]::ExpandString }
        $newPath = if ($raw) { $raw.TrimEnd(';') + ';' + $bin } else { $bin }
        if ($newPath.Length -ge 32767) { throw 'User PATH is too long.' }
        $key.SetValue('Path',$newPath,$kind)
    }
} finally { $key.Dispose() }
# SetEnvironmentVariable also broadcasts the environment change to Explorer.
if ($env:AGENTSPACES_INSTALL_ROOT) {
    $workspace = $env:AGENTSPACES_INSTALL_ROOT
} else {
    $workspace = [Environment]::GetEnvironmentVariable('AGENTSPACES_WORKSPACE','User')
    if (!$workspace) { $workspace = Join-Path $env:LOCALAPPDATA 'AgentSpaces' }
}
[Environment]::SetEnvironmentVariable('AGENTSPACES_WORKSPACE',$workspace,'User')
Write-Output ('Installed ' + $target)
