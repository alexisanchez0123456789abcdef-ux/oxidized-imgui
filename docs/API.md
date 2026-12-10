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
| present in the crate as `pub fn <snake_case>` | **377** |
| **coverage** | **100 %** |
| missing | 0 |

Note that this counts **names**, not quality. Most of them are verified byte for byte against the
reference; the ones that exist only so ported code compiles (viewports, the allocator, the demo
windows, the global context and the keyboard navigation getters) are listed by name in `docs/USO.md`,
which is the file to read before trusting a rewrite. Keeping the name is deliberate: a missing
declaration would fail the port at compile time, while a stub that says what it does not do fails it
at run time with a reason.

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
**377 of 377 = 100 %**, measured by `rust/tools/progress/api-coverage.ps1`, which lives in the
repository so the figure can be reproduced. It exits non zero when anything is missing.

### What that number means, and what it does not

It means **every declaration in `imgui.h` has a counterpart the crate exposes**. It does not mean
every one of them behaves like the reference, and pretending otherwise would be the worst thing
this document could do.

The functions fall in three groups:

| group | how many | what they do |
| --- | --- | --- |
| faithful | most | ported and verified against the C++ original, vertex by vertex in the 198 conformance scenarios |
| subset | ~40 | ported, with the part of the reference they do not cover written in their own documentation: dockspace without a node tree, columns without dragging, multi-select without keyboard, pickers without a wheel, links without an underline |
| declared | ~30 | they cannot do anything here, because there is no platform backend, no keyboard navigation, no allocator and no demo windows. They return null or do nothing, and each one says why |

The third group is the one to look at before trusting a rewrite: `GetMainViewport`, `GetPlatformIO`,
`MemAlloc`, `ShowDemoWindow` and their neighbours exist so ported code compiles, not because the
feature is there. `docs/USO.md` lists them by name.

## Los 110 huecos, por bloque

Mapa completo, generado comparando las 377 declaraciones de `imgui.h` con los `pub fn` del crate:

| bloque | cuantas | ejemplos | se puede hacer |
| --- | --- | --- | --- |
| **Viewport y plataforma** | 15 | `GetPlatformIO`, `FindViewportByPlatformHandle`, `MemAlloc`, `CreateContext` | no sin backend de ventana |
| **Demo y debug** | 4 | `ShowDemoWindow` | si, pero son ~2500 lineas de C++ |
| **Foco e item** | 17 | `SetTabItemClosed`, `IsKeyChordPressed`, `IsItemKeyOwner` | requiere navegacion por teclado |
| **Popups y menus** | 7 | `BeginMainMenuBar`, `BeginPopupModal`, `Combo`, `ListBox` | si, con menus y combo propios |
| **Arboles** | 5 | `TreeNodeEx`, `TreePush`, `TreeNodeGetOpen` | si, sobre el `tree_node` que ya existe |
| **Scroll** | 8 | `SetScrollX/Y`, `SetScrollHereX/Y`, `SetScrollFromPosX/Y` | si, con el scroll que ya existe |
| **Texto** | 6 | `TextColoredV`, `TextWrappedV`, `TextLink`, `Value` | si, sobre `text_v` |
| **Estilo** | 6 | `StyleColorsDark/Light/Classic`, `ShowStyleEditor` | si, son tablas de colores |
| **Slider vertical** | 3 | `VSliderFloat/Int/Scalar` | **hechos como horizontales**, con la diferencia escrita |
| **Tablas** | 2 | `TableSetBgColor`, `TableAngledHeadersRow` | si |
| **SetNext*** | 6 | `SetNextItemShortcut`, `SetNextItemStorageID`, `SetNextWindowClass` | depende de la maquinaria que falte |
| **Drag and drop** | 1 | `SetDragDropPayload` | si, ampliando el payload |
| **Fuentes** | 2 | `GetFontBaked`, `ShowFontSelector` | si |
| **Otros** | 17 | `Render`, `GetDrawData`, `SetTooltip`, `Shortcut`, `TabItemButton` | mixto |

**Lo que mas valor tiene para reescribir software cerrado**: los bloques de **arboles, scroll, texto, estilo y tablas** son **35 funciones** que se pueden hacer sobre maquinaria ya verificada, sin tocar el motor. El de **foco e item** (17) necesita navegacion por teclado, que es una pieza entera.

> La tabla de arriba es el **plan** con el que se empezo el port y esta desfasada: casi todo lo que
> lista ya esta hecho. El estado medido de hoy —cobertura 377/377, goldens 198, tests 323, y **las 7
> funciones que siguen siendo no-ops** con su razon una por una— esta en
> [`docs/BALANCE.md`](BALANCE.md).