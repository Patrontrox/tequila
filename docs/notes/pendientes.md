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
   - el resto (2 de enero), por lo que dice cada fichero que solo tiene él, no línea a línea: la clásica, con piezas que aquí ya están en la nativa (Salir del juego, tiempo y lluvia,
     caché de NVIDIA fuera de la RAM, perfil del driver). Los 64 programas que corrige por su nombre también se conocen aquí. No se trae: menos gente y tráfico, porque es menos juego;
     posiciones desde la estructura de rayos (modelo 6.10), porque pide el modo de desarrollador de Windows.
1. `fsamareanu/CNF-Larp-Custom`: leídas sus mediciones (RTX 4090, 4K DLSS, límite de 60; versión clásica sobre LarpCity). Lo suyo son parches de la clásica.
   - conservar más texturas que ya no se ven: de 13 a 2 fotogramas de más de 35 ms en su ruta corta, peor fotograma de 47 a 42 ms, memoria de la gráfica de 10,5 a 15,3 GB; con las
     transiciones incluidas el peor empeora. La nativa ya sabía hacerlo (`LARP_PC_KEPT_ROOMY`), escondido: ahora es el interruptor `more_textures`, hasta 2,5 GB;
   - sus seis shaders (cuatro de calcomanías, dos de agua) ya están en `shaders/replace`;
   - probó y descartó contar las referencias de memorias enteras: mejoró un tirón y empeoró el resto.
   - su lista completa (más de 100 candidatos, el 2 de enero): todo son parches de la clásica (descriptores, DirectStorage, pipelines, Streamline). Nada que traer a la nativa.
2. Direcciones del juego que otros repos tocan y nosotros no (2 de enero, por programa, las 244 copias; es una búsqueda por direcciones, no una lectura entera): de ahí sale **simular menos lo lejano** (PengVIn y Mandy), que entra apagado en
   Pruebas. De `leonida-sooner` (Mandy) entran `lines`, `grids` y `stages` en
   el interruptor `engine_functions`; `marks` ya lo teníamos, encendido (`LARP_STREAM_BIT_TEST_OR`), y fuera quedan `curves` y las claves: su autora no da ganancia en un fotograma.
   De Coroq no entra nada: `sim_pieces` está apagado y sin medir, `spare_threads` solo sirve desde 16 núcleos rápidos, `object_distances` pinta menos objetos, y adelantar la
   simulación (`ahead`) no acortó sus fotogramas (0,07 ± 0,08 ms) y se saltaría nuestra protección de 0x04EE_AA03. También de ahí: el coche sin su kit de piezas y la pantalla de carga (PengVIn y strata), ya dentro.
   Leídos el 2 de enero:
   - **Mandy**: entran la tabla de modelos (`aa9f1607b`; nuestro almacén tenía 100.000 huecos, pero la tabla que lo acompaña solo 60.000), la luz infinita en reflejos (`67c977d15`), la
     pregunta del cero por sus bits (`3bd8b5ade`, `025626391`) y copiar solo lo escrito (`6ef00b432`). Ya teníamos sus siete programas de plantas y huesos (`568196797`), los gemelos de
     malla (`LARP_PC_MESH_TWINS`) y la mirada antes de dormir (`update_spin.rs`). Fuera: `698272913` y `881a74048` (reflejos; su autora no los ha probado ni medido), `3ebe1e324` (un 1 %
     del procesador como mucho). De `a7a7c61a6`, el cuelgue de
     una animación ya lo evita `node_lock.rs`; lo otro no entra (nadie ha visto el fallo). `53ccb4f6c` (filas de rayos) también lo teníamos (`bvh_mem_eh.rs`);
   - **las 29 mallas de Mandy**: ya están todas; salen de las mismas fuentes que las nuestras. Lo suyo de la noche del 2: entran la reserva que sigue a los picos (`b9964a4ee`), el
     relleno de manchas más anchas (`a2985df87`) y la corrección de la tabla de modelos (`4c302a66c`): la primera forma, que ya habíamos traído, hacía cargar de más;
     la pintura de los coches (`6d6a5d0a7`) y la ropa y la piel de la gente (`ab56e77eb`, `abf144402`), 17 programas: los nuestros ya eran igual de cortos (su 22-48 % es contra los del
     juego). Entra su corrección de la textura en los bordes de sangre, suciedad y dibujos. Comparados con los de antes en la tarjeta por software, 152 pasadas: iguales salvo ahí;
   - **yotikz**: sus cuentas cortas ya estaban encendidas en NVIDIA (`FAST_FP`); lo demás, también cubierto;
   - **Shiraz**, cambios sueltos: entran los cierres de scripts y de cosas que desaparecen, y dos shaders; el resto ya estaba. Fuera: lo pensado para 16 GB de RAM. Su lista de 1.143 parejas que esperaban no hace falta: aquí Preparar shaders compila todo el catálogo del motor;
   - **Clancy**: casi todo viene de Mandy, Darner y Tequila; lo que se miró ya está;
   - **Rafx**, **LarpRTX** y los dos basados en CNF: solo la versión clásica. Mirados por encima, no línea a línea;
   - **Omega**, **sludgemu** y **nyxia**: otro tipo de motor (traducen la consola). Leídas las listas de cambios, no su código entero;
   - **Vertex** 4.0.4: no publica su código.

