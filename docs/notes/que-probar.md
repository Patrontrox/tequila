# Qué encender para probar

Lista única y acumulada: todo lo añadido desde `v1.0.1-shiraz.1`, la última versión que probó el dueño. Se actualiza con cada versión de prueba.
Lo que no sale aquí se deja como esté. Nada de esto lo hemos visto en el juego: está comprobado con pruebas automáticas o con una tarjeta por software.

Pensada para: RTX 5070 Ti, Ryzen 7 9700X, 32 GB, 2560x1440, versión nativa.

## Paso 1. Antes de abrir el juego (en el launcher)

### Windows (opcional, una sola vez)

Configuración de Windows, «Para desarrolladores», **Modo de desarrollador: activado**. El juego ya pide que el controlador no recompile shaders mientras juegas, pero Windows solo lo
permite con ese modo. Quien lo midió (versión clásica, RTX 4090) vio desaparecer un tirón que se repetía; sus peores fotogramas mejoraron un 15,7 %. Hace que Windows acepte programas sin
firmar por otras vías: si no quieres, sáltatelo. En el registro sale `the driver compiles no programs anew beside the game`.

### Pestaña de trazado de rayos

| Opción | Ponla en |
|---|---|
| VIPT Path Tracing | Activado |
| Perfil de VIPT | Normal |
| Comparación de VIPT | Desactivado |
| Ray Reconstruction | Activado (VIPT lo necesita, igual que DLSS y el trazado de rayos) |
| Luz indirecta estable | Activado |
| Luces estables en el agua | Medio |
| Sombras de hojas con menos grano | Activado |

Solo puede funcionar un path tracing a la vez. «Path Tracing» y «Path Tracing completo» se quedan desactivados en esta ronda.

### Pestaña Pruebas: lo único que hay que encender a mano

| Opción | Ponla en | Cuándo cuenta |
|---|---|---|
| Copiar solo lo escrito (a partir de la test.29, ya viene encendido) | Activado | al momento |
| Reflejos sin trabajo vacío (a partir de la test.29, ya viene encendido) | Activado | al momento |
| Halos y niebla más estables (a partir de la test.29, ya viene encendido) | Activado | al abrir el juego; si lo cambias, prepara shaders otra vez |
| Shaders de luz más cortos | Activado | al abrir el juego |
| Coches y gente en reflejos lejanos | Activado | al momento |
| Reflejos con más vida | Activado | al abrir el juego |
| La luz va primero | Activado | al momento |
| Los hilos ceden el sitio | Activado | al momento |
| Un núcleo para cada hilo de dibujo | Activado | al abrir el juego |
| Funciones del motor más rápidas | Activado | al abrir el juego |
| Simular menos lo lejano (a partir de la test.29) | Activado | al abrir el juego |
| Menos RAM | Activado | al abrir el juego |
| Conservar más texturas (a partir de la test.29) | Activado | al momento |

«Funciones del motor más rápidas» trae tres más desde la test.29. Con «Reflejos con más vida» encendido, una de ellas (`lines`) se queda como la del juego: las dos tocan el mismo sitio y manda la imagen.

«Reflejos con menos memoria de vídeo» sale plegado mientras VIPT está puesto: no hace nada con path tracing.

### Ya no están en Pruebas: la versión estable de Tequila también los tiene

Si alguna vez los apagaste a mano, siguen apagados: compruébalo.

| Opción | Dónde está ahora | Cómo viene |
|---|---|---|
| Luz estable en las hojas (necesita Luz indirecta estable) | Trazado de rayos | encendida, antes no |
| Sombras de hojas de PS5 Pro | Trazado de rayos | encendida, antes no |
| Agua en Ray Reconstruction | Trazado de rayos | encendida, antes no |
| Pelo fino | pestaña del upscaler | encendido |
| Ritmo de los fotogramas de x3 a x6 | generación de fotogramas | Probar ambos |
| Iluminación en paralelo, Nuestros shaders de fachadas, Cristales rotos en RTX 50 | Avanzado | encendidos o en Auto |
| Control de la memoria de vídeo, Texturas al girar la cámara | Avanzado | apagado y Normal, como en la estable: a cambio de sitio dan texturas menos nítidas |

