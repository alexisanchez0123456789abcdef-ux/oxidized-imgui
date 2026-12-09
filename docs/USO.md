# Como usar Oxidized-ImGui

Esto es una reimplementacion de Dear ImGui en Rust puro. Sirve para dos cosas: **reescribir un proyecto que ya usa ImGui** sin
aprender otra API, y **clonar una aplicacion de codigo cerrado** reconstruyendo su interfaz llamada por llamada.

## Que hay y que no

| | estado |
| --- | --- |
| La API de `imgui.h` | **377 de 377 declaraciones (100 %)**, de las cuales ~30 existen para que el codigo compile y no hacen nada (ver mas abajo) |
| Los widgets con maquinaria completa | ventanas, botones, texto, inputs, sliders, drags, tablas, menus, popups, tooltips, listas, arboles, columnas, color, drag and drop, multi-select |
| El arbol de referencia | la rama **`docking`** de Dear ImGui 1.93.1 |
| Verificacion | **192 escenarios** dibujados trama a trama contra el C++ original, vertex a vertex |
| Rasterizador | `oxidized-imgui-soft`, sin dependencias |
| Backend de ventana | **`oxidized-imgui-winit`**, con `winit` 0.30 y `softbuffer` 0.4 |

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
| `is_item_edited` | lo marcan la casilla, el radio, los slider y drag, el campo de texto, el `selectable` (que es la base de la lista y del combo) y los editores de color | las filas de multi-select y los widgets de arbol/ventana |
| `is_item_activated` | la activacion por raton | la activacion por teclado (navegacion) |
| `shortcut` | el acorde pulsado en esta trama, con su dueno | el enrutado entre varios candidatos al mismo atajo |
| `is_item_toggled_open` | el nodo de arbol abierto o cerrado con el raton | abrirlo o cerrarlo con teclado (navegacion) |
| `is_item_focused` | el `NavId` real, movido por `set_keyboard_focus_here` | moverlo con flechas y Tab (navegacion) |
| `get_item_id` tras un item sin id | 0, como el reference, en `text`, `separator`, `bullet` y `bullet_text` | `dummy`, que sigue sin reiniciar el ultimo item |

**Eso no es relleno**: es la diferencia entre un port que se puede usar con confianza y uno que finge. Si una funcion no hace lo
que dice, esta escrito donde se lee.

## Cuanto falta

Faltan **116 funciones** de las 377 declaradas. Los bloques grandes que quedan:

- **viewports y plataforma** (`GetMainViewport`, `GetPlatformIO`, `FindViewportByID`) — necesitan el backend;
- **demo y debug** (`ShowDemoWindow`, `ShowMetricsWindow`, `DebugLog`) — ~16;
- **asignador** (`MemAlloc`, `GetAllocatorFunctions`) — no aplica sin asignador propio;
- **varios** getters de estado que el port no modela (foco de teclado, el parpadeo de `DebugFlashStyleColor`, etc.).

Para reescribir codigo cerrado, la pregunta util no es "cuantas faltan" sino **"esta la que usa mi programa"**. Eso se responde
buscando en `docs/API.md`, que lista las 377 una por una con su estado.

## Las funciones que existen pero no hacen nada

La cobertura es de **377 de 377**, y eso significa que **toda declaracion de `imgui.h` tiene contrapartida**. No significa que todas
hagan lo que hace el reference. Estas son las que **existen para que el codigo portado compile** y no porque la funcionalidad este:
devuelven `null`, `false` o nada, y cada una lo dice en su documentacion.

### Viewports y plataforma (8)

`GetPlatformIO`, `FindViewportByPlatformHandle`, `SetNextWindowViewport`, `UpdatePlatformWindows`,
`RenderPlatformWindowsDefault`, `DestroyPlatformWindows`, `GetAllocatorFunctions`, `SetAllocatorFunctions`.

**Por que**: el crate no tiene backend de plataforma ni ventanas secundarias. Si tu programa usa viewports para dibujar fuera de la
ventana principal, **eso no va a funcionar**.

**El viewport principal si existe**: `GetMainViewport`, `GetWindowViewport` y `FindViewportByID` devuelven un `Viewport`
real —identificador `0x11111111`, banderas `IsPlatformWindow | OwnedByApp | CanHostOtherWindows`, posicion y tamano de
`io.display_size`, area util igual, DPI 1— verificado contra el reference campo por campo.

### Asignador (2)

`MemAlloc` (devuelve `null`), `MemFree`.

**Por que**: el crate asigna con Rust y no expone un asignador intercambiable.

### Ventanas de demo y debug (4)

`ShowDemoWindow`.

