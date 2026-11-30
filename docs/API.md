# API coverage: how much of ImGui exists here

The goal of this project is that Oxidized ImGui **is** an ImGui written in Rust: same names, same
argument order, same behaviour. Code written against `imgui.h` should compile here, and where it does
not it should fail **at compile time**, not draw nothing.

This file records the measurement and the plan. It is not generated: it is edited when the numbers
move, and the commands to re-measure are at the bottom.

## The number

Measured against `imgui.h` at the pinned reference, which is now the upstream `docking` branch (`1.93.1`, number 19310); that branch declares fifteen functions more than master, all of them the docking entry points.

| | |
| --- | --- |
| public functions declared in `namespace ImGui` | **377** |
| present in the crate as `pub fn <snake_case>` | **214** |
| **coverage** | **56.8 %** |
| missing | 163 |

Note that this counts **names**, not quality: the 129 that are present are the ones with goldens and
tests behind them, and they are verified byte for byte. A name being absent is the honest state — an
alias that silently did nothing would be worse.

## What is missing, by area

Orientative: a function can match more than one row.

| area | missing |
| --- | --- |
| getters and small helpers (`Get*`, `Is*`, `Set*`, `Push*`, `Pop*`) | ~119 |
| assorted widgets (`Begin`, `End`, `Input*N`, `ListBox`, `BulletText`…) | ~56 |
| debug and log (`ShowDemoWindow`, `ShowMetricsWindow`, `Log*`…) | 14 |
| drag widgets (`DragFloat`, `DragInt`, `DragScalar` and the N variants) | 12 |
| popups and modals | 9 |
| colour widgets (`ColorEdit*`, `ColorPicker*`, `ColorConvert*`) | 8 |
| drag and drop | 7 |
| columns | 6 |
| lifecycle (`CreateContext`, `DestroyContext`, `NewFrame`, `Render`…) | 5 |
| menus, multi-select, combo, table variants | ~7 |

## The compatibility surface

`crates/oxidized-imgui/src/compat.rs` exposes the ImGui spelling as a trait, so the crate keeps its
own names and callers can write upstream code:

```rust
use oxidized_imgui::compat::ImGui;

ctx.new_frame();
ctx.begin("Hello");
ctx.text("Hello from Rust");
ctx.end();
ctx.end_frame();
```

Most widgets already carry the upstream name on `Context` itself (`text`, `button`, `checkbox`,
`selectable`, `separator`, `progress_bar`, `slider_float`, `begin_table`, …), so the trait only adds
what differs. `examples/hello_compat.rs` is the same frame as `examples/hello.rs` written through
that surface, and it produces **the same 300 triangles**.

## Plan, by value rather than by count

1. **Lifecycle and the aliases that already work** — done for the frame bracket and the window pair.
2. **Getters and small helpers** (~119): most are one-liners over state the crate already keeps.
3. **Widget variants that reuse ported machinery** (~56): `Input*N`, `ListBox`, `BulletText`, `LabelText`.
4. **Drag widgets** (12): the slider scalar machinery is ported and verified; these are its variants.
5. **New machinery** (popups, menus, drag and drop, multi-select, columns): ~24 functions, the
   expensive block, because each needs its own state and its own goldens.
6. **Debug and demo windows** (14): `ShowDemoWindow` is `imgui_demo.cpp`, about eleven thousand lines
   that the port has not started; it is the largest single item and the least useful for an
   application.

## How to re-measure

```powershell
# count the public API the reference declares
(Select-String -Path imgui.h -Pattern 'IMGUI_API' | Measure-Object).Count

# count the names the crate exposes
Get-ChildItem rust\crates\oxidized-imgui\src -Recurse -Filter *.rs |
  Select-String -Pattern 'pub fn ' | Measure-Object
```

Those two counts are not the coverage on their own — names have to be matched one to one, PascalCase
to snake_case — but they are the numbers that move first.

### Metric caveat

The counter converts `PascalCase` to `snake_case` by inserting an underscore before every capital that follows a
lowercase letter. That splits acronym runs wrongly: `ColorConvertRGBtoHSV` becomes `color_convert_rgbto_hsv`,
while the crate spells it `color_convert_rgb_to_hsv`. Four functions (`ColorConvertRGBtoHSV`, `ColorConvertHSVtoRGB`
and the two `ColorConvert*` packing ones) are therefore counted as missing while they exist, so the real figure is
**218 of 377 = 57.8 %**.
