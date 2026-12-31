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

Solo se leyó la explicación y la lista de ficheros de: WingVIn, Suspect, Leila, Revive, DarlingLucia, hyperport, Omega-VI, Snap 0.1.7, y el resto de larpcity, qfv y Mandy.
De nyxia, sludgemu y los demás, los títulos. Sin acceso: YouCanSeeEVIrything, vodka-continued, vodka-ultra, vodka-x. El PR 529 sigue sin estar en Tequila.
