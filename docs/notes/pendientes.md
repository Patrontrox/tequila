# Pendientes

Se actualiza con cada tanda. Regla de la página Pruebas: cuando la versión **estable** de Tequila tiene algo que nosotros tenemos ahí, sale de Pruebas, se enciende de serie (salvo que
la estable lo tenga apagado porque quita calidad) y pasa a la pestaña de su tema, en el launcher y en F10. Se mira en cada versión estable nueva. Última mirada: 1.1.0.

## Tequila 2.0 (`2.0.0-rc1`, fusionado el 2 de enero)

**Nuestra versión es solo nativa**, por decisión del dueño; la clásica queda en `v1.0.1-test.28` y en la `2.0.0-legacy` de Tequila. Ya no se compila, no se prueba ni va en la descarga. El
código de sus cinco piezas (`larp-gpu`, `larp-hle`, `larp-pipeline`, `larp-recomp`, `larp-ultrawide`) sigue en el repositorio, sin compilar, porque Tequila también lo conserva y sin él
chocaría cada fusión; cuando Tequila lo quite, se va.

La receta de `render.pack` cambia: los shaders se preparan una vez, y la caché rápida de texturas empieza de cero. En la misma preparación van:
- hojas sueltas de las plantas (Mandy `bf69d26ba`): las que pasan de 65.535 grupos ya no se pierden;
- seis shaders de reflejos y luz sin una memoria que nadie leía (Darner `2769db70`). Lo otro de Darner (`9d465339`) ya lo teníamos;
- doce shaders de reflejos que respetan la regla de la consola con una luz infinita, contra puntos negros (Mandy `67c977d15`);
- halos y niebla más estables (EngineHook, apagados en Tequila): aquí con interruptor en Pruebas, encendido.

De Mandy, el mismo día: las estructuras de rayos que se actualizan no vuelven a desempaquetar sus triángulos (`073bfcb2e`). **Ya lo tenemos** (`ib_cache` en `render/rays.rs` y
`render/rays/prebuild.rs`). Con una RTX 50 ella deja fuera `922e1d0ee1e19a85` y `be6ce5d849d51127` cortos hasta que alguien los pruebe: el primero no lo usamos, y el segundo es el que
lleva la estable 1.1.0.

## Revisar a fondo

0. `Thanontos/CNF-Inevitable-Build` (basado en CNF, GPL-3.0, clásica). Mirado en código:
   - ocho hilos de grabación con 16 procesadores lógicos: la nativa ya usa 7 en un 9700X, u 8 sin cómputo asíncrono (`engine/threads.rs`). Nada que traer;
   - nitidez de la sombra del sol (`sunreach.rs`): achica el sol para las sombras de mapa. No: con trazado de rayos no es lo que se ve, y es menos real;
   - sonido en hilos propios: ya está, y el juego no los espera. Convertirlo una sola vez, como CNF v2, ahorraría poco.
   Falta: el resto de su código.
1. `fsamareanu/CNF-Larp-Custom`: leídas sus mediciones (RTX 4090, 4K DLSS, límite de 60; versión clásica sobre LarpCity). Lo suyo son parches de la clásica.
   - conservar más texturas que ya no se ven: de 13 a 2 fotogramas de más de 35 ms en su ruta corta, peor fotograma de 47 a 42 ms, memoria de la gráfica de 10,5 a 15,3 GB; con las
     transiciones incluidas el peor empeora. La nativa ya sabía hacerlo (`LARP_PC_KEPT_ROOMY`), escondido: ahora es el interruptor `more_textures`, hasta 2,5 GB;
   - sus seis shaders (cuatro de calcomanías, dos de agua) ya están en `shaders/replace`;
   - probó y descartó contar las referencias de memorias enteras: mejoró un tirón y empeoró el resto.
   Falta: su lista completa de descartes.
2. Vertex 4.0.4, Omega, sludgemu, Clancy, Rafx, nyxia: leer el código.
3. yotikz (196 programas sin pasos inútiles, 0,6 ms según su autor) y LarpRTX (estructuras de rayos que se rehacen, clásica).
4. Shaders cortos de Mandy que difieren de los nuestros, de píxel y de malla.

## De la lista de Codex

Ritmo de la generación de fotogramas, Reflex, texturas, Alt+Tab, compatibilidad con KZIOX, caché persistente de PSO, sincronización del trazado de rayos.

## Esperando

- La propuesta 529 de Tequila: si la fusionan, la traemos.
- Firma de `922e1d0ee1e19a85`: sale en el registro de la próxima partida.
