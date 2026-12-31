# Cambios de `experimental`, commit por commit

Lo que entró el 31 de diciembre de 2026, sobre `2485d89b`. Es el mismo código que la build v1.0.1-test.23. Pulsa un commit para ver sus cambios.

Casi nada de esto se ha visto o medido todavía en el juego. Los commits que empiezan por «Merge», «Bring in» o «Test build» solo unen ramas y no están en la lista.

## Path Tracing

- [`b4ad9e15`](https://github.com/Patrontrox/tequila/commit/b4ad9e15a02f3798398353e6bf36deb5bf29f312) Path Tracing en los reflejos, con su interruptor (viene apagado)
- [`8817b0f4`](https://github.com/Patrontrox/tequila/commit/8817b0f4dc4da82b7c13727534a4b9ad178039c6) Carteles, pantallas y ventanas encendidas iluminan lo que tienen alrededor
- [`4248cbc7`](https://github.com/Patrontrox/tequila/commit/4248cbc706d73a821f1353a2b872bf002b8750dd) Dos o tres rebotes de luz, a elegir
- [`0b2c1f7a`](https://github.com/Patrontrox/tequila/commit/0b2c1f7a024dcc7c504a1bd1a80c525ec95efb81) Path Tracing en lo que refleja el agua
- [`11fb11dc`](https://github.com/Patrontrox/tequila/commit/11fb11dce831c60da7dff291d21cd26a1c9fa340) Path Tracing en lo que reflejan los cristales (a partir de Shiraz y Darner)
- [`a7f2b75e`](https://github.com/Patrontrox/tequila/commit/a7f2b75ed7709f54051d533f117e9ecbbd63d5a7) Interruptor para comparar la imagen con y sin Path Tracing, y registro de lo que hace
- [`995ecdb0`](https://github.com/Patrontrox/tequila/commit/995ecdb0bf2d98ec5f81bf6bd368f39db1d1de41) Sus programas se preparan aparte, para no parar la imagen que los pide
- [`6c9a5c89`](https://github.com/Patrontrox/tequila/commit/6c9a5c896872e732a187249644eb2350b6b8a6f9) Documento: qué hace y qué no hace el Path Tracing
- [`594d2415`](https://github.com/Patrontrox/tequila/commit/594d241506fd0e6a88ddedaba815180281099194) Documento: cómo compararlo
- [`28c337eb`](https://github.com/Patrontrox/tequila/commit/28c337eb95a73510ecb87b34553ddf84a02c86fa) Documento: el agua se compara con el rebote real
- [`cc22c5d8`](https://github.com/Patrontrox/tequila/commit/cc22c5d89ff4fd10847b19db8dee8da1200595d0) Prueba: espera a los programas que se preparan aparte
- [`76d07f6b`](https://github.com/Patrontrox/tequila/commit/76d07f6b85fcbd220aaec5734fb5d416566ae1e3) Prueba: el cartel mira a la cámara y se comparan todos los contadores
- [`f8ee0842`](https://github.com/Patrontrox/tequila/commit/f8ee0842f21fb685119893dac5e3b4bfd0e6545c) Prueba de la luz entre dos paredes, con el resultado calculado aparte
- [`ee839cd6`](https://github.com/Patrontrox/tequila/commit/ee839cd62c9e0cb11819e5c48836173722f97ae1) Prueba de la luz entre dos paredes: corregido el lado que mira a la luz

## Ray Tracing, luz y reflejos

- [`05667ca6`](https://github.com/Patrontrox/tequila/commit/05667ca6230572c2359a35f308f3ad15107c8505) Luz indirecta estable más rápida en RTX 50 (de dd-drs)
- [`ef1c3fc2`](https://github.com/Patrontrox/tequila/commit/ef1c3fc2682f1805110a5ed137e2cb805b71b74f) Lo mismo para las hojas estables, y prueba de que da la misma luz
- [`e247fcf0`](https://github.com/Patrontrox/tequila/commit/e247fcf050336eaede8b82c357a204df17006180) Esa prueba dice qué píxeles cambian y cuánto
- [`30a4842e`](https://github.com/Patrontrox/tequila/commit/30a4842e41fa28536760a687463fefffe1f14e1a) Esa prueba admite solo un escalón del redondeo del propio juego
- [`60935e85`](https://github.com/Patrontrox/tequila/commit/60935e85c3fe8d9fdb5876ddab1ab29105862a68) Los rayos solo recorren estructuras válidas, para evitar cierres
- [`5af1d229`](https://github.com/Patrontrox/tequila/commit/5af1d2293f44bafe7a076b549bad09bbe84186ef) Arreglo de espejos con la luz en Ultra y mensajes de cierre más exactos (de albiiced)
- [`7c251371`](https://github.com/Patrontrox/tequila/commit/7c2513715b37b49aae29e30569851af0dca301d8) Con Ray Reconstruction, el cristal conserva sus cuatro rayos (de recompdev)
- [`0820d429`](https://github.com/Patrontrox/tequila/commit/0820d42901ef8f329a4cc9330d33b76dc6f681dc) El resplandor no se estropea con valores negativos (de recompdev)
- [`04050886`](https://github.com/Patrontrox/tequila/commit/0405088645cfa421b0f326a6b9bef7d553af13e9) Suelos pintados y pieles esperan a sus datos (de recompdev)
- [`7f48a9ce`](https://github.com/Patrontrox/tequila/commit/7f48a9ce69a22868236aebf2969f577636e9b0bb) Un paso de la luz trabaja por grupos de 32x32 píxeles (de albiiced)

## Generación de fotogramas y escaladores

- [`23b5d017`](https://github.com/Patrontrox/tequila/commit/23b5d01719524de01629e11acf9daf06721253bd) Un fotograma de DLSS mostrado solo no espera al refresco (de albiiced)
- [`752fc1e1`](https://github.com/Patrontrox/tequila/commit/752fc1e10f2af40f73a9a8fea3d5a145d1a379b5) El mismo cambio, llegado por otra rama
- [`355820a0`](https://github.com/Patrontrox/tequila/commit/355820a09441e0a131d6a9e451d35fa9f7d8fb95) Usa copias de profundidad y movimiento que nadie sobrescribe (de recompdev)
- [`9897b774`](https://github.com/Patrontrox/tequila/commit/9897b7745a0e96157c151b591865b520afaf9653) El registro dice lo que cuesta cambiar la generación de fotogramas
- [`818875c8`](https://github.com/Patrontrox/tequila/commit/818875c839d280dcf851a509d464da46909871ae) El registro dice lo que cuesta cambiar de escalador, y no queda imagen vieja

## Tirones y rendimiento

- [`b2cef9cf`](https://github.com/Patrontrox/tequila/commit/b2cef9cf6aeeae0ce6c90b1830dfa49238e3afff) Figuras dibujadas como programas de vértices en NVIDIA (a partir de Shiraz)
- [`84dae2d1`](https://github.com/Patrontrox/tequila/commit/84dae2d14b08f3c5ab8e36f9544542430556d248) Primera parte de lo anterior: la conversión de los programas
- [`f46fddd3`](https://github.com/Patrontrox/tequila/commit/f46fddd3a6b0dcc7be1b3964eb12196c31f3a62f) Segunda parte: el paquete de shaders guarda las dos formas
- [`fe3133ca`](https://github.com/Patrontrox/tequila/commit/fe3133ca4603281627a34f5f759deb86ceff0c25) Dibujar no espera ni al archivo ni a la lista de programas (de albiiced)
- [`ebc07a68`](https://github.com/Patrontrox/tequila/commit/ebc07a68e53f9f497c5640b2ee7a4cee6c0cad07) Los programas compilados se leen aunque otro tenga abierto el archivo (de recompdev)
- [`7f54965b`](https://github.com/Patrontrox/tequila/commit/7f54965bd6a26ff1324ee3fd0351c56ab500bbfd) Sumas más cortas en dos mapas internos
- [`343c9bdf`](https://github.com/Patrontrox/tequila/commit/343c9bdf3632c8e0464238438f530cf622ae6c79) El cálculo asíncrono apagado lo está de verdad (de recompdev)
- [`7aa84b78`](https://github.com/Patrontrox/tequila/commit/7aa84b785292441f19d944b336ae7bf4368f06ab) El registro separa el juego de menús, cargas y otras ventanas

## Memoria

- [`5ee03e6f`](https://github.com/Patrontrox/tequila/commit/5ee03e6f57bff82b22dd35fbe55ecb2f65a27ffd) Interruptor «Menos RAM», y registro de dónde va la memoria
- [`371f9a86`](https://github.com/Patrontrox/tequila/commit/371f9a8612d13af8fe61eb51c82d9e5fe6878328) Prueba: cuánta RAM ocupa abrir una de esas zonas
- [`432a2fac`](https://github.com/Patrontrox/tequila/commit/432a2fac0cfbcc2d8aa6187c7bf7b8c423deb762) El launcher cuenta el interruptor nuevo
- [`82305554`](https://github.com/Patrontrox/tequila/commit/8230555498197e2bf5231c765e0d0885fbfd5170) Menos texturas de repuesto grandes; se suelta antes lo más viejo (de albiiced)
- [`fa7144a8`](https://github.com/Patrontrox/tequila/commit/fa7144a87a755f6140ba95c3165794486afee4fe) El registro dice cuánta memoria retienen las texturas (de albiiced)
- [`ef811abd`](https://github.com/Patrontrox/tequila/commit/ef811abdb502990ab928585aa8f8b69ed01133e5) El aviso de memoria gráfica justa no salta de un lado a otro (de albiiced)
- [`d8499342`](https://github.com/Patrontrox/tequila/commit/d8499342550a2057a5417e24d35bb76b00439e77) Con la memoria justa se frena antes la recuperación de archivos (de albiiced)
- [`affdf627`](https://github.com/Patrontrox/tequila/commit/affdf627f1daf6fe04196742da509cf2ce23cab1) Más sitio en dos listas de la imagen (de recompdev)
- [`5e708a71`](https://github.com/Patrontrox/tequila/commit/5e708a71d7f9d375b34e6d4941b8675ceebd4dda) Más sitio para las listas del mundo

## Cierres del juego

- [`3ba5b8aa`](https://github.com/Patrontrox/tequila/commit/3ba5b8aa854bf9a9c6ca3de0a3dc0a818591cd95) Dos cierres por objetos que estaban desapareciendo
- [`1d08fd80`](https://github.com/Patrontrox/tequila/commit/1d08fd8028acfdf0e0458d831bca7fc1a558573d) Un vehículo sin la pieza de sus objetos ya no cierra el juego
- [`265a1571`](https://github.com/Patrontrox/tequila/commit/265a1571b99270caec376b1ec79f1a4fbeb47f6f) Una rueda cuyo suelo desaparece ya no cierra el juego (de napfkuchen1)
- [`6d039516`](https://github.com/Patrontrox/tequila/commit/6d0395162994824d76942bc099c79ca13cf7f3ef) La cámara de una escena se destruye cuando ya nadie la lee (de napfkuchen1)
- [`fe439a5e`](https://github.com/Patrontrox/tequila/commit/fe439a5eb376edbef44cc17afca0ed1a41a87bdd) Una escena que se queda en el aire espera su sitio (de Ranyery Coutinho)
- [`3b5e7725`](https://github.com/Patrontrox/tequila/commit/3b5e772507574d5eec9540805045fd1616d3b4e4) Con dos gráficas manda el orden de Windows (de Ranyery Coutinho)
- [`855a5ddd`](https://github.com/Patrontrox/tequila/commit/855a5dddce09ec80bf9e665272356147a748890c) Una pregunta al arrancar ya no falla sobre Vulkan
- [`9d972f38`](https://github.com/Patrontrox/tequila/commit/9d972f38abe683afc8ea6363379303ac1883f35f) El mismo cambio, llegado por otra rama

## Pruebas, documentos y builds

- [`ad2c3fb2`](https://github.com/Patrontrox/tequila/commit/ad2c3fb27574856123ca9cd289614ddbbbc13177) El título de una build puede decir qué se prueba
- [`4dc03c85`](https://github.com/Patrontrox/tequila/commit/4dc03c8528061c29cdd6f7f0592af6a0571325a3) Las pruebas de rayos corren en la tarjeta simulada de Microsoft
- [`1b784f5f`](https://github.com/Patrontrox/tequila/commit/1b784f5fabbb907517177b54268d8caff09f4f3a) También se prueban los pasos del Ray Tracing al máximo
- [`42dbe289`](https://github.com/Patrontrox/tequila/commit/42dbe289b2d1a02dfc4633e0fb13ec6f63b9329b) Comprobaciones de Windows de Codex, sin cambios
- [`a6bfcb96`](https://github.com/Patrontrox/tequila/commit/a6bfcb9621cab74431e55024abbefeb1b68cae54) La rama también se comprueba en Windows
- [`01fb17db`](https://github.com/Patrontrox/tequila/commit/01fb17db29f24e55d88ff59e198164753f847362) La prueba de los vértices dice si de verdad comparó imágenes
- [`14405dcb`](https://github.com/Patrontrox/tequila/commit/14405dcb9bd0ea903d1f9a8cd248dd91ea45b525) Dos pruebas aceptan el orden de gráficas de Windows
- [`f8bd7c06`](https://github.com/Patrontrox/tequila/commit/f8bd7c062baf07aee555ad057b111bb4791a0614) La lista de shaders conserva sus finales de línea
- [`57372913`](https://github.com/Patrontrox/tequila/commit/5737291309dc54792a36e2e0673b72986cb2e96f) Notas: quién hace qué y qué falta por medir
- [`9c738db6`](https://github.com/Patrontrox/tequila/commit/9c738db6159b653ec4b1498bf8927bc42a901eaa) Notas y créditos
- [`20daac7d`](https://github.com/Patrontrox/tequila/commit/20daac7d4d713566305ebc04249520d24f8f0e21) Notas: la lista de shaders de Shiraz
- [`2aee2fcd`](https://github.com/Patrontrox/tequila/commit/2aee2fcdff55e0423118e4fd74517081780e9ada) Documentos y textos del launcher
- [`11340adc`](https://github.com/Patrontrox/tequila/commit/11340adcc265c7ae52d5a12355260554e1911f50) Lista de cambios: menos esperas