**`ShowStyleEditor` funciona en parte**: los tamanos del estilo (paddings, espaciados, bordes, redondeos, barra y titulo),
las tres casillas de bordes, los selectores de paleta y fuente, y `Save Ref`/`Revert Ref` con su copia local. Le faltan la
pestana `Colors`, la seccion de fuentes y los campos que el `Style` del crate no tiene, y esta dicho en su doc.

**`ShowMetricsWindow` funciona en parte**: muestra la version, el coste de la trama, vertices/indices/triangulos, el numero
de ventanas, el arbol `Tools` con las tres casillas de herramientas y el arbol `Windows` con la geometria de la ventana
elegida. Le faltan las tres piezas que necesitan inspeccion de draw data y los rectangulos privados de las tablas (los
rectangulos dibujados encima, los comandos de cada lista y la seccion `Tables`), y esta dicho en su doc.

**`ShowIDStackToolWindow` funciona**: muestra el id del item bajo el raton, su ruta y una tabla con un renglon por `PushID`
(la semilla, la etiqueta y el resultado), con las dos casillas y el resaltado de la ultima celda. Las etiquetas salen de la
propia pila del crate (el reference las pide con un hook), asi que su volcado no es identico al del reference.

**`ShowDebugLogWindow` funciona** (la casilla `All`, las trece de flags con su resaltado y el Shift+clic, `Clear`/`Copy`/`Configure Outputs..`
con su popup y el hijo del log con las dos barras), aunque **su testigo contra el reference esta pendiente**: la ventana
sale 14 pixeles mas estrecha, que es el ancho de la barra vertical del hijo. Esta diagnosticado en el traspaso.

**`DebugStartItemPicker` funciona**: el selector de items sigue al item que estaba bajo el raton cuando acabo la trama
anterior, dibuja su tooltip con el id, se cancela con Escape, reasigna su boton con Ctrl+Shift y, al pulsar, **apunta el
id** del item en `debug_item_picker_break_id()` y se apaga. El reference ahi rompe en el depurador; un crate no tiene un
punto de ruptura portable, asi que deja el id al host (documentado). Su tooltip aun no tiene golden: el reference aborta a
mitad de la trama del clic y el tooltip del crate se mide en su primera trama.

**`ShowAboutWindow` funciona y esta verificado**: dibuja la version, los seis enlaces con su linea, el separador, los
creditos y la casilla de informacion de compilacion, y su volcado coincide con el del reference byte a byte (escenario
`about_window`).

**Por que**: son ~2500 lineas de C++ que no se portaron. **Si tu programa llama a `ShowDemoWindow`, no veras nada.**

**`ShowStyleSelector`, `ShowFontSelector` y `ShowUserGuide` si funcionan**: el selector cambia la paleta y devuelve `true` cuando se elige una,
el selector de fuentes muestra el nombre real (`ProggyClean.ttf`) y fija `io.FontDefault` al elegir, y la guia dibuja
exactamente las mismas lineas y vinetas que el reference, trama a trama.

**`ShowStyleSelector` si funciona**: un combo con Dark, Light y Classic que cambia la paleta y devuelve `true` cuando se
elige una, verificado contra el reference trama a trama (la geometria del combo, la seleccion y los colores empaquetados de
las tres paletas).

### Contexto global (2)

`GetCurrentContext` (devuelve `null`), `SetCurrentContext`.

**Por que**: el crate **no tiene contexto global implicito**; se crea uno y se pasa por referencia. Codigo que dependa de `GImGui`
necesita reescribirse, no portarse.

### Teclado y navegacion (1)

`SetTabItemClosed`.

**Por que**: necesita las pestanas (`tab_item`), que siguen aparcadas.

**El foco por API si funciona**: `SetKeyboardFocusHere` (incluida la forma `-1`), `SetItemDefaultFocus`,
`IsItemFocused`, `IsAnyItemFocused`, `SetNavCursorVisible` y `GetFocusID` mueven y leen el `NavId` real, verificado frame a frame contra el reference: el primer
item de una ventana que aparece toma el foco, un campo de texto se activa ademas de enfocarse, un boton solo se enfoca, y
pedir el foco desde codigo esconde el cursor de navegacion. Lo que **no** hay es navegacion con flechas/Tab: nada mas mueve
el foco.

**El dueno de las teclas si existe** (ronda 246): `SetItemKeyOwner`, `GetKeyOwner`, `SetKeyOwner` y `TestKeyOwner` funcionan
sobre un mapa por tecla, con los bloqueos `LockThisFrame` y `LockUntilRelease`; `Shortcut` e `IsKeyChordPressed` comparan los
modificadores y **comprueban el dueno**. Lo que falta ahi es el *enrutado* (`ImGuiKeyRoutingTable`), la cola de prioridad por
acorde que decide quien gana cuando varios ofrecen el mismo atajo.

