# Repositorios seguidos: qué hay en el código (31 de diciembre, noche)

Leído en el código (los cambios, no los títulos). «Ya lo tenemos» se comprobó buscándolo en este árbol.

| Origen | Qué es | Resultado |
|---|---|---|
| Mandy `1cd526e4d` | farolas que iluminan la calzada desde lejos | ya lo tenemos: sale de Tequila (`engine/street_lamps.rs`) |
| Mandy `b6400f46b` | la luz de las lámparas, 41–45 % menos de tiempo en NVIDIA | ya lo tenemos: sale de `shaders/native/48e74d16cbfa45e3` |
| Mandy `ac613d16b` | luz que parpadea junto a estanterías | ya lo tenemos (`engine/drawn_steps.rs`) |
| Mandy `eeb0c7c04` | niebla, 13–34 % menos | misma base que `gather_classified.hlsli`; no se compararon los 15 programas uno a uno |
| Mandy `d12057681` | cierres por un cruce o una pieza que ya no está | el del cruce ya está (`junctionguard.rs`); el otro, sin comprobar |
| r3d `ef0fb634` | lámparas y carteles con su luz en los reflejos | ya lo hace `mirror_screen` por otro camino (`render/raw_screen.rs`) |
| qfv `293352d0` | grano en charcos con Ray Reconstruction | aquí las superficies se leen al hacer la imagen, no antes; no se añade |
| clancy-larp `b4b6486a` / Mandy `34d8a87a9` | tatuajes y manchas rotos en niveles pequeños | **añadido** (`LARP_PC_COPY_FIT`) |
| Ememas07 `938ef029` | pelo en las sombras de las lámparas | **añadido**, unido a `traced_lamps` |
| Ememas07 `5390c599`, `270d07b7`, `648dc56c`, `ca51e3a3` | HUD partido, HDR en otra pantalla, carpeta DXCache, sumas con AVX-512 | **añadidos** |
| duvalbr `884a3e1` | cuatro pipelines que paraban 134–180 ms | **añadidos** los cuatro; el nuevo orden de la cola, no: con 32 GB la lista no se queda sin sitio |
| Ememas07 `ad39a90c` | más texturas guardadas en tarjetas de 10–12 GB | no hace falta con 16 GB |
| r3d `facfe9cc` | más rayos de sol en Ultra | útil, pero cambia el paquete: reconvierte todos los shaders. Pendiente |
| clancy-larp `d89b16b` | un pipeline rechazado un momento se pide otra vez (pieles negras) | útil. Pendiente |
| larpcity `b9e0786f7`, `97e5ab4bd` | sujetar el detalle de texturas; primero los pipelines ya usados | versión clásica. Pendiente |
| VIPT 0.3.4 (noasden) por Leila `4070603` | Path Tracing completo, en todos los píxeles | **añadido** (`full_paths`), apagado por defecto; VIPT 0.4.2 trae mejoras aún sin portar |
| Mandy `e5b8a487f` | el compilador de NVIDIA se quedaba sin pila (visto en una RTX 5080) | **añadido** (`LARP_PC_COMPILE_STACK_MB`) |
| Mandy `98e566deb` | cada vista de un dibujo, una vez por fotograma | ya lo tenemos por otro camino (`DrawViews`, `LARP_PC_VIEWS_OPT`) |
| Mandy `1fce5be1c`, `649b2a69a`, `e22a08f7b`, `25ed11ad2`, `8ef8bb064` | cristal doble, grano y líneas en reflejos, hormigón | útiles, pero reconvierten shaders: mejor juntarlos en una sola versión. Pendiente |
| Tequila-FPS, en FAVELA 0.7.0 | menos trabajo del procesador al grabar los dibujos | **añadidas** seis de sus piezas; sin las de disco ni la revisión más espaciada de texturas |
| Tequila PR 585 (napfkuchen1) | datos del fotograma que cruzan un límite de 2 GB | **añadido** |
| Snap `e96a388` | una resta atómica que rechaza el driver de la serie 50 | ya lo tenemos (`emit/by_hash/exchanged_adds.rs`) |
| Revive `f94c88b` | manchas negras por redondeo distinto entre dos pasadas | ya lo tenemos (`emit/lower.rs`, `v_mad_f32`) |
| Snap `0562a1e`, `755a568` | bucles sobrantes al leer descriptores; borde de las copas de los árboles | conversor de la versión clásica; cambia todos los shaders. Pendiente de comparar |
| Revive `33103b0` | limpia argumentos indirectos en NVIDIA | versión clásica, 1460 líneas. Pendiente |
| nyxia `c169b14`, `7bf58b0`, `8889cf8` y otros | listas que fallaban en su propio D3D12 | otra arquitectura; leída la explicación, sin equivalente comprobado |
| clancy-larp 3.1.18 `11a2ac6` | cierres por cruces, piezas y ruedas; luz junto a estanterías; modo foto | ya lo tenemos (`junctionguard.rs`, `faults/gone_things.rs`, `vehcontacts.rs`, `drawn_steps.rs`, `photo_mode.rs`); los cables más anchos son para RX 7000 |
| LNX-xsp `1ea6d38` | segundo motor | copia del de Mandy; lo demás de hoy es su launcher |
| PengVIn `e1b8efe` | tema de Año Nuevo del launcher | nada del motor |
| Vertex 4.0.2, rama `source` | motor clásico con parches de procesador (`peng_cpu`, `uprof_spins`, `spin_fixes`) | versión clásica; vista la lista de ficheros, no el código. Pendiente |
| Mandy `068ea1387`, `df0a5c2c1` | listas de copia que comparten memoria | solo sin Resizable BAR; no hace falta |

Solo se leyó la explicación y la lista de ficheros de: WingVIn, Suspect, Leila, Revive, DarlingLucia, hyperport, Omega-VI, Snap 0.1.7, y el resto de larpcity, qfv y Mandy.
De sludgemu, los títulos. Sin acceso: YouCanSeeEVIrything, vodka-continued, vodka-ultra, vodka-x. El PR 529 sigue sin estar en Tequila.

Las cifras de Tequila-FPS son de su autor (RTX 4090, Zen 3, 4K, con PGO y todas las piezas juntas): de +1,8 a +5,9 % de media en 4K con DLSS y +0,2 % cuando limita la gráfica. No son nuestras.
