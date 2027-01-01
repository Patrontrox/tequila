# Repaso de repositorios, noche del 1 al 2 de enero de 2027

Código leído, no solo títulos, salvo donde se dice.

| De dónde | Qué es | Qué se hizo |
|---|---|---|
| Mandy `7b16a0487` | luz de lámparas y sol más corta | dentro, con interruptor (`shorter_lights`) |
| Mandy `5a1f8b06d` | sombra del sol a través de cosas transparentes | fuente dentro, sin activar: falta la firma de sus conexiones en nuestro pack. El registro la escribe en la próxima partida: `program 922e1d0ee1e19a85 binds ...` |
| Mandy, los otros programas cortos | 73 en total | unos 30 tienen la misma fuente que los nuestros; el resto difiere (formas de otra procedencia o conexiones distintas). De los de cómputo que difieren, `e535cfd7baac93b8` y `fd46520032208bed` tienen menos instrucciones que los nuestros y `940c2635dc1312f4` más; las nuestras ya son versiones cortas escritas de otra manera y no hay dato de cuál tarda menos. Los de píxel y malla que difieren, también. `4fb416369fc50b6e` y `b22a16a178976e1b` no los tenemos |
| Mandy `9c9ac15e3`, `a40f82ee1` | ratón tras un overlay, menú de mods que pierde la tarjeta | dentro |
| Mandy `bf69d26ba` | hojas que se sueltan de las plantas con más de 65.535 grupos | pendiente: obliga a convertir un shader; va con la próxima conversión |
| Darner `e4550527` | rayos contra una estructura equivocada | dentro |
| Darner `b3b300d5` | más pipelines guardados durante la partida | no hace falta: con 32 GB guardamos 12.288 y allí el máximo son 8.192 |
| Darner `d5a4b230` | árboles lejanos en alto de serie | no: cada uno elige esa opción en el menú |
| LarpRTX `d7c99793`, `4a0ac45c`, `d27f334f` | clásica: rayos antes de la primera estructura, estructuras rechazadas que se rehacen | pendiente, solo leída su descripción: unas 2.000 líneas, para la versión clásica |
| yotikz `4d730eb` | 196 programas sin pasos inútiles: 0,6 ms por fotograma en una RTX 4060, según su autor | pendiente: va dentro de su traductor de shaders |
| Ememas07, propuesta 161 | el cielo en el agua no es una lámpara | dentro |
| Ememas07, propuesta 175 | menos memoria en reflejos | dentro, con interruptor (`shared_rays`) |
| Tequila, propuestas 671, 674, 682, 690, 691, 692 | teclado y launcher | dentro |
| Tequila, propuesta 529 | | sigue sin fusionar |
| Tequila, propuestas 684, 687, 689, 693, 694, 696 | Radeon, orden del código, documentación, versiones, diagnóstico, teclas de serie | no: o no es nuestra tarjeta o no cambia nada para quien juega (solo leído el resumen) |

## CNF

El aviso de CNF enlaza un archivo `cnf-ee424ca0e9.7z` de 226 MB en Gofile: programas ya compilados, que no se han descargado. No aparece el código de esa versión: se ha buscado el
commit `ee424ca0e9` en nuestros clones y en los repositorios de GitHub que parecían más cercanos, y por nombre en GitHub (52 resultados) y GTAHub. Lo publicado como `CNF-Larp` en GTAHub
es su código de primeros de diciembre de 2026. Sin código no se puede comprobar ni incorporar nada de la versión nueva.

Sí hay un proyecto abierto sobre su código con trabajo de hoy: `fsamareanu/CNF-Larp-Custom` (GitHub, versión clásica, muchas mediciones de tirones en rutas completas). Solo leídos los
títulos; queda añadido al seguimiento. Lo que interesa mirar primero: preparar antes de jugar los shaders que dan tirón la primera vez (`a8cd733`, `b0c3764`) y las texturas que se
conservan según lo que pide el juego (`272c66a`).
