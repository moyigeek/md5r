@echo off
echo Building MD5 calculator...
cargo build --release

echo Creating installation directory...
 mkdir "C:\Program Files\md5r" 2>nul

echo Copying executable...
copy /Y "target\release\md5r.exe" "C:\Program Files\md5r\md5r.exe"

echo Installing context menu...
regedit /s install_context_menu.reg

echo Installation complete!
pause