Lo que en Pruebas queda bajo «Más opciones» ya viene encendido o sirve para medir: no hace falta tocarlo.

### EngineHook

| Opción | Dónde | Ponla en |
|---|---|---|
| Almacén rápido de texturas (DirectStorage) | página principal | 32 GB. Desactivado si usas mods de texturas |
| Reparación de scripts en memoria | Avanzado, «Compatibilidad y desarrollador» | Activado |

### No las enciendas

- **Trabajo para la tarjeta en pantallas negras**: podía colgar el arranque en algunas NVIDIA.
- **Registro detallado para pruebas**: resta fps. Solo si hay que buscar un fallo.
- **Control de la memoria de vídeo** (en Avanzado): solo si ves que se llenan los 16 GB.

## Paso 2. En el juego

1. El primer inicio tarda más: prepara shaders nuevos. Espera a que termine. Con la test.29 se preparan **todos** una vez, y la caché rápida de texturas empieza vacía.
2. Juega unos 10 minutos: una calle llena de noche con farolas, una carretera mojada con tráfico, una zona con árboles de día, y una piscina o canal.
3. **Fin** quita y pone VIPT. **Mayús + Fin** parte la imagen: izquierda el juego, derecha VIPT. Haz una captura en cada sitio.
4. Apunta los fps con VIPT puesto y quitado en el mismo sitio.

## Paso 3. Las otras rondas (opcionales)

Cierra el juego entre una y otra. Todo lo demás se queda igual.

- **Ronda sin path tracing:** los tres desactivados y «Reflejos con menos memoria de vídeo» activado. Sirve además para saber cuántos fps cuesta VIPT.
- **Ronda B, Path Tracing completo:** VIPT desactivado. En Pruebas, «Path Tracing completo» en Normal y DLSS en Rendimiento.
- **Ronda C, Path Tracing en Completo:** VIPT y «Path Tracing completo» desactivados. «Path Tracing» en Completo. En Pruebas: «Luz del Path Tracing completo» en Real, y activados «Luz de
  los carteles en el Path Tracing», «Path Tracing en las lámparas», «Path Tracing en los reflejos», «Path Tracing en el agua» y «Path Tracing en los cristales».
  Estas opciones salen plegadas en las otras rondas, porque no hacen nada.

## Si algo va mal, qué apagar primero

| Lo que ves | Apaga |
|---|---|
| Luz de farolas rara, cuadros oscuros o de otro color | Shaders de luz más cortos |
| Manchas en la sombra de las hojas con viento | Sombras de hojas de PS5 Pro |
| Parpadean las farolas o sus sombras | Trabajo de gráfica en paralelo |
| Reflejos con manchas o restos de otra cosa (sin path tracing) | Reflejos con menos memoria de vídeo |
| Paredes negras | Nuestros shaders de fachadas |
| Falta un objeto o parpadea su forma | Formas como programas de vértices |
| La gente o los coches a lo lejos se mueven a saltos, o se cierra al arrancar | Simular menos lo lejano |
| Tirones nuevos en la ciudad | Un núcleo para cada hilo de dibujo; después Los hilos ceden el sitio |
| Texturas que no cargan o tirones al conducir rápido | Almacén rápido de texturas |
| Se cierra o se cuelga | Menos RAM y Funciones del motor más rápidas; guarda el registro |
| Muy pocos fps | Perfil de VIPT en Light; después Reflejos con más vida |

Con todo encendido a la vez se sabe si el conjunto va bien, no qué opción da o quita fps. Para eso hay que cambiar una sola cada vez (`MATRIZ_DE_PRUEBAS.md`).
