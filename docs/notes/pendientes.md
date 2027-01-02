# Pendientes

Se actualiza con cada tanda. Regla de la página Pruebas: cuando la versión **estable** de Tequila tiene algo que nosotros tenemos ahí, sale de Pruebas, se enciende de serie (salvo que
la estable lo tenga apagado porque quita calidad) y pasa a la pestaña de su tema, en el launcher y en F10. Se mira en cada versión estable nueva. Última mirada: 1.1.0.

## Tequila 2.0 (visto el 2 de enero, `2.0.0-rc1`, sin publicar)

**Será solo nativa**: la clásica se queda en una versión aparte, `2.0.0-legacy`. Cambia la receta de `render.pack`, así que obliga a preparar los shaders una vez, y la caché rápida de
texturas empieza de cero. Trae, entre otras cosas, la caché LZ4 (la completa baja de unos 190 a unos 90 GB), arreglos de VIPT 0.4.2, «Tune my PC», generación de fotogramas x5 y x6 en las
RTX 50, modo foto y espera antes de leer el mando. Juntar **en una sola versión** con las demás mejoras que rehacen los shaders (Mandy `bf69d26ba`, Darner `9d465339`, `2769db70`).
Falta que el dueño diga si conservamos la clásica. Solo se han leído los títulos y las notas de la versión.

De Mandy, el mismo día: las estructuras de rayos que se actualizan no vuelven a desempaquetar sus triángulos (`073bfcb2e`: 90 cálculos y 24 preguntas al driver menos por fotograma en su
escena; sin medir en el juego). Encaja con lo nuestro; toca `rays.rs` y `structures.rs`. Con una RTX 50 ella deja fuera `922e1d0ee1e19a85` y `be6ce5d849d51127` cortos hasta que alguien
los pruebe: el primero no lo usamos, y el segundo es el que lleva la estable 1.1.0.

## Revisar a fondo

0. `Thanontos/CNF-Inevitable-Build` (basado en CNF, GPL-3.0, clásica). Mirado en código:
   - ocho hilos de grabación con 16 procesadores lógicos: la nativa ya usa 7 en un 9700X, u 8 sin cómputo asíncrono (`engine/threads.rs`). Nada que traer;
   - nitidez de la sombra del sol (`sunreach.rs`): achica el sol para las sombras de mapa. No: con trazado de rayos no es lo que se ve, y es menos real;
   - sonido en hilos propios: ya está, y el juego no los espera. Convertirlo una sola vez, como CNF v2, ahorraría poco.
   Falta: la regla de cuántas texturas se guardan según la tarjeta (15,3 a 12,1 GB en la misma ruta) y el resto de su código.
1. `fsamareanu/CNF-Larp-Custom` (basado en CNF, versión clásica, guiones con más de 190 parches). Por orden:
   - los cambios que midió y conservó: esperas del paso de los montones (-40 % en ambas vueltas), variantes vecinas de los pipelines de mallas (18 a 11 fotogramas de más de 35 ms),
     texturas que se conservan según lo que pide el juego (`272c66a`);
   - los seis shaders que conserva (cuatro de calcomanías y dos de agua: `32eed8e`, `f27d33e`) y si su idea vale para los nuestros;
   - lo que probó y descartó, para no repetirlo;
   - licencia y autor de cada parche antes de traer nada.
2. Vertex 4.0.4, Omega, sludgemu, Clancy, Rafx, nyxia: leer el código.
3. yotikz (196 programas sin pasos inútiles, 0,6 ms según su autor) y LarpRTX (estructuras de rayos que se rehacen, clásica).
4. Shaders cortos de Mandy que difieren de los nuestros, de píxel y de malla.

## De la lista de Codex

Ritmo de la generación de fotogramas, Reflex, texturas, Alt+Tab, compatibilidad con KZIOX, caché persistente de PSO, sincronización del trazado de rayos.

## Para la próxima vez que haya que convertir shaders

Hojas sueltas de las plantas (Mandy `bf69d26ba`), retoques de Darner (`9d465339`, `2769db70`).

## Esperando

- La propuesta 529 de Tequila: si la fusionan, la traemos.
- Firma de `922e1d0ee1e19a85`: sale en el registro de la próxima partida.
