// keyname_probe: ImGui::GetKeyName and ImGui::GetKeyChordName over the whole key range and a few chords, so
// the Rust tables can be compared byte for byte.
#include "imgui.h"
#include "imgui_internal.h"
#include <stdio.h>

int main()
{
    ImGui::CreateContext();
    for (int key = ImGuiKey_NamedKey_BEGIN; key < ImGuiKey_NamedKey_END; key++)
        printf("%d=%s\n", key, ImGui::GetKeyName((ImGuiKey)key));
    printf("chord %s\n", ImGui::GetKeyChordName(ImGuiMod_Ctrl | ImGuiKey_A));
    printf("chord %s\n", ImGui::GetKeyChordName(ImGuiMod_Shift | ImGuiMod_Alt | ImGuiKey_F4));
    printf("chord %s\n", ImGui::GetKeyChordName(ImGuiMod_Ctrl));
    printf("chord %s\n", ImGui::GetKeyChordName(ImGuiKey_Space));
    printf("chord %s\n", ImGui::GetKeyChordName(ImGuiMod_Ctrl | ImGuiMod_Shift | ImGuiMod_Alt | ImGuiMod_Super | ImGuiKey_Enter));
    ImGui::DestroyContext();
    return 0;
}