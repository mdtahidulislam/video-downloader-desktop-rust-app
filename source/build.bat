@echo off
rem Builds "Video Downloader.exe" into the folder above this one (double-click to run).
rem Needs Python 3 with:  pip install pyinstaller yt-dlp
rem ffmpeg-mini\ffmpeg.exe is already included (rebuild it only if you want: ffmpeg-mini\build_ffmpeg_mini.sh).
cd /d "%~dp0"

echo Updating yt-dlp (newest YouTube/Facebook support)...
python -m pip install -U yt-dlp
echo.

python -m PyInstaller --noconfirm --clean --distpath ".." --workpath "%TEMP%\video-downloader-build" "Video Downloader.spec"
if errorlevel 1 (
    echo.
    echo BUILD FAILED - if "Video Downloader.exe" is open, close it and try again.
    pause
    exit /b 1
)

rmdir /s /q "%TEMP%\video-downloader-build" 2>nul
rmdir /s /q "__pycache__" 2>nul
echo.
echo Done: the new "Video Downloader.exe" is in the folder above.
pause
