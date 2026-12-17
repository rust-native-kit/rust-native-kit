@echo off
setlocal
set "out=%CD%\trial-windows.log"
set "RNKIT_TRIAL_LOG=%out%"
pushd "%~dp0..\hosts\windows\bin\Release\net8.0-windows10.0.19041.0\win-x64" || exit /b 2
echo Starting WinUI photo comparison >"%out%"
for %%i in (native rnkit rnkit native native rnkit rnkit native) do (
  if "%%i"=="rnkit" (
    Counter.exe --trial --rust > "%out%.out" 2>&1
  ) else (
    Counter.exe --trial > "%out%.out" 2>&1
  )
  if errorlevel 1 goto failed
)
for /f %%n in ('find /c "TRIAL " ^< "%out%"') do if not %%n==8 goto failed
del "%out%.out"
echo COMPLETE >>"%out%"
popd
exit /b 0
:failed
type "%out%.out" >>"%out%"
del "%out%.out"
echo ERROR >>"%out%"
popd
exit /b 1
