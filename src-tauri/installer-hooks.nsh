; Check the selected location before copying the application. Never touch existing settings.
!macro NSIS_HOOK_PREINSTALL
  Push $R0
  ClearErrors
  CreateDirectory "$INSTDIR\.sylph"
  IfErrors sylph_write_error
  GetTempFileName $R0 "$INSTDIR\.sylph"
  IfErrors sylph_write_error
  Delete "$R0"
  Pop $R0
  Goto sylph_write_ok
  sylph_write_error:
  Pop $R0
  MessageBox MB_OK|MB_ICONSTOP "Sylph IDE 无法写入 $INSTDIR\.sylph。请选择可写的安装目录。$\r$\nChoose a writable installation folder." /SD IDOK
  Abort
  sylph_write_ok:
!macroend
