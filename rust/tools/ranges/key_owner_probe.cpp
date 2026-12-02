// key_owner_probe: key ownership and the chord check of the reference, frame by frame, so the Rust port
// can be compared byte for byte.
//
// What it pins: `SetItemKeyOwner` taking and refusing keys, `GetKeyOwner` after the per frame promotion,
// `TestKeyOwner` from a specific owner, and `IsKeyChordPressed` answering while another item owns the
// key. Ownership is one record per key, so the dump carries the owners and the answers together.
#include "imgui.h"
#include "imgui_internal.h"
#include <stdio.h>

// The chord the probe plays: Ctrl+S.
#define PROBE_CHORD (ImGuiMod_Ctrl | ImGuiKey_S)

static void dump(const char* tag, int set_a, int set_b)
{
    const ImGuiID owner_s = ImGui::GetKeyOwner(ImGuiKey_S);
    const ImGuiID item_a = ImGui::GetID("A");
    const ImGuiID item_b = ImGui::GetID("B");
    printf(
        "%s set_a %d set_b %d owner_s %08X chord %d press_any %d press_a %d press_b %d test_a %d test_b %d\n",
        tag,
        set_a,
        set_b,
        (unsigned)owner_s,
        ImGui::IsKeyChordPressed(PROBE_CHORD) ? 1 : 0,
        ImGui::IsKeyPressed(ImGuiKey_S, ImGuiInputFlags_None, ImGuiKeyOwner_Any) ? 1 : 0,
        ImGui::IsKeyPressed(ImGuiKey_S, ImGuiInputFlags_None, item_a) ? 1 : 0,
        ImGui::IsKeyPressed(ImGuiKey_S, ImGuiInputFlags_None, item_b) ? 1 : 0,
        ImGui::TestKeyOwner(ImGuiKey_S, item_a) ? 1 : 0,
        ImGui::TestKeyOwner(ImGuiKey_S, item_b) ? 1 : 0);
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

    // Which button the mouse is over, and which keys are down, per frame.
    //   target: -1 out of the window, 0 button A, 1 button B
    //   keys:   0 none, 1 Ctrl+S down, 2 only S down, 3 released
    //   lock:   claims with ImGuiInputFlags_LockThisFrame instead of the default
    struct Step
    {
        int target;
        int keys;
        int lock;
    };
    const Step steps[] = {
        { -1, 0, 0 }, // 0: no mouse, keys up
        { 0, 0, 0 },  // 1: over A: A claims S
        { 0, 1, 0 },  // 2: Ctrl+S pressed: the chord answers
        { 0, 1, 0 },  // 3: still held: not a new press
        { 1, 1, 0 },  // 4: over B: B cannot take S from A
        { 1, 3, 0 },  // 5: keys released
        { 1, 0, 0 },  // 6: the release frame is over: B claims S
        { 1, 0, 0 },  // 7
        { 1, 1, 0 },  // 8: Ctrl+S again, owned by B: A cannot read it
        { 1, 3, 0 },  // 9: released
        { 1, 0, 1 },  // 10: B claims S together with a this-frame lock
        { 1, 1, 1 },  // 11: a new press while locked: Any is refused, the owner is not
        { 1, 3, 0 },  // 12: released
        { 1, 0, 0 }   // 13: nothing is owned
    };
    const int step_count = (int)(sizeof(steps) / sizeof(steps[0]));

    // The rectangles of the two buttons, measured on frame 0.
    ImVec2 a_min(0, 0), a_max(0, 0), b_min(0, 0), b_max(0, 0);
    bool ctrl_down = false;
    bool s_down = false;

    for (int frame = 0; frame < step_count; frame++)
    {
        const Step& step = steps[frame];
        if (step.target < 0)
            io.AddMousePosEvent(-FLT_MAX, -FLT_MAX);
        else
        {
            const ImVec2 mn = (step.target == 0) ? a_min : b_min;
            const ImVec2 mx = (step.target == 0) ? a_max : b_max;
            io.AddMousePosEvent((mn.x + mx.x) * 0.5f, (mn.y + mx.y) * 0.5f);
        }
        // Keys: 0 none, 1 Ctrl+S down, 2 S only, 3 both up.
        const bool want_ctrl = (step.keys == 1);
        const bool want_s = (step.keys == 1 || step.keys == 2);
        if (want_ctrl != ctrl_down)
        {
            io.AddKeyEvent(ImGuiMod_Ctrl, want_ctrl);
            io.AddKeyEvent(ImGuiKey_LeftCtrl, want_ctrl);
            ctrl_down = want_ctrl;
        }
        if (want_s != s_down)
        {
            io.AddKeyEvent(ImGuiKey_S, want_s);
            s_down = want_s;
        }

        ImGui::NewFrame();
        ImGui::SetNextWindowPos(ImVec2(16.0f, 16.0f));
        ImGui::SetNextWindowSize(ImVec2(300.0f, 200.0f));
        ImGui::Begin("S");
        ImGui::Button("A");
        if (frame == 0)
        {
            a_min = ImGui::GetItemRectMin();
            a_max = ImGui::GetItemRectMax();
        }
        const int set_a = ImGui::SetItemKeyOwner(ImGuiKey_S) ? 1 : 0;
        if (step.lock && ImGui::IsItemHovered())
            ImGui::SetKeyOwner(ImGuiKey_S, ImGui::GetItemID(), ImGuiInputFlags_LockThisFrame);
        ImGui::Button("B");
        if (frame == 0)
        {
            b_min = ImGui::GetItemRectMin();
            b_max = ImGui::GetItemRectMax();
        }
        const int set_b = ImGui::SetItemKeyOwner(ImGuiKey_S) ? 1 : 0;
        if (step.lock && ImGui::IsItemHovered())
            ImGui::SetKeyOwner(ImGuiKey_S, ImGui::GetItemID(), ImGuiInputFlags_LockThisFrame);
        printf("frame %d\n", frame);
        dump("  after", set_a, set_b);
        ImGui::End();
        ImGui::Render();
    }
    ImGui::DestroyContext();
    return 0;
}
