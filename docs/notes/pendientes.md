# Pendientes

Se actualiza con cada tanda. Regla de la página Pruebas: cuando la versión **estable** de Tequila tiene algo que nosotros tenemos ahí, sale de Pruebas, se enciende de serie (salvo que
la estable lo tenga apagado porque quita calidad) y pasa a la pestaña de su tema, en el launcher y en F10. Se mira en cada versión estable nueva. Última mirada: 1.1.0.

## Revisar a fondo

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
