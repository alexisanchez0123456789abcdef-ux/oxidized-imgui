// nav_focus_probe: keyboard focus by API, frame by frame, so the Rust port can be compared byte for
// byte.
//
// What it pins: `SetKeyboardFocusHere` walking the items submitted after the call, the item taking
// `NavId` on the following frame, an inputable item being activated as well while a button is only
// focused, `SetNavCursorVisible` deciding `IsAnyItemFocused`, and `SetKeyboardFocusHere(-1)` landing on
// the item that was just submitted.
#include "imgui.h"
#include "imgui_internal.h"
#include <stdio.h>

static unsigned g_t = 0;
static unsigned g_b = 0;
static unsigned g_c = 0;

static void dump_item(const char* tag, unsigned id, const char* state)
{
    printf("%s id %08X %s focus %d active %d\n", tag, id, state,
           ImGui::IsItemFocused() ? 1 : 0, ImGui::IsItemActive() ? 1 : 0);
}

int main()
{
    ImGui::CreateContext();
    ImGuiIO& io = ImGui::GetIO();
    io.DisplaySize = ImVec2(400.0f, 300.0f);
    io.DeltaTime = 1.0f / 60.0f;
    unsigned char* pixels = NULL;
    int width = 0, height = 0;
    io.Fonts->GetTexDataAsRGBA32(&pixels, &width, &height);

    // The schedule. `focus`: 0 none, 1 before the text field, 2 before the button, 3 before the
    // checkbox, 4 the -1 form after the checkbox. `cursor`: -1 leave alone, 0 hide, 1 show.
    struct Step
    {
        int focus;
        int cursor;
    };
    const Step steps[] = {
        { 0, -1 }, // 0: nothing focused
        { 1, -1 }, // 1: ask for the text field
        { 0, -1 }, // 2: it should have it
        { 0, -1 }, // 3: and keep it
        { 2, -1 }, // 4: ask for the button, which is not inputable
        { 0, -1 }, // 5: focused, not active
        { 1, -1 }, // 6: back to the text field
        { 0, -1 }, // 7
        { 0, 0 },  // 8: hide the cursor
        { 0, 1 },  // 9: show it
        { 4, -1 }, // 10: the -1 form, after the checkbox
        { 0, -1 }  // 11
    };
    const int step_count = (int)(sizeof(steps) / sizeof(steps[0]));
    char text[32] = "abc";
    bool checked = false;

    for (int frame = 0; frame < step_count; frame++)
    {
        const Step& step = steps[frame];
        io.MousePos = ImVec2(-FLT_MAX, -FLT_MAX);
        io.MouseDown[0] = false;

        ImGui::NewFrame();
        ImGui::SetNextWindowPos(ImVec2(16.0f, 16.0f));
        ImGui::SetNextWindowSize(ImVec2(300.0f, 200.0f));
        ImGui::Begin("S");
        printf("frame %d\n", frame);

        if (step.focus == 1)
            ImGui::SetKeyboardFocusHere();
        ImGui::InputText("T", text, 32);
        if (frame == 0) g_t = ImGui::GetItemID();
        dump_item("T", g_t, "");

        if (step.focus == 2)
            ImGui::SetKeyboardFocusHere();
        ImGui::Button("B");
        if (frame == 0) g_b = ImGui::GetItemID();
        dump_item("B", g_b, "");

        if (step.focus == 3)
            ImGui::SetKeyboardFocusHere();
        ImGui::Checkbox("C", &checked);
        if (frame == 0) g_c = ImGui::GetItemID();
        dump_item("C", g_c, "");
        if (step.focus == 4)
            ImGui::SetKeyboardFocusHere(-1);

        if (step.cursor >= 0)
            ImGui::SetNavCursorVisible(step.cursor != 0);
        printf("  any %d focus_id %08X\n", ImGui::IsAnyItemFocused() ? 1 : 0, (unsigned)ImGui::GetFocusID());
        ImGui::End();
        ImGui::Render();
    }
    ImGui::DestroyContext();
    return 0;
}
