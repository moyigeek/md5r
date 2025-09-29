@echo off
echo Uninstalling MD5 calculator...

echo Removing context menu...
regedit /s uninstall_context_menu.reg

echo Removing installation directory...
rmdir /s /q "C:\Program Files\md5r" 2>nul

echo Uninstallation complete!
pause
