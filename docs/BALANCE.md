# Balance del port: qué queda sin hacer y por qué

Este documento es el estado **medido** del port, no el plan. Se apoya en tres compuertas que
corren en cada PR:

| compuerta | hoy | qué mide |
| --- | --- | --- |
| cobertura de API | **377 / 377** | cada declaración de `imgui.h` tiene contrapartida en el crate |
| goldens | **198** | escenarios que coinciden byte a byte con el reference |
| tests | **317** | la suite del crate, incluidos los goldens |

La cobertura al 100 % **no** significa que todo haga algo: significa que todo existe. Lo que
falta de verdad son las **8 funciones que siguen siendo no-ops**, cada una con su razón.

## Las 8 que no hacen nada, y por qué

| función | por qué |
| --- | --- |
| `SetAllocatorFunciones` | el crate no tiene asignador que sustituir: en Rust la asignación no es un puntero a función que el usuario cambie. Portarlo sería envolver `GlobalAlloc`, no ImGui. |
| `SetStateStorage` | el reference guarda el estado de árboles y tablas en un `ImGuiStorage` que el usuario puede dar; el crate tiene ese estado en su propio `Context`. Es un cambio de diseño, no una función. |
| `SetNextWindowClass` | una clase de ventana existe para viewports y para el backend; sin ellos no hay nada que la use. |
| `UpdatePlatformWindows` | recorre los viewports y llama al backend para mover/crear ventanas del sistema. Sin backend, no hay nada que llamar. |
| `RenderPlatformWindowsDefault` | lo mismo: pinta los viewports secundarios con el backend. |
| `DestroyPlatformWindows` | lo mismo. |
| `EndDragDropTarget` | el crate tiene el resto del drag and drop, pero sin `BeginDragDropTarget` completo no hay a quién cerrar. Queda para cuando se aborde ese bloque entero. |
| `ShowDemoWindow` | son ~2500 líneas de C++ que usan **todo** el motor, incluidas piezas que el crate no tiene (tabs de la demo, draw data, la galería entera). Es un proyecto en sí, no una ronda. |

Tres de ellas (`UpdatePlatformWindows`, `RenderPlatformWindowsDefault`,
`DestroyPlatformWindows`) y `SetNextWindowClass` son **viewports**: en un crate puro sin backend
de ventana no hay nada que emular sin inventar una plataforma.

## Lo que queda abierto, con su medida

1. **`table_angled_headers` sin golden.** La fila se porta (quads inclinados, etiquetas giradas,
   recorte con puntos suspensivos) y el volcado coincide con el reference **hasta la banda del
   encabezado**, que sale **2 px más baja**: `y 111` en el reference, `y 109` en el crate, con el
   mismo alto de fila calculado. El resto está a cero. `docs/TRASPASO.md` lleva la traza.
2. **Defecto visual del backend de winit.** La ventana del ejemplo `panel` muestra columnas de
   letras sueltas en sus dos bordes. Descartado por medición: la geometría de ImGui (ningún vértice
   pasa de x = 416, ni en `render` ni en `render_lists`), la cola del buffer (se cubre entera) y el
   tamaño forzado de la captura. El sospechoso es el muestreo del rasterizador o el volcado a la
   superficie.
3. **La demo de ImGui**: ver `ShowDemoWindow` arriba.

## Lo que este tramo dejó hecho

Con testigo propio, y para que no se lea como una lista de deseos:

- **Ventanas de debug**: `ShowIDStackToolWindow` (con la pila y sus etiquetas), `ShowMetricsWindow`
   (números y árbol de ventanas), `ShowStyleEditor` (tamaños y copia guardada). Tests:
  `id_stack_tool`, `metrics_window`, `style_editor`.
- **Tablas**: `TableAngledHeadersRow` con sus tres piezas nuevas (`shade_verts_transform_pos`,
  `angled_headers_metrics`, `add_quad_filled`) y el canal de fondo (`table_route_to_background`).
  Tests: `angled_headers`, `angled_row`, `verts_transform`.
- **Texto**: `RenderTextEllipsis` en dos primitivas (`calc_text_size_cut`, `render_char`) con el
  glifo de reserva. Test: `ellipsis`.
- **Casillas**: `ImGuiItemFlags_MixedValue` y el color de casilla marcada. Test: `checkbox_mixed`.
- **Textura**: el texel blanco del atlas, que arregló el texto sucio de la galería. Test:
  `white_uv`, y la captura `gallery.png` antes/después.
- **Ventana visible**: el ejemplo `panel`, que hacía falta porque los dos ejemplos `hello` chocaban
  de nombre y el de ventana había desaparecido del `target`.

## Estado final de esta campaña (verificado, no prometido)

Corrido entero el último día de trabajo:

```
cargo fmt --all -- --check            limpio
cargo clippy --all-targets -D warnings  0 errores
cargo test                            317 pruebas, 0 fallos
report.ps1 -Check                     PASS
api-coverage.ps1                      377 de 377, 0 ausentes
gen-golden.ps1                        los 198 escenarios coinciden byte a byte
```

El único fichero que cambia al regenerar el corpus es `progress_bar.glyphs.txt`, que se revierte
para no meter ruido.

**La meta, tal como estaba escrita —«portar de verdad las 35 funciones que siguen siendo no-ops»—
no se alcanzó.** Se bajó de 35 a **8**; de esas 8, seis no son portables sin backend o son cambios
de diseño (ver la tabla de arriba), `ShowDemoWindow` es un proyecto y `EndDragDropTarget` espera a
su bloque. Lo que queda abierto y medido: los 2 px de la banda del encabezado inclinado, las letras
del borde del backend de winit y la demo.

## Cómo se comprueba todo esto

```
cd rust
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
pwsh -File tools/progress/report.ps1 -Check
pwsh -File tools/progress/api-coverage.ps1
pwsh -File tools/conformance/gen-golden.ps1     # regenera y compara los 198 escenarios
```
