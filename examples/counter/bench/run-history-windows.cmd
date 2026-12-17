@echo off
setlocal EnableExtensions
if "%~1"=="" (
  echo Supply a new log file in an existing directory. 1>&2
  exit /b 2
)
set "RNKIT_TRIAL_LOG=%~f1"
if exist "%RNKIT_TRIAL_LOG%" (
  echo Choose a new log file. 1>&2
  exit /b 2
)
pushd "%~dp0..\hosts\windows\bin\Release\net8.0-windows10.0.19041.0\win-x64" || exit /b 2
if /i "%~2"=="--check" (
  Counter.exe --trial --history || goto failed
  Counter.exe --trial --history --rust || goto failed
  popd
  exit /b 0
)
for /L %%i in (1,1,3) do (
  Counter.exe --trial --history || goto failed
  Counter.exe --trial --history --rust || goto failed
  Counter.exe --trial --history --rust || goto failed
  Counter.exe --trial --history || goto failed
)
popd
exit /b 0
:failed
popd
exit /b 1
