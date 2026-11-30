# Como usar Oxidized-ImGui

Esto es una reimplementacion de Dear ImGui en Rust puro. Sirve para dos cosas: **reescribir un proyecto que ya usa ImGui** sin
aprender otra API, y **clonar una aplicacion de codigo cerrado** reconstruyendo su interfaz llamada por llamada.

## Que hay y que no

| | estado |
| --- | --- |
| La API de `imgui.h` | **261 de 377 funciones (69.2 %)** |
| Los widgets con maquinaria completa | ventanas, botones, texto, inputs, sliders, drags, tablas, menus, popups, tooltips, listas, arboles, columnas, color, drag and drop, multi-select |
| El arbol de referencia | la rama **`docking`** de Dear ImGui 1.93.1 |
| Verificacion | **192 escenarios** dibujados trama a trama contra el C++ original, vertex a vertex |
| Rasterizador | `oxidized-imgui-soft`, sin dependencias |
| Backend de ventana | **no incluido**: el rasterizador entrega un buffer y la ventana lo copia |

## Que significa "verificado"

Cada escenario del arnes dibuja **la misma secuencia de llamadas** en el C++ original y en este crate, y compara el resultado
completo: cada vertice, cada `uv`, cada color, cada comando de dibujo con su rectangulo de recorte, y el valor de cada variable
despues de cada trama. **No es una comparacion visual**: es byte a byte.

Si algo no coincide, no entra. Los 192 escenarios en verde son la garantia de que lo portado se comporta **igual**, no parecido.

## Uso minimo

```toml
[dependencies]
oxidized-imgui = { path = "rust/crates/oxidized-imgui" }
oxidized-imgui-soft = { path = "rust/crates/oxidized-imgui-soft" }
```

```rust
use oxidized_imgui::{Context, Vec2};
use oxidized_imgui_soft::{Rasterizer, Texture};

let mut ctx = Context::new();
ctx.begin_frame();
ctx.begin_window_ex("Hola", Some(Vec2 { x: 16.0, y: 16.0 }), Some(Vec2 { x: 288.0, y: 168.0 }), true);
ctx.text("Oxidized-ImGui");
if ctx.button("Pulsar") {
    // ...
}
ctx.end_window();

let list = ctx.draw_list();
let mut target = Rasterizer::new(320, 200);
target.clear(0xFF20_2020);
target.render(list.vertices(), list.indices(), &list.cmd_buffer, &Texture::solid(1, 1, 0xFFFF_FFFF));
// `target.pixels()` son 320x200 colores 0xAABBGGRR listos para copiar a una ventana.
```

Hay un ejemplo **que se ejecuta** en `rust/crates/oxidized-imgui-soft/examples/frame.rs`:

```
cargo run -p oxidized-imgui-soft --example frame
```

Escribe un PPM en el directorio temporal, sin necesitar pantalla ni dependencias.

## Como migrar un proyecto que ya usa ImGui

La superficie de compatibilidad imita `imgui.h` **deliberadamente**, con nombres parecidos y el mismo orden de llamadas. La
migracion es, en la mayoria de los casos:

1. cambiar `ImGui::` por el metodo del contexto (`ctx.`),
2. cambiar `&valor` por `&mut valor` en los widgets,
3. sustituir `Begin/End` por `begin`/`end`.

Lo que **no** es identico:

- no hay contexto global implicito: `Context::new()` y se pasa por referencia;
- no hay `va_list`: lo que en C++ es `TextV` aqui es `text_v(&str)` con el texto ya formateado;
- los punteros (`GetPlatformIO`, `GetAllocatorFunctions`, `MemAlloc`) no existen porque no hay asignador propio que exponer.

## Fidelidad, llamada por llamada

Cada funcion portada lleva en su documentacion **que parte del reference no cubre**. Algunos ejemplos reales:

| funcion | lo que el port hace | lo que el reference hace ademas |
| --- | --- | --- |
| `dockspace` | reserva el rectangulo y devuelve el id | arbol de nodos con tabs y splitters |
| `columns` | reparte el ancho en columnas iguales | bordes arrastrables y anchos minimos |
| `color_picker` | muestra + un slider por canal | rueda de color y barra de alfa |
| `multi_select` | seleccion por clic | teclado, rango y caja |
| `log_to_file` | acumula y devuelve el texto | abre el fichero y escribe |
| `is_window_docked` | lee el nodo real de la ventana | idem, con arbol |

**Eso no es relleno**: es la diferencia entre un port que se puede usar con confianza y uno que finge. Si una funcion no hace lo
que dice, esta escrito donde se lee.

## Cuanto falta

Faltan **116 funciones** de las 377 declaradas. Los bloques grandes que quedan:

- **viewports y plataforma** (`GetMainViewport`, `GetPlatformIO`, `FindViewportByID`) — necesitan el backend;
- **demo y debug** (`ShowDemoWindow`, `ShowMetricsWindow`, `DebugLog`) — ~16;
- **asignador** (`MemAlloc`, `GetAllocatorFunctions`) — no aplica sin asignador propio;
- **varios** getters de estado que el port no modela (foco de teclado, `IsItemEdited`, etc.).

Para reescribir codigo cerrado, la pregunta util no es "cuantas faltan" sino **"esta la que usa mi programa"**. Eso se responde
buscando en `docs/API.md`, que lista las 377 una por una con su estado.
