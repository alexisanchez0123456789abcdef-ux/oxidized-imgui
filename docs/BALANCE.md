# Balance del port: qué queda sin hacer y por qué

Este documento es el estado **medido** del port, no el plan. Se apoya en tres compuertas que
corren en cada PR:

| compuerta | hoy | qué mide |
| --- | --- | --- |
| cobertura de API | **377 / 377** | cada declaración de `imgui.h` tiene contrapartida en el crate |
| goldens | **198** | escenarios que coinciden byte a byte con el reference |
| tests | **323** | la suite del crate, incluidos los goldens |

La cobertura al 100 % **no** significa que todo haga algo: significa que todo existe. Lo que
falta de verdad son las **7 funciones que siguen siendo no-ops**, cada una con su razón.

## Las 7 que no hacen nada, y por qué

| función | por qué |
| --- | --- |
| `SetAllocatorFunctions` | el crate no tiene asignador que sustituir: en Rust la asignación no es un puntero a función que el usuario cambie. Portarlo sería envolver `GlobalAlloc`, no ImGui. |
| `SetStateStorage` | el reference guarda el estado de árboles y tablas en un `ImGuiStorage` que el usuario puede dar; el crate tiene ese estado en su propio `Context`. Es un cambio de diseño, no una función. |
| `SetNextWindowClass` | una clase de ventana existe para el docking y para asociar viewports; sin ninguno de los dos no hay nada que la lea, y el argumento del reference es un puntero a un struct de C++ que un crate Rust puro no puede leer sin riesgo. |
| `UpdatePlatformWindows` | recorre los viewports y llama al backend para mover/crear ventanas del sistema. Sin backend, no hay nada que llamar. |
| `RenderPlatformWindowsDefault` | lo mismo: pinta los viewports secundarios con el backend. |
| `DestroyPlatformWindows` | lo mismo. |
| `ShowDemoWindow` | son ~2500 líneas de C++ que usan **todo** el motor, incluidas piezas que el crate no tiene (tabs de la demo, draw data, la galería entera). Es un proyecto en sí, no una ronda. |

Tres de ellas (`UpdatePlatformWindows`, `RenderPlatformWindowsDefault`,
`DestroyPlatformWindows`) y `SetNextWindowClass` son **viewports**: en un crate puro sin backend
de ventana no hay nada que emular sin inventar una plataforma.

## Lo que queda abierto, con su medida

1. **`table_angled_headers` sin golden.** Lo que ya coincide: la banda (`y 68..111`, que eran los
   2 px del ángulo), el **clip de la tabla** en su propio comando, la **segunda pasada** de bordes con
   el clip del padre, el **orden** (contenido de la fila delante, bordes después) y la tabla de
   líneas del atlas en el fixture, y los **bordes con antialias en los extremos** (`54` índices
   contra `54`). Lo que falta, medido: el **camino de texto de las etiquetas** — el crate emite `77`
   vértices de glifo donde el reference emite `65`. `docs/TRASPASO.md` lleva la traza ronda a ronda.

   Estado pieza por pieza:

   | pieza | estado |
   | --- | --- |
   | banda `y 68..111` (eran los 2 px del ángulo) | hecho |
   | clip de la tabla en su propio comando | hecho |
   | segunda pasada de bordes con el clip del padre | hecho |
   | orden: fila delante, bordes después | hecho |
   | tabla de líneas del atlas en el fixture (46 filas) | hecho |
   | bordes con antialias en los extremos (`54 = 54`) | hecho |
   | color del quad de resaltado (`004a4747`) | hecho |
   | quads con antialias: sus 4 vertices coinciden | hecho |
   | camino de texto de las etiquetas | pendiente: medio pixel en x y `12` vertices de glifo de mas |

   Los tres terminos de la transformacion del texto estan medidos y descartados uno a uno: `work_min_x`
   (`73` en los dos), `align` (`(0.5, 0)`), la base del pivote, el desplazamiento `unit_right * padding.y`,
   la rotacion (`label_cos_a/sin_a`) y el truncado. Restar `0.5` al pivote hace coincidir 38 de los 64
   vertices de glifo, o sea que el medio pixel esta en un termino que aun no se ha medido lado a lado
   (`label_size`, o el propio `ShadeVertsTransformPos`).
