@echo off
call "C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvars64.bat" >nul 2>&1
cd /d "D:\Espacio de trabajo\oxidized-imgui\rust\tools\ranges"
cl /nologo /std:c++17 /EHsc /DIMGUI_DISABLE_SSE /I"D:\Espacio de trabajo\oxidized-imgui" "D:\Espacio de trabajo\oxidized-imgui\rust\tools\ranges\stb_scanline_probe.cpp" "D:\Espacio de trabajo\oxidized-imgui\imgui.cpp" "D:\Espacio de trabajo\oxidized-imgui\imgui_draw.cpp" "D:\Espacio de trabajo\oxidized-imgui\imgui_tables.cpp" "D:\Espacio de trabajo\oxidized-imgui\imgui_widgets.cpp" /Fe:stb_scanline_probe.exe
