@echo off
setlocal
cd /d "%~dp0"
if not exist "Sunward.exe" (
    echo Extract this folder before launching.
    exit /b 1
)
set "RNKIT_CAPTURE=%LOCALAPPDATA%\RNKit\Sunward\captures-%RANDOM%-%RANDOM%"
set "RNKIT_ROUNDS=3"
echo Running both levels. The window will close when the test finishes.
start "" /wait "Sunward.exe"
if errorlevel 1 goto failed
if not exist "%RNKIT_CAPTURE%\report.json" goto failed
if not exist "%RNKIT_CAPTURE%\summary.json" goto failed
if not exist "%RNKIT_CAPTURE%\frames.csv" goto failed
if not exist "%RNKIT_CAPTURE%\SOLAR HARBOR.png" goto failed
if not exist "%RNKIT_CAPTURE%\MINT GROVE.png" goto failed
echo Captures saved in "%RNKIT_CAPTURE%"
explorer "%RNKIT_CAPTURE%"
exit /b 0
:failed
echo The test did not finish. Check the GPU driver and any files in "%RNKIT_CAPTURE%".
pause
exit /b 1
