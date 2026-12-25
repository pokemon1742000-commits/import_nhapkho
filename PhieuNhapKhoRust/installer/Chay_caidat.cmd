@echo off
setlocal
powershell.exe -NoProfile -File "%~dp0Install.ps1"
if errorlevel 1 (
    echo.
    echo Cai dat that bai. Vui long xem thong bao phia tren.
    pause
    exit /b 1
)
echo.
echo Cai dat thanh cong. Nhan phim bat ky de dong.
pause >nul
