# Repaso de repositorios, noche del 1 al 2 de enero de 2027

Código leído, no solo títulos, salvo donde se dice.

| De dónde | Qué es | Qué se hizo |
|---|---|---|
| Mandy `7b16a0487` | luz de lámparas y sol más corta | dentro, con interruptor (`shorter_lights`) |
| Mandy `5a1f8b06d` | sombra del sol a través de cosas transparentes | fuente dentro, sin activar: falta la firma de sus conexiones en nuestro pack. El registro la escribe en la próxima partida: `program 922e1d0ee1e19a85 binds ...` |
| Mandy, los otros programas cortos | 73 en total | la mayoría ya estaban, idénticos. `e535cfd7baac93b8` y `fd46520032208bed` tienen menos instrucciones que los nuestros: sin comparar en tiempo |
| Mandy `9c9ac15e3`, `a40f82ee1` | ratón tras un overlay, menú de mods que pierde la tarjeta | dentro |
| Mandy `bf69d26ba` | hojas que se sueltan de las plantas con más de 65.535 grupos | pendiente: obliga a convertir un shader; va con la próxima conversión |
| Darner `e4550527` | rayos contra una estructura equivocada | dentro |
| Darner `b3b300d5` | más pipelines guardados durante la partida | no hace falta: con 32 GB guardamos 12.288 y allí el máximo son 8.192 |
| Darner `d5a4b230` | árboles lejanos en alto de serie | no: cada uno elige esa opción en el menú |
| Ememas07, propuesta 161 | el cielo en el agua no es una lámpara | dentro |
| Ememas07, propuesta 175 | menos memoria en reflejos | dentro, con interruptor (`shared_rays`) |
| Tequila, propuestas 671, 674, 682, 690, 691, 692 | teclado y launcher | dentro |
| Tequila, propuesta 529 | | sigue sin fusionar |
| Tequila, propuestas 684, 687, 689, 693, 694, 696 | Radeon, orden del código, documentación, versiones, diagnóstico, teclas de serie | no: o no es nuestra tarjeta o no cambia nada para quien juega (solo leído el resumen) |

## CNF

El aviso de CNF enlaza un archivo `cnf-ee424ca0e9.7z` de 226 MB en Gofile: programas ya compilados. Buscado su código en GitHub, GTAHub y LarpCity, y el commit `ee424ca0e9`
en todos los clones: no aparece. Lo que hay en GTAHub con el nombre `CNF-Larp` son copias de su código de diciembre (7 de diciembre de 2026). LarpCity, que seguimos, se presenta como
«CNF Build». Sin código y sin licencia no se puede comprobar ni incorporar nada de la versión nueva.
