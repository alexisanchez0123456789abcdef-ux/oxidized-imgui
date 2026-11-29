// filter_probe: ImGuiTextFilter on fixed expressions and texts, so the Rust port can be compared byte for
// byte.
#include "imgui.h"
#include "imgui_internal.h"
#include <stdio.h>

static void run(const char* filter, const char* text)
{
    ImGuiTextFilter f(filter);
    printf("%s | %s -> %d\n", filter, text, f.PassFilter(text) ? 1 : 0);
}

int main()
{
    ImGui::CreateContext();
    run("abc", "abc");
    run("abc", "xabcx");
    run("abc", "ab");
    run("ABC", "xxabcxx");
    run("abc def", "abc def");
    run("abc def", "abc x");
    run("abc -def", "abc");
    run("abc -def", "abc def");
    run("-def", "anything");
    run("-def", "definitely");
    run("abc,def", "def");
    run("abc,def", "defghi");
    run("abc def,ghi", "ghi");
    run("abc def,ghi", "abc");
    run("\"abc def\"", "xx abc def yy");
    run("\"abc def\"", "abc");
    run("", "anything");
    run("   ", "anything");
    run("abc,", "abc");
    run("a b,c", "a b");
    run("a b,c", "c");
    ImGui::DestroyContext();
    return 0;
}