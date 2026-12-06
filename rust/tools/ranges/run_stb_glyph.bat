@echo off
cd /d "%~dp0"
stb_glyph_probe.exe "..\..\..\misc\fonts\ProggyClean.ttf" > stb_glyph.txt 2>&1
