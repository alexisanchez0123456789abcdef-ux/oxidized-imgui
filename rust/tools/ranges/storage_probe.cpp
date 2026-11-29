// storage_probe: ImGuiStorage on a fixed insert and query sequence, printed so the Rust port can be compared
// byte for byte.
#include "imgui.h"
#include "imgui_internal.h"
#include <stdio.h>

int main()
{
    ImGui::CreateContext();

    ImGuiStorage storage;
    printf("empty size %d\n", storage.Data.Size);
    printf("missing int %d float %g ptr %d\n", storage.GetInt(7, -1), storage.GetFloat(7, -2.5f),
        storage.GetVoidPtr(7) == NULL ? 0 : 1);

    storage.SetInt(100, 42);
    storage.SetInt(50, 7);
    storage.SetFloat(75, 1.5f);
    storage.SetInt(50, 8);
    storage.SetVoidPtr(10, (void*)0x1234);
    printf("size %d get100 %d get50 %d get75 %g ptr10 %d\n", storage.Data.Size, storage.GetInt(100, -1),
        storage.GetInt(50, -1), storage.GetFloat(75, 0.0f), storage.GetVoidPtr(10) == (void*)0x1234 ? 1 : 0);

    printf("order");
    for (int i = 0; i < storage.Data.Size; i++)
        printf(" %u", storage.Data[i].key);
    printf("\n");

    storage.BuildSortByKey();
    printf("sorted");
    for (int i = 0; i < storage.Data.Size; i++)
        printf(" %u", storage.Data[i].key);
    printf("\n");

    storage.SetAllInt(9);
    printf("allint %d %d %d\n", storage.GetInt(50, -1), storage.GetInt(75, -1), storage.GetInt(100, -1));

    bool* ref = storage.GetBoolRef(200);
    bool before = *ref;
    *ref = true;
    printf("boolref %d %d\n", before ? 1 : 0, storage.GetInt(200, -1));

    storage.Clear();
    printf("cleared size %d get100 %d\n", storage.Data.Size, storage.GetInt(100, -1));

    ImGui::DestroyContext();
    return 0;
}