@echo off
chcp 936 >nul
title VODKA 0.7.0 - 安装设置
setlocal
set "PACK=%~dp0"
set "PACK=%PACK:~0,-1%"
set "DATA=%APPDATA%\app.skuza.vodka\data\7952987A"
echo 目标目录: %DATA%
if not exist "%DATA%" mkdir "%DATA%"

if exist "%DATA%\settings.ini" (
  echo [OK] 检测到已有画质设置，Setup 会把画面项套用为预设，其余保留。
) else (
  if exist "%PACK%\config\settings.ini" (
    copy /Y "%PACK%\config\settings.ini" "%DATA%\settings.ini" >nul
    echo [OK] 已安装预设画质设置。
  )
)

if exist "%DATA%\menu_style.ini" (
  echo [OK] 保留现有菜单样式。
) else (
  if exist "%PACK%\config\menu_style.ini" (
    copy /Y "%PACK%\config\menu_style.ini" "%DATA%\menu_style.ini" >nul
  )
)

if exist "%PACK%\config\bindings.ini" (
  if exist "%PACK%\bindings.ini" (
    echo [OK] 保留现有按键绑定 bindings.ini。
  ) else (
    copy /Y "%PACK%\config\bindings.ini" "%PACK%\bindings.ini" >nul
    echo [OK] 已安装默认按键绑定。
  )
) else (
  echo [i] 包内没有自定义 bindings.ini，控制保持默认。
)

if exist "%PACK%\Setup.ps1" (
  set "VODKA_PACK=%PACK%"
  powershell -NoProfile -ExecutionPolicy Bypass -File "%PACK%\Setup.ps1"
  if errorlevel 1 echo [!] 启动器路径自动配置失败，可手动在启动器里选择目录。
) else (
  echo [!] 缺少 Setup.ps1，无法自动写入启动器路径与中文语言。
)

echo.
echo [OK] 安装完成：画面设置已套用预设，启动器为简体中文。
echo      主程序与着色器目录已按当前盘符自动识别。
echo      现在可以启动 vodka-launcher.exe。
echo.
pause
