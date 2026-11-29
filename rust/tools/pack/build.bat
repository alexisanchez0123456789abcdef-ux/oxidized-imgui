@echo off
call "C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvars64.bat" >nul 2>&1
cd /d "D:\Espacio de trabajo\oxidized-imgui\rust\tools\pack"
cl /nologo /std:c++17 /EHsc /I"D:\Espacio de trabajo\oxidized-imgui" "D:\Espacio de trabajo\oxidized-imgui\rust\tools\pack\pack_probe.cpp" /Fe:pack_probe.exe