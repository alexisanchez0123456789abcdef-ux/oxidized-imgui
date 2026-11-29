// colorname_probe: ImGui::GetStyleColorName over the whole colour range, so the Rust table can be compared
// byte for byte.
#include "imgui.h"
#include <stdio.h>

int main()
{
    ImGui::CreateContext();
    for (int col = 0; col < ImGuiCol_COUNT; col++)
        printf("%d=%s\n", col, ImGui::GetStyleColorName((ImGuiCol)col));
    ImGui::DestroyContext();
    return 0;
}