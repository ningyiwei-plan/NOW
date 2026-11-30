!macro NSIS_HOOK_PREINSTALL
  ; The installer may be re-run while Now is still in the tray. Windows locks
  ; the running now.exe, which makes NSIS fail with "Error opening file for
  ; writing". Close it before replacing files; user data is flushed by the app
  ; on exit and remains untouched.
  DetailPrint "Closing running Now instance..."
  nsExec::ExecToLog '"$SYSDIR\taskkill.exe" /F /IM now.exe'
  Sleep 1200
!macroend