2. **Letras sueltas en la ventana del ejemplo `panel`**: **cerrado, no era el port.** Son el
   escritorio visto a través del **marco translúcido de Windows 11**; `GetWindowRect` incluye el
   marco y la captura lo tomaba. Ampliando el borde se ve el marco y el contenido del área cliente
   limpio. Queda como mejora probada el volcado por filas (`copy_frame`), que empareja las filas del
   frame con las de la superficie en vez de copiar de corrido.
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
cargo test                            323 pruebas, 0 fallos
report.ps1 -Check                     PASS
api-coverage.ps1                      377 de 377, 0 ausentes
gen-golden.ps1                        los 198 escenarios coinciden byte a byte
```

El único fichero que cambia al regenerar el corpus es `progress_bar.glyphs.txt`, que se revierte
para no meter ruido.

**La meta, tal como estaba escrita —«portar de verdad las 35 funciones que siguen siendo no-ops»—
no se alcanzó.** Se bajó de 35 a **7**; de esas 7, seis no son portables sin backend o son cambios de
diseño (ver la tabla de arriba) y `ShowDemoWindow` es un proyecto. `EndDragDropTarget`, que estaba en esa
lista, **sí se portó** (con dos tests) y por eso la cuenta bajó de 8 a 7. Lo que queda abierto y medido:
el medio píxel del texto del encabezado inclinado y 12 de sus vértices de glifo.

## La barra de lenguajes de GitHub

GitHub publica qué porcentaje del repositorio es cada lenguaje. Hoy marca **100 % Rust**; antes de las
reglas de abajo marcaba 77,7 % Rust y 20,7 % C++. Esto es lo que queda fuera y por qué:

- **el árbol de Dear ImGui no cuenta**: `imgui*.cpp`, los `imstb_*`, `backends/`, `examples/` y
  `misc/` están marcados `linguist-vendored`. Son el oráculo contra el que se compara, no el producto;
- **el arnés de pruebas tampoco**: `/rust/tools/**`, y además sus 82 fuentes y scripts uno por uno. Es
  C++ a propósito —compila el reference y saca los valores que los tests afirman— y son 12.011 líneas
  con 202 escenarios: sin esa marca, GitHub leería que una quinta parte del proyecto es C++;
- **lo generado tampoco**: `docs/progress.json` (lo escribe la compuerta de progreso) y
  `rust/Cargo.lock` (lo escribe cargo). No los ha escrito nadie a mano.

Ninguna de esas marcas toca el crate: `rust/crates/` no aparece en ninguna lista, así que lo que
cuenta como Rust es lo que se escribe a mano en el port. Y lo que queda en la barra es exactamente
eso: los workflows YAML y los `Cargo.toml` no salen porque Linguist los clasifica como datos, no como
código.

### Lo que tardó, y cuánto

Los atributos se aplicaron el **9 de diciembre de 2026** (#559 a #562, todos en `master`). GitHub
recalcula las estadísticas de lenguaje de forma **asíncrona**, y el resultado tardó en publicarse
alrededor de **una hora y media** y cinco pushes. La medición final, con
`GET /repos/.../languages`:

```json
{"Rust": 2008482}
```

Es decir, **100 % Rust**: el C++ desapareció por completo de la estadística. Nótese que el cálculo
propio de arriba daba 97,3 % porque contaba los `workflows` YAML y los `Cargo.toml`; GitHub los
clasifica como datos y no los incluye, de ahí la diferencia.

La portada del repositorio, en cambio, sirve ese bloque desde otra caché más lenta y puede seguir
mostrando el 77,7 % un rato después de que la API ya esté bien.

Lo que hace fe mientras tanto es lo que se puede recontar: la medición de arriba y `git check-attr`
sobre `rust/tools/**` (marcado) y `rust/crates/**` (sin marcar).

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
