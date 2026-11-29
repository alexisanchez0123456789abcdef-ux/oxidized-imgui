// ini_probe: LoadIniSettingsFromMemory followed by SaveIniSettingsToMemory, so the Rust parser can be
// compared with the reference byte for byte through a round trip.
#include "imgui.h"
#include <stdio.h>

static const char* INI =
    "[Window][Alpha]\n"
    "Pos=10,20\n"
    "Size=300,200\n"
    "Collapsed=0\n"
    "\n"
    "[Window][Beta]\n"
    "Pos=40,50\n"
    "Size=120,80\n"
    "Collapsed=1\n"
    "\n"
    "[Table][Alpha/Table 0]\n"
    "ColumnOrder=0\n"
    "RefScale=13\n"
    "\n";

int main()
{
    ImGui::CreateContext();
    ImGuiIO& io = ImGui::GetIO();
    io.IniFilename = NULL;
    ImGui::LoadIniSettingsFromMemory(INI);
    const char* out = ImGui::SaveIniSettingsToMemory();
    printf("%s", out);
    ImGui::DestroyContext();
    return 0;
}