Novedades del 2 de enero, después de lo anterior y sin traer:
- **Mandy** `516cd27b4`: nueve programas de malla de plantas, de cuatro en cuatro vértices. Su autora midió entre un 8 y un 34 % menos en ellos sin viento y más con viento, en una RTX 4070 portátil y fuera del juego.
  Hay que compararlos con los nuestros antes;
- **Tequila** PR 181 (aa-stdioh): la copia en la gráfica de los datos del fotograma pide la memoria por trozos. Aún sin aceptar;
- **Darner** `44c2bd0a`: fotogramas generados negros en las franjas de las escenas de vídeo; y `dff893f8`, lectura adelantada de shaders en discos duros. El resto es de su menú;
- `lines` (Mandy) y «Reflejos con más vida»: juntarlos pide saber cuál de dos máscaras es la de los rayos, y eso se ve solo en el programa del juego.

## De la lista de Codex

Mirado en código el 2 de enero. Sin gráfica ni juego aquí no se cambia nada que dependa de medir:
- **Reflex**: ya reparte solo entre nuestro freno y el de NVIDIA, y el interruptor `tick_pacing` deja elegir en vivo. Falta medir en la 5070 Ti;
- **ritmo de la generación de fotogramas**: un reloj único, espera antes de leer el mando y paso al driver si los fotogramas se atascan. Falta un registro de una partida;
- **Alt+Tab**: la ventana es sin bordes y no cambia el modo de la pantalla; no se ha encontrado un fallo leyendo. Falta un caso que se repita;
- **gráfica perdida**: se detecta y queda en el informe del cierre; no se recupera en marcha;
- **caché persistente de PSO**: la guardan Windows y el driver; `render/prepare.rs` lo compila todo antes de jugar y anota lo terminado. Una propia, como la de Miranda, está sin comparar;
- **KZIOX**: no se puede comprobar sin el archivo del mod. Su autor dio permiso; falta que llegue;
- **caché adaptativa de texturas que se encogía**: corregida (`c303d31c`), con prueba en `render/files.rs`;
- **revisión del 2 de enero (PR #3)**: hecho RTAO al arrancar, `written_parts`, `93f7ad3b` y `46f78203`. Anotado y sin meter: `c8a3e3a0` (vallas en las
  sombras de sol en crudo, que vienen apagadas);
- **texturas**: leído el sistema entero. Un tirón corregido: para anotar en el registro una textura que no llega se repasaban todas parando el dibujo;
- **sincronización del trazado de rayos**: leída (`structures.rs`, `rays.rs`). Cada estructura espera a sus geometrías, a su construcción y a su copia, y la de la escena va en la
  forma más rápida de recorrer. Rafx (`c403c03`, clásica) no tiene nada que falte aquí. Sin cambios;
- **precarga de shaders cancelable**: ya estaba entera (`render/prepare.rs` y el botón del launcher), con sus pruebas.

## Esperando

- La propuesta 529 de Tequila: si la fusionan, la traemos.
- Firma de `922e1d0ee1e19a85`: sale en el registro de la próxima partida.
