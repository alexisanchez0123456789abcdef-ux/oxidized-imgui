# Estado del proyecto

_Actualizado: 2026-11-26. Generado desde `docs/progress.json`: no editar a mano._

## Reescritura a Rust: **85.2 %**

Del trabajo de reimplementación, esto es lo que está hecho **y demostrado**. El total del proyecto, contando la infraestructura que lo verifica, va al 86.2 %.

Qué cuenta como hecho: solo lo que tiene una prueba que lo compara con el código C++ original.
Un cambio de estado sin evidencia no sube el porcentaje.

| Área | Peso | Avance |
| --- | ---: | ---: |
| Núcleo: contexto, IO, ventanas, identificadores, layout | 59 | 100 % |
| Listas de dibujo y primitivas | 18 | 100 % |
| Widgets | 41 | 98 % |
| Fuentes y texto | 13 | 77 % |
| Docking y viewports | 10 | 0 % |
| Backends y ejemplos | 8 | 0 % |
| Infraestructura de verificación (no es la reescritura) | 10 | 100 % |

## Verificado

- **Hash de identificadores (CRC32c, reinicio con ###)** — id::tests::hashes_match_oracle (12 vectores del oráculo)
- **Pila de identificadores (get/push/pop)** — context::tests::ids_nest_like_the_reference
- **Ventana con posición y tamaño explícitos, memoria entre frames** — golden window_layout
- **Cursor y avance de ítems (Dummy, SameLine, rects de ítem)** — golden window_layout + context::tests
- **Ratón: posición redondeada, delta, clic, release, doble clic** — golden io_mouse_events
- **Tiempo: DeltaTime y reloj interno (float, como la referencia)** — golden io_mouse_events (doble clic depende del reloj)
- **Ciclo de frame completo: el delta y el tiempo, los eventos de raton/teclado/texto, los resets de cada frame y las banderas de captura (WantCaptureMouse/WantCaptureKeyboard)** — escenarios frame_capture (nuevo: hover, pulsacion y suelta con las banderas por frame), io_mouse_events, io_keyboard_events, io_text_events y window_wheel (el reset del wheel por frame). Quedan fuera los asserts de depuracion del reference y la estructura DrawData (totales, display pos y framebuffer scale), que pertenecen al item render
- **Teclado: cola de eventos, duplicados, duraciones y modificadores** — golden io_keyboard_events
- **Teclado de texto: juego completo de ImGuiKey, cola de caracteres y repetición (delay/rate, DownDurationPrev)** — golden io_text_events (23 frames: cola, pulsación, repetición y suelta) + io::tests (5 casos)
- **Fondo de ventana y orden del recorte** — golden window_bg
- **Borde de ventana (marco alineado de dos anillos)** — golden window_border
- **Barra de título: banda, texto y orden de dibujo** — golden window_title
- **Iconos de ventana: flecha de colapso y cruz de cierre** — golden window_icons (flecha, cruz y texto desplazado por los iconos)
- **Iconos de ventana: hover, pulsación, colapso y cierre** — golden window_icons_states (14 estados: resalte, pulsado, soltar dentro y fuera, colapsada y expandida)
- **Arrastrar la ventana desde la flecha (umbral de arrastre y desplazamiento)** — golden window_icons_drag (8 estados con la posición de la ventana)
- **Trazo del borde agarrado: más grueso y en color separador, sobre el borde de la ventana** — golden window_resize_edges con lista de dibujo completa (29 776 bytes)
- **Doble clic en el tirador: ajusta la ventana a su contenido, con el mínimo aplicado** — golden window_resize_autofit (11 frames: clic simple y doble clic)
- **Cursor de redimensionado: flechas según el tirador, con la espera de 40 ms de los bordes** — golden window_resize_cursor (10 frames de cursor)
- **Tirador izquierdo y los cuatro bordes: el tamaño sale de la esquina opuesta fija** — golden window_resize_edges (16 frames: tamaño y posición)
- **Arrastrar el tirador de la esquina: el tamaño sale de la posición del ratón y su recorte** — golden window_resize_drag (10 frames con tamaño y posición)
- **Tiradores de redimensionado: el de abajo a la derecha siempre, el otro al pasar por encima, con sus tres colores** — golden window_resize_grips (8 frames: reposo, hover, pulsado y esquina izquierda)
- **Tamaño mínimo de ventana: recorta el tamaño pedido por API (32), con mínimo duro de 1 px para el auto-tamaño** — golden window_min_size (6 frames: 10, 31, 32, 120 y auto con tamaño pedido)
- **Barra por páginas: clic en la pista avanza una página, con Shift forzando la búsqueda absoluta** — golden window_scrollbar_page (16 frames: página, página otra vez, Shift y absoluto)
- **Barra de scroll horizontal: aparición, alto que quita al área interior, dibujo y arrastre** — golden window_hscrollbar (8 frames con contenido más ancho que la ventana)
- **Bloqueo de la ventana que rueda: el solapamiento no roba la rueda hasta superar el umbral** — golden window_wheel_lock (11 frames, dos ventanas solapadas 2 px)
- **Auto-tamaño con contenido cambiante: el tamaño sigue al contenido con un frame de retraso** — golden window_autosize_change (6 frames: encoger y crecer)
- **Auto-tamaño: la ventana toma el tamaño que pide su contenido** — golden window_autosize (6 frames con tamaño, área interior y contenido)
- **Rueda del ratón: paso de cinco tamaños de fuente y desplazamiento simétrico** — golden window_wheel (11 frames: dos muescas abajo, una arriba y media muesca)
- **Arrastrar el agarre y clicar la pista (búsqueda absoluta, con colores de hover y pulsado)** — golden window_scrollbar_drag (16 frames: hover, agarre, arrastre, clic en pista)
- **Barra de scroll vertical: aparición, ancho del área interior y dibujo del agarre** — golden window_scrollbar (5 frames con rectángulo de barra, área interior y volcado)
- **Scroll por API: máximo desde el contenido, desplazamiento del contenido y recorte** — golden window_scroll (10 frames con scroll, máximo, contenido y rectángulo interior)
- **Mover una ventana: arrastre desde la barra y desde el cuerpo, con recorte al salir de pantalla** — golden windows_move (15 estados con la posición de la ventana)
- **Pila de ventanas: orden de dibujo, hover entre ventanas, foco al hacer clic, foco por API (SetNextWindowFocus), colapso por API (SetNextWindowCollapsed) posición por API (SetWindowPos, truncada) y tamaño por API (SetWindowSize, truncado)** — goldens windows_order (9 frames con la lista de dibujo de cada ventana en orden), windows_focus (7 frames con SetNextWindowFocus sobre A y B) windows_collapse_api (5 frames: colapsar y expandir por API, con los ítems del cuerpo saltados) windows_set_pos (5 frames: mover por nombre y que la posición se mantenga), windows_set_collapsed, windows_set_focus y window_bg_alpha (fondo translúcido por SetNextWindowBgAlpha) y windows_set_size (5 frames: redimensionar por nombre y que el tamaño se mantenga)
- **Desplazamiento de índices por comando** — golden cmd_offsets
- **Cierre de ventana: recorte bajo la banda y limpieza de comandos** — goldens window_bg y window_title + sonda de comandos
- **Escena completa: ventana con título y botón, comparada entera** — golden scene_window_button
- **Pila de ventanas: colapso, scroll, foco, orden, auto-tamaño, las consultas de estado (IsWindowFocused/Hovered/Collapsed/Appearing) y SetNextWindowPos/Size con sus condiciones y restricciones** — escenarios windows_queries (foco, hover, colapso y aparicion), window_size_constraints (tamano pedido recortado a [min,max] y eje que se queda como estaba con un limite negativo), window_pos_cond (FirstUseEver solo mientras la ventana no tiene estado guardado), windows_focus, windows_set_focus, windows_order, windows_move, windows_collapse_api, windows_set_collapsed, windows_set_pos, windows_set_size, window_scroll*, window_wheel*, window_autosize*, window_min_size y window_resize_*
- **Grupos: BeginGroup/EndGroup guarda y restaura el estado del layout (cursor, extremos, borde de linea y altura) y el grupo entra como un solo item con la caja de todo su contenido** — golden group (dos frames: A, un grupo con B y C, y D detras; con el rectangulo del item del grupo y el cursor tras el)
- **AlignTextToFramePadding: el texto de la linea baja hasta donde iria la etiqueta de un widget con marco y la linea crece a su altura** — golden align_text_frame_padding (A, mismo renglon, alineacion y B: el texto baja 3 px y el renglon mide 19)
- **Layout completo: columnas, sangria y alineacion (Indent/Unindent, SameLine, SetCursorPos, Dummy, Spacing, el wrap de texto y la alineacion al marco)** — golden layout_indent (A, sangria por defecto + B, sin sangria + C, sangria de 10 + D y E) junto con text_wrapped, align_text_frame_padding, group y los escenarios de tablas; la API Columns quedo interna en upstream (1.90) y no cuenta
- **Pila de recorte y cortes de comando** — golden clip_stack
- **Persistencia de ajustes: la sección de ventanas de SaveIniSettingsToMemory (Pos, Size, Collapsed, el orden de creación y la fecha de sesión inyectable, y su lectura con LoadIniSettingsFromMemory verificada por ida y vuelta en el test ini_roundtrip)** — golden ini_save (dos ventanas con posición y tamaño) + context::tests::ini_settings_write_the_windows_and_the_session_date
- **Persistencia de ajustes: la sección de tablas del .ini (id de tabla y de columna, RefScale, SaveFlags y las filas Column)** — golden table_ini_save (tabla Hideable con la columna B oculta: [Table][0x1068B8CB,3], RefScale=13 y las tres filas Column con sus ids)
- **Estructuras con el layout exacto de C++** — draw_list::tests::layouts_match_reference
- **PrimRectUV con paridad exacta** — golden prim_rect_uv + prueba negativa
- **PrimRect con el UV del píxel blanco fijado** — golden prim_rect
- **Formas alineadas a píxel: AddRectFilled sin redondeo y AddLineH** — golden rect_filled y line_h
- **Relleno AA de rectángulo (miters)** — golden aa_rect
- **AA: rectángulo redondeado (arcos de esquina)** — golden aa_round_rect
- **AA: líneas de cualquier grosor** — golden aa_line
- **AA: trazos con la textura de líneas del atlas (remates AA, bisel recortado, trazo cerrado)** — golden aa_strokes + fixture aa_strokes.lineuvs.txt
- **AA: uniones en bisel (esquinas agudas)** — golden aa_bevel
- **AA: segmentación automática de arcos** — golden arc_steps (radios 1..14)
- **AA: puntos de bézier por subdivisión** — golden bezier_points
- **AA: trazado de polilínea (miters, extremos abiertos)** — golden aa_polyline
- **AA: trazo cerrado con trazo interior (bordes) y AddRect sin redondeo (atajo alineado a píxel y caída a polilínea)** — goldens aa_border y rect_stroke
- **AA: círculos** — golden aa_circles (14 círculos rellenos y contorneados bajo el corte arc-fast, con la tabla de segmentos cacheada y el radio mínimo con alfa)
- **Estilo: colores, redondeos y bordes por defecto** — golden style_defaults
- **Texto dibujado en la lista (geometría, sin UVs)** — golden text_draw (geometría; UVs omitidos por no ser reproducibles)
- **Texto con CpuFineClip: glifos descartados fuera del recorte y quads y UVs recortados en el borde** — golden text_clip (5 recortes, 4279 bytes, con UVs)
- **Cortes de comando y recorte por comando** — golden cmd_split (3 comandos: el clip que no cambia no parte, el que cambia sí, y el push/pop sin geometría se fusiona)
- **InvisibleButton: ítem del tamaño pedido que no dibuja nada pero hovera y pulsa al soltar** — golden invisible_button (4 frames con el valor de retorno y la lista sin geometría propia)
- **Botón: geometría, hover, estado activo y valor de retorno** — golden button
- **Botón dibujado: relleno por estado, etiqueta y UVs** — golden button_draw
- **Botón: reposo, hover y activo comparados** — golden button_states
- **Botón: borde de marco (FrameBorderSize)** — golden button_border
- **Label y checkbox: rectángulo y alternancia** — golden widgets_basic, spacing, new_line, indent, cursor_pos (GetCursorPos/SetCursorPos en coordenadas de ventana) cursor_pos_xy (SetCursorPosX/Y por eje) item_width (PushItemWidth/PopItemWidth con 0 = ancho por defecto) content_avail (área de contenido desde el cursor) style_color (PushStyleColor/PopStyleColor) style_var (PushStyleVar/PopStyleVar sobre FramePadding) style_var_alpha (la variable escalar Alpha) calc_text_size (CalcTextSize con la fuente actual) set_next_item_open (SetNextItemOpen sobre CollapsingHeader) close_current_popup (cierre diferido del popup) small_button (SmallButton sin relleno vertical) same_line_offset (SameLine con offset y espaciado) arrow_button (ArrowButton con la flecha centrada) rect_filled_aa (relleno AA fraccionario) y progress_bar_indeterminate (barra indeterminada)
- **BulletText: un solo ítem con el disco y el texto sangrado a FontSize + FramePadding.x*2** — golden bullet_text (dos entradas, con el rectángulo del ítem y la lista)
- **LabelText: valor en el ancho del ítem y etiqueta al lado con ItemInnerSpacing y FramePadding** — golden label_text (ítem con etiqueta y sin ella, con el rectángulo del ítem y la lista)
- **TextColored y TextDisabled: color explícito empaquetado con ColorConvertFloat4ToU32 y alfa del estilo** — golden text_colors (Text normal, TextColored en rojo, TextDisabled y Text después, con los colores en la lista)
- **ProgressBar: marco, parte rellena con PlotHistogram, overlay de porcentaje tras el relleno y ancho por defecto que llena el área de contenido** — golden progress_bar (4 barras: 25%, 75%, overlay propio y ancho por defecto, con el rectángulo del ítem y la lista)
- **Bullet: disco AA de FontSize*0.2, ítem cuadrado con el tamaño de la fuente y SameLine que sangra la entrada** — golden bullet (ítem, cursor tras el bullet y el texto en la misma línea, y lista completa)
- **BeginDisabled/EndDisabled: Style::Alpha por DisabledAlpha (0.6) en todos los colores y ítems que no hoveran ni pulsan** — golden disabled (4 frames: reposo, pulsación y suelta sobre el botón deshabilitado, y hover sobre el siguiente) y tests unitarios del empaquetado de color (ABGR, Style::Alpha y redondeo +0.5)
- **Separador: horizontal en layout vertical, vertical en la barra de menús, y SeparatorText con etiqueta entre dos líneas** — goldens separator (ítem, cursor y lista), separator_text (ítem, cursor y líneas con centro sesgado), separator_text_empty (una sola línea sin etiqueta) y menu_bar_separator (la forma vertical: alto de la línea de la barra)
- **Slider: región de agarre, arrastre y redondeo** — golden slider_basic
- **Campo de texto: marco, texto recortado al marco, la etiqueta a la derecha, cursor desde el clic y liberación al clicar fuera** — golden input_text (10 frames, 36202 bytes), input_text_label (campo inactivo con etiqueta visible) + input_text::tests (4 casos)
- **Edición por teclado: escribir, flechas, Home/End, Delete/Backspace, selección con Shift, resalte y scroll que sigue al cursor** — golden input_text_edit (21 frames, 123667 bytes)
- **Portapapeles y validación: Ctrl+A/C/X/V, Escape que revierte y Enter que aplica, con escritura en vivo al buffer del llamador** — golden input_text_clipboard (25 frames) + input_text::tests
- **Selección con el ratón (arrastre y doble clic por palabra) y deshacer/rehacer con la pila completa de stb_textedit** — golden input_text_mouse_undo (22 frames) + input_text::tests
- **Selectable: fila a todo el ancho, resalte por estado y clic** — golden selectable (8 frames, 38668 bytes)
- **Clic en una fila del popup: pulsación, cierre y foco del anfitrión** — golden popup_click (12 frames, 45697 bytes)
- **Combo desplegable: caja, flecha, popup colocado bajo la caja y filas** — golden combo (11 frames, 52130 bytes)
- **Cabecera colapsable: marco, flecha, hover/activo y alternar (etiqueta al soltar, flecha al pulsar)** — golden collapsing_header (12 frames, lista completa de 79125 bytes)
- **Nodos de árbol: fila estrecha, resaltado a todo el ancho, sangría y árbol anidado** — golden tree_node (13 frames, lista completa de 56344 bytes)
- **Región hija: lista de dibujo propia, recorte interior, borde en la lista del padre y avance del layout** — golden child_region (4 frames, dos listas cada uno, 22092 bytes)
- **Scroll de la región hija completo: barra en la lista del padre, rueda sobre la región y arrastre de su barra** — golden child_region (13 frames, dos listas, 122487 bytes)
- **Popup como ventana: lista propia, fondo de popup, medida en el primer frame y z-orden** — golden popup (10 frames, 48770 bytes)
- **Tooltip: ventana al ratón, sin ratón ni teclado, medida en el primer frame** — golden tooltip (6 frames, 19705 bytes)
- **Barra de menús: franja, recorte propio, layout horizontal y entradas** — golden menu_bar (5 frames, 23068 bytes)
- **Columnas de menú: anchos por columna acumulados en el frame y bloqueados desde el anterior, espaciado solo entre columnas que existen** — menu_columns::tests (6 casos) + golden submenu
- **Un submenú con filas de todos los anchos, su etiqueta y su atajo, y la marca de un ítem seleccionado en la columna de marca (trazo AA de tres puntos)** — golden submenu (11 frames, lista completa de 72305 bytes)
- **Tablas, primer corte: columnas fijas, filas que crecen con su contenido o con la altura mínima pedida, relleno y espaciado de celda, índices agrupados por columna como el splitter, cabeceras (banda TableHeaderBg, nombres en sus celdas y su fila contada por TableGetRowIndex), bandas alternas de RowBg, fondo de celda por TableSetBgColor, la rejilla interior de BordersInner, el borde exterior de BordersOuter con el atajo alineado de AddRect las columnas stretch de SizingStretchSame y con pesos explícitos de SizingStretchProp, las celdas direccionadas con TableSetColumnIndex la API pública de columnas (TableGetColumnCount/Name) las etiquetas de cabecera cortadas en ##, el recorte de las celdas a su columna, los comandos por columna de TableMergeDrawChannels el ancho automático por contenido de WidthAuto el fondo de una cabecera fuera de su fila los flags derivados de cada columna (TableGetColumnFlags) las bandas de RowBg tras una fila de cabecera el avance de TableNextColumn, que abre fila al pasar la última columna, el resalte de la cabecera bajo el ratón su estado pulsado (HeaderActive) TableGetHoveredColumn/Row el peso derivado del contenido de SizingStretchProp el fondo de fila explícito de TableSetBgColor TableNextColumn abriendo fila sin TableNextRow el segundo fondo de celda que sustituye al primero el bit IsHovered de la columna bajo el ratón las especificaciones de orden por defecto (TableGetSortSpecs) el caso SortTristate, que empieza ordenado por la primera columna ordenable, el bit IsSorted que apunta a la columna ordenada, la flecha de orden que la cabecera dibuja (triángulo AA con su número de orden y la dirección descendente), el clic de cabecera que alterna la dirección (ascendente, descendente y otra vez ascendente, con SpecsDirty puesto hasta que el llamante lo limpia), el arrastre de una cabecera que reordena las columnas (orden de display, aplicado en el BeginTable siguiente), el Shift+clic que añade una segunda columna al orden (SortMulti, con su número de orden), la ventana hija interior de una tabla con ScrollY (lista de dibujo propia, recorte contra el host y el fondo de fila con el clip del host) y la API de consulta después de cerrar la tabla** — goldens tables_basic, tables_row_height, tables_headers, tables_rowbg, tables_cellbg, tables_borders, tables_borders_outer, tables_stretch, tables_stretch_weights, tables_set_column, tables_names, tables_header_id, tables_clip, tables_auto_width, tables_header_inrow, tables_column_flags, tables_rowbg_headers, tables_next_column, tables_header_hover, tables_header_active, tables_hovered, tables_stretch_prop, tables_row_bg_color, tables_column_bounds, tables_cell_bg_twice, tables_column_hovered_flag, tables_sort_specs, tables_sort_tristate, tables_sort_arrow, tables_sort_click, tables_reorder, tables_sort_multi, tables_scroll_child, tables_column_sorted_flag y tables_after_end; y el ancho completo de la banda de RowBg con dos columnas en tables_rowbg_two_columns; y los bordes de una tabla con ScrollY, con el comando del cuerpo recortado por el borde, el borde de fila que llegaria al fondo sin dibujarse y el fondo de la cabecera empezando en el borde interior, en tables_borders_scroll; y el ancho de columna cuando el scrollbar aparece, que en el frame 1 reparte 268 px como el reference, y el clip del cuerpo que no vuelve a encogerse cuando la barra ya se comio el borde derecho (la escena de dos frames pasa de 168 a 40 lineas)
- **Scroll propio de la tabla: la barra vertical de la ventana interior, dibujada en la lista del host con el clip del host, el ancho que quita al recorte interior de la tabla, el alto del agarre tomado del contenido de la última fila y el arrastre del agarre y el clic en la pista** — goldens tables_scroll_bar (3 frames, 9 filas en 80 px: el host pasa a 48 vtx / 174 idx y un comando de 144 elementos con clip (61,61)-(359,259), la hija se queda en 20 vtx / 30 idx con el clip en 338) y tables_scroll_drag (13 frames: pulsar el agarre no mueve, arrastrarlo a 110 da 43 px y a 130 tope de 73, el clic en la pista busca en absoluto)
- **Rueda sobre la tabla: desplaza la ventana interior con el paso de cinco tamaños de fuente acotado a dos tercios del alto, con el tope del scroll tomado del Begin anterior, y las filas viajan con el scroll mientras el rectángulo de la tabla se queda quieto** — golden tables_scroll_wheel (6 frames: la rueda llega un frame tarde, 53 px por muesca, y la rueda con el ratón fuera no toca la tabla)
- **Ocultar y mostrar columnas: TableSetColumnEnabled aplicado por el layout del frame en que se pide, la columna oculta sin ancho ni cadena de columnas, las celdas que ocupa devolviendo false (sin saltarsela), las cabeceras que la saltan y el estado que sobrevive a la redeclaracion de cada frame** — golden tables_column_enabled (6 frames: columna del medio oculta en el frame 2, devuelta en el 4; los flags pierden los bits de estado, la columna 2 ocupa su sitio y la caminata devuelve false en la celda oculta)
- **UVs de texto con el atlas fijado por fixture** — golden text_draw con UVs + fixture text_draw.glyphs.txt
- **Rasterizado (port de stb_truetype)** — rasterizador de TrueType completo, de bytes a bitmap: aplanado de curvas de segundo y tercer grado con el tope de dieciseis niveles (truetype_curves.rs, cuatro tests), primitivas de cobertura con el recorte de bordes y el area por trapecio y por triangulo (raster_coverage.rs, diez tests), recorrido de scanline con la cobertura por fila y su conversion a alpha (raster_scanline.rs, ocho tests), ordenado estable de aristas (en raster_coverage), driver con la arista centinela y el bucle de filas (rasterize.rs, tres tests), constructor de aristas desde los contornos con el salto de las horizontales y la orientacion derivada de la transformacion (raster_glyph.rs, seis tests, uno de ellos con escala vertical negativa tras el bug que la falto cubrir) y parseo del fichero: directorio de tablas (truetype_font.rs), mapa de caracteres en formatos 0, 4, 6, 12 y 13 (truetype_cmap.rs, tres tests), metricas de head/hhea/hmtx con la regla del ultimo avance (truetype_metrics.rs, cuatro tests) y contornos de loca/glyf con las tres formas de guardar una coordenada (truetype_glyf.rs, cuatro tests); ensamblado en glyph_bitmap.rs con el volteo del eje y segun el reference (invert y no escala negativa) y tres tests de punta a punta. Lo que no cubre: los glifos compuestos (segmentados, devuelven None) y el prefiltro de sobremuestreo, que solo afecta a calidades mayores que uno
- **Métricas de glifos: avance y offsets, el tamaño de un texto con saltos de línea y retornos de carro, y el dibujo de varias líneas (kerning no lo aplica el reference)** — golden text_newlines (seis textos medidos y un A\nB dibujado en dos líneas) junto con font_metrics, calc_text_size, text_draw y text_wrapped
- **Medida de texto (CalcTextSize) con tabla de avances fijada** — goldens font_metrics e item_heights (GetTextLineHeight/GetFrameHeight y sus variantes con espaciado); ademas golden font_metrics
- **Salto de línea: CalcWordWrapPosition (espacios, puntuación y corte de palabras que no caben), TextWrapped, PushTextWrapPos/PopTextWrapPos, CalcTextSize con ancho y render por líneas** — golden text_wrapped (ventana de 300x200: un Text a 80 px de wrap y un TextWrapped al ancho de trabajo, con las posiciones del cursor tras cada uno y la lista entera)
- **Edición de texto: la cola de caracteres del backend (AddInputCharacter/AddInputCharactersUTF8) que consume el InputText de ese frame** — golden ime_input_queue (caracteres acentuados encolados antes del frame, insertados en el cursor y la cola vacía después) junto con io_text_events, input_text*, input_text_edit y input_text_clipboard; el candidato IME de la plataforma (SetPlatformImeData) queda del lado del backend
- **Oráculo de constantes y layouts desde el C++** — rust/tools/oracle
- **Comparador de draw lists con golden y prueba negativa** — rust/tools/conformance + tests/golden
- **CI que corre fmt, clippy y tests** — .github/workflows/oxidized-rust.yml

## Lo siguiente, por peso

- Nodos y disposición de dock (peso 4)
- Viewports multi-ventana (peso 4)
- Construcción del atlas de fuentes (peso 3)

## Cómo se actualiza

`docs/progress.json` es la fuente de la verdad. Cambiar un `done` obliga a escribir su evidencia;
el CI regenera esta página y falla si no coincide, así que el porcentaje no puede separarse de la realidad.
