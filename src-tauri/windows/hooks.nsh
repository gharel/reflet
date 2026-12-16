; Désinstallation de Reflet (spec 014) : la vérification hebdomadaire est une tâche planifiée de
; l'utilisateur (nom sans accent : NSIS lit ce fichier en ANSI), elle part avec Reflet, sauf pendant une mise à jour. Absente, rien ne se passe.
!macro NSIS_HOOK_PREUNINSTALL
  ${If} $UpdateMode <> 1
    nsExec::Exec 'schtasks.exe /Delete /F /TN "Reflet - veille hebdomadaire"'
    Pop $0
    DeleteRegKey HKCU "Software\Google\Chrome\NativeMessagingHosts\io.github.gharel.reflet"
    DeleteRegKey HKCU "Software\Microsoft\Edge\NativeMessagingHosts\io.github.gharel.reflet"
    DeleteRegKey HKCU "Software\Classes\AppUserModelId\io.github.gharel.reflet"
  ${EndIf}
!macroend
