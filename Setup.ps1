$ErrorActionPreference = 'SilentlyContinue'
$pack = $env:VODKA_PACK
if (-not $pack) { $pack = (Get-Location).Path }
$pack = $pack.TrimEnd('\')

function Set-Field($obj, $name, $value) {
    if ($obj.PSObject.Properties.Name -contains $name) { $obj.$name = $value }
    else { $obj | Add-Member -NotePropertyName $name -NotePropertyValue $value -Force }
}

function Test-GameDir($dir) {
    if ($dir -and (Test-Path -LiteralPath (Join-Path $dir 'game_scarlett_master.exe'))) { return $true }
    return $false
}

function Find-GameDir($pack) {
    $candidates = New-Object System.Collections.Generic.List[string]
    $candidates.Add((Split-Path $pack -Parent))
    $candidates.Add($pack)
    $drives = @()
    foreach ($d in [System.IO.DriveInfo]::GetDrives()) {
        if ($d.DriveType -eq 'Fixed' -and $d.IsReady) { $drives += $d.RootDirectory.FullName }
    }
    foreach ($r in $drives) {
        $candidates.Add((Join-Path $r 'GTA6.Xbox.v1.0.2.1-CYBERLEEK'))
        $candidates.Add((Join-Path $r 'Games'))
        $candidates.Add((Join-Path $r 'SteamLibrary\steamapps\common'))
        $candidates.Add((Join-Path $r 'Program Files\Epic Games'))
    }
    $candidates.Add((Join-Path $env:USERPROFILE 'Desktop'))
    $candidates.Add((Join-Path $env:USERPROFILE 'Downloads'))
    $candidates.Add((Join-Path $env:USERPROFILE 'Documents'))
    foreach ($c in $candidates) {
        if (Test-GameDir $c) { return (Resolve-Path -LiteralPath $c).Path }
    }
    # 盘符根目录下名字像 GTA 的文件夹，再向下看两层。
    foreach ($r in $drives) {
        foreach ($sub in (Get-ChildItem -LiteralPath $r -Directory -ErrorAction SilentlyContinue | Where-Object { $_.Name -match 'GTA|game|Rockstar' })) {
            if (Test-GameDir $sub.FullName) { return $sub.FullName }
            foreach ($inner in (Get-ChildItem -LiteralPath $sub.FullName -Directory -Recurse -Depth 1 -ErrorAction SilentlyContinue)) {
                if (Test-GameDir $inner.FullName) { return $inner.FullName }
            }
        }
    }
    # 最后在常见数据盘根目录浅搜可执行文件。
    foreach ($r in $drives) {
        if ($r -match '^[C]:') { continue }
        $hit = Get-ChildItem -LiteralPath $r -Filter 'game_scarlett_master.exe' -File -Recurse -Depth 2 -ErrorAction SilentlyContinue | Select-Object -First 1
        if ($hit) { return $hit.Directory.FullName }
    }
    return $null
}

function Read-IniSections($path) {
    $sections = @{}
    $current = $null
    foreach ($line in (Get-Content -LiteralPath $path -Encoding UTF8)) {
        $trim = $line.Trim()
        if ($trim -match '^\[(.+)\]$') {
            $current = $matches[1].Trim()
            if (-not $sections.ContainsKey($current)) { $sections[$current] = [ordered]@{} }
            continue
        }
        if ($null -ne $current -and $trim -match '^([^;#=]+?)\s*=\s*(.*)$') {
            $sections[$current][$matches[1].Trim()] = $matches[2].Trim()
        }
    }
    return $sections
}

function Merge-PicturePreset($presetPath, $targetPath) {
    if (-not (Test-Path -LiteralPath $presetPath)) { return $false }
    $preset = Read-IniSections $presetPath
    if (-not $preset -or $preset.Count -eq 0) { return $false }

    $parent = Split-Path $targetPath -Parent
    if ($parent -and -not (Test-Path -LiteralPath $parent)) {
        New-Item -ItemType Directory -Path $parent -Force | Out-Null
    }

    if (-not (Test-Path -LiteralPath $targetPath)) {
        Copy-Item -LiteralPath $presetPath -Destination $targetPath -Force
        return $true
    }

    $stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
    Copy-Item -LiteralPath $targetPath -Destination ($targetPath + '.before-setup-' + $stamp) -Force

    $lines = @(Get-Content -LiteralPath $targetPath -Encoding UTF8)
    $out = New-Object System.Collections.Generic.List[string]
    $writtenSections = @{}
    $inPresetSection = $false

    foreach ($line in $lines) {
        $trim = $line.Trim()
        if ($trim -match '^\[End of file\.?\]$') { continue }
        if ($trim -match '^\[(.+)\]$') {
            $section = $matches[1].Trim()
            if ($preset.ContainsKey($section)) {
                if (-not $writtenSections.ContainsKey($section)) {
                    $out.Add('[' + $section + ']')
                    foreach ($key in $preset[$section].Keys) {
                        $out.Add($key + ' = ' + $preset[$section][$key])
                    }
                    $writtenSections[$section] = $true
                }
                $inPresetSection = $true
            } else {
                $out.Add($line)
                $inPresetSection = $false
            }
            continue
        }
        if ($inPresetSection) { continue }
        $out.Add($line)
    }

    foreach ($section in $preset.Keys) {
        if (-not $writtenSections.ContainsKey($section)) {
            $out.Add('')
            $out.Add('[' + $section + ']')
            foreach ($key in $preset[$section].Keys) {
                $out.Add($key + ' = ' + $preset[$section][$key])
            }
            $writtenSections[$section] = $true
        }
    }

    [System.IO.File]::WriteAllLines($targetPath, $out, (New-Object System.Text.UTF8Encoding($false)))
    return $true
}

$cfgDir = Join-Path $env:APPDATA 'app.skuza.vodka'
$cfg = Join-Path $cfgDir 'launcher-config.json'
if (-not (Test-Path -LiteralPath $cfgDir)) { New-Item -ItemType Directory -Path $cfgDir -Force | Out-Null }

if (Test-Path -LiteralPath $cfg) {
    $j = Get-Content -LiteralPath $cfg -Raw -Encoding UTF8 | ConvertFrom-Json
} else {
    $j = [pscustomobject]@{}
}
if (-not $j) { $j = [pscustomobject]@{} }
if (-not $j.PSObject.Properties.Name.Contains('paths') -or -not $j.paths) { Set-Field $j 'paths' ([pscustomobject]@{}) }
if (-not $j.PSObject.Properties.Name.Contains('launch') -or -not $j.launch) { Set-Field $j 'launch' ([pscustomobject]@{}) }

$gameDir = $j.paths.gameDir
if (-not (Test-GameDir $gameDir)) {
    $found = Find-GameDir $pack
    if ($found) { $gameDir = $found }
}
if ($gameDir) { Set-Field $j.paths 'gameDir' $gameDir }

Set-Field $j.paths 'larpExe' (Join-Path $pack 'vodka.exe')
$shaderDir = Join-Path $pack 'shader-replace'
if (Test-Path -LiteralPath $shaderDir) { Set-Field $j.paths 'shaderReplace' $shaderDir }
if (-not $j.paths.dataDir) { Set-Field $j.paths 'dataDir' (Join-Path $cfgDir 'data') }
if (-not $j.paths.cacheDir) { Set-Field $j.paths 'cacheDir' (Join-Path $cfgDir 'cache') }
if (-not $j.paths.PSObject.Properties.Name.Contains('modsDir')) { Set-Field $j.paths 'modsDir' '' }
if ($gameDir) { Set-Field $j.paths 'bindings' (Join-Path $gameDir 'bindings.ini') }

$preset = Join-Path $pack 'config\settings.ini'
$dataRoot = $j.paths.dataDir
if (-not $dataRoot) { $dataRoot = Join-Path $cfgDir 'data'; Set-Field $j.paths 'dataDir' $dataRoot }
$profileDir = $null
if (Test-Path -LiteralPath $dataRoot) {
    $existing = Get-ChildItem -LiteralPath $dataRoot -Directory -ErrorAction SilentlyContinue |
        Where-Object { Test-Path -LiteralPath (Join-Path $_.FullName 'settings.ini') } |
        Select-Object -First 1
    if ($existing) { $profileDir = $existing.FullName }
}
if (-not $profileDir) { $profileDir = Join-Path $dataRoot '7952987A' }
$targetSettings = Join-Path $profileDir 'settings.ini'
if (Merge-PicturePreset $preset $targetSettings) {
    Write-Host '[OK] 画面设置：已覆盖为当前游戏导出预设（画面 / 画质详细设置两页）'
}

Set-Field $j 'language' 'zh-CN'

$json = $j | ConvertTo-Json -Depth 30
[System.IO.File]::WriteAllText($cfg, $json, (New-Object System.Text.UTF8Encoding($false)))

Write-Host '[OK] 启动器语言：简体中文'
Write-Host ('[OK] 主程序：' + (Join-Path $pack 'vodka.exe'))
if (Test-Path -LiteralPath $shaderDir) { Write-Host ('[OK] 着色器替换：' + $shaderDir) }
if ($gameDir) {
    Write-Host ('[OK] 游戏目录：' + $gameDir)
    Write-Host ('[OK] 绑定文件：' + (Join-Path $gameDir 'bindings.ini'))
} else {
    Write-Host '[!] 未自动找到 game_scarlett_master.exe，请在启动器里手动选择游戏目录。'
}