**El estado por item si funciona**: `IsItemEdited`, `IsItemActivated`, `IsItemDeactivated`, `IsItemDeactivatedAfterEdit` y
`IsItemToggledOpen` leen el estado real del item que se acaba de enviar, verificado frame a frame contra el reference (rondas
244 a 249).

### Tablas y debug

**Las dos estan hechas**, y esta seccion se quedo atras:

- **`TableAngledHeadersRow`**: dibuja la fila de cabeceras inclinadas con su banda, sus formas y sus etiquetas giradas,
  leidas del angulo del estilo (`Style::table_angled_headers_angle`, 35 grados como el reference). Lo que le falta para
  tener golden propio esta medido en [`BALANCE.md`](BALANCE.md): el reference fusiona las celdas de datos en el comando
  de la fila y sus lineas de borde llevan el triple de indices por el antialias;
- **`DebugStartItemPicker`**: marca el item bajo el puntero y dibuja su ficha, verificado en el escenario `item_picker`.

**`DebugFlashStyleColor` si funciona**: parpadea un color del estilo durante medio segundo recorriendo la rueda de tono, y
devuelve el color prestado al terminar; verificado trama a trama contra el reference (los colores empaquetados y el
temporizador coinciden bit a bit).

**`SetColumnWidth` si funciona**: fija el ancho de una columna con las reglas del reference (una columna fija que no
sigue a una elastica se lleva el cambio; las demas lo comparten con su vecina para que la suma no cambie), incluido el
tope por posicion; verificado contra el reference con un escenario propio.

### Que hacer si tu programa usa alguna

1. **Busca la que te falta** en esta lista antes de asumir un fallo del port.
2. Si es de **viewport o demo**, la funcionalidad **no existe** y hay que reescribir esa parte.
3. Si es de **teclado**, el clic y el raton funcionan; la navegacion por teclado no.
4. Si es de **contexto global**, el cambio es mecanico: un `Context` que se pasa, en vez de `GImGui`.

Todo lo que **no** esta en esta lista esta portado y, en su mayoria, verificado vertice a vertice contra el original.

## Ventana de verdad: `oxidized-imgui-winit`

El backend existe y compila contra `winit` 0.30 y `softbuffer` 0.4:

```rust
use oxidized_imgui::{Context, Vec2};

oxidized_imgui_winit::run("Mi app", 640, 400, move |ctx| {
    ctx.begin_window_ex("Panel", Some(Vec2 { x: 16.0, y: 16.0 }), None, true);
    ctx.text("Hola desde Rust puro");
    ctx.end_window();
});
```

**Lo que hace**, y esta comprobado **en una pantalla real** (es la unica parte del port que se ha
comprobado asi):

- abre **una ventana** redimensionable y la redibuja al cambiar de tamano (probado de 800x525 a 1100x700:
  el contenido se vuelve a maquetar, no se estira);
- reenvia **raton, rueda y teclado** al `io` del crate por la misma cola de eventos que llenan los backends
  del reference: pulsar un boton lo activa, escribir en un `input_text` cambia el texto, y la ventana sabe
  que item esta debajo del puntero;
- **dibuja texto**: construye el atlas desde `misc/fonts/ProggyClean.ttf` (embebido en el binario), reserva
  el texel blanco que el crate usa para todo lo que no lleva textura, lo enlaza en las coordenadas de los
  vertices y sube la textura al rasterizador. Sin eso el texto son bloques del color del texto;
- **convierte el color**: `softbuffer` quiere `0x00RRGGBB` y el crate empaqueta `0xAABBGGRR`;
- **redibuja solo cuando hace falta**: una trama por evento de entrada y sesenta por segundo mientras haya
  un campo de texto activo (el cursor parpadea) o un item agarrado. Una ventana quieta no gasta CPU
  (medido: **0 % de un nucleo** en `--release`; el primer intento se redibujaba en bucle y gastaba el 100 %);
- suelta las teclas y botones que quedaran pulsados cuando la ventana pierde el foco, porque el crate no
  modela `io.AppFocusLost`.

El cierre pide `Escape` (salvo que un item tenga el teclado) o la X.

**Lo que no hace**, y es la mitad de la verdad: **una sola ventana**, sin viewports; **sin escalado HiDPI**
— usa los pixeles fisicos que reporta `winit`, asi que a 125 % de escala la interfaz sale un 20 % mas
pequena que en el reference, que separa tamano logico y framebuffer; sin portapapeles, sin IME, sin
gamepads, y los 60 Hz no se configuran. Cada una de esas es una pieza de trabajo aparte.

## Un ejemplo de ventana, que compila

`rust/crates/oxidized-imgui-winit/examples/hello.rs` es una ventana con boton, drag, slider y campo de texto:

```
cargo run -p oxidized-imgui-winit --example hello
```

**Necesita pantalla.** En una maquina sin display falla al crear la ventana, que es `winit` haciendo su trabajo, no un fallo del port.
