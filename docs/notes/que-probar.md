# Qué encender para probar

Lista única y acumulada: todo lo añadido desde `v1.0.1-shiraz.1`, la última versión que probó el dueño. Se actualiza con cada versión de prueba.
Lo que no sale aquí se deja como esté. Nada de esto lo hemos visto en el juego: está comprobado con pruebas automáticas o con una tarjeta por software.

Pensada para: RTX 5070 Ti, Ryzen 7 9700X, 32 GB, 2560x1440, versión nativa.

## Paso 1. Antes de abrir el juego (en el launcher)

### Pestaña de trazado de rayos

| Opción | Ponla en |
|---|---|
| VIPT Path Tracing | Activado |
| Perfil de VIPT | Normal |
| Comparación de VIPT | Desactivado |
| Ray Reconstruction | Activado (VIPT lo necesita, igual que DLSS y el trazado de rayos) |
| Luces estables en el agua | Medio |
| Sombras de hojas con menos grano | Activado |

Solo puede funcionar un path tracing a la vez. «Path Tracing» y «Path Tracing completo» se quedan desactivados en esta ronda.

### Pestaña Pruebas: hay que encenderlas a mano

| Opción | Ponla en | Cuándo cuenta |
|---|---|---|
| Luz estable en las hojas | Activado | al momento |
| Sombras de hojas de PS5 Pro | Activado | al abrir el juego |
| Shaders de luz más cortos | Activado | al abrir el juego |
| Reflejos con menos memoria de vídeo | Activado (con VIPT espera sin hacer nada; actúa en la ronda sin path tracing) | al abrir el juego |
| Coches y gente en reflejos lejanos | Activado | al momento |
| Reflejos con más vida | Activado | al abrir el juego |
| Agua en Ray Reconstruction | Activado | al momento |
| La luz va primero | Activado | al momento |
| Los hilos ceden el sitio | Activado | al momento |
| Un núcleo para cada hilo de dibujo | Activado | al abrir el juego |
| Funciones del motor más rápidas | Activado | al abrir el juego |
| Menos RAM | Activado | al abrir el juego |

### Pestaña Pruebas: ya vienen encendidas, solo comprueba que siguen así

Pelo fino, Nuestros shaders de fachadas, Reflejos con más detalle, Cada verja con su propia sombra, Lectura rápida de la memoria gráfica, Objetos transparentes
listos antes de jugar, Hilos siempre atentos, Reflex dentro del fotograma, Cristales rotos en RTX 50, Formas como programas de vértices. En «Auto»: Iluminación en
paralelo y Trabajo de gráfica en paralelo. En «Probar ambos»: Ritmo de los fotogramas de x3 a x6.

### EngineHook

| Opción | Dónde | Ponla en |
|---|---|---|
| Almacén rápido de texturas (DirectStorage) | página principal | 32 GB. Desactivado si usas mods de texturas |
| Reparación de scripts en memoria | Avanzado, «Compatibilidad y desarrollador» | Activado |

### No las enciendas

- **Trabajo para la tarjeta en pantallas negras**: podía colgar el arranque en algunas NVIDIA.
- **Registro detallado para pruebas**: resta fps. Solo si hay que buscar un fallo.
- **Control de la memoria de vídeo**: solo si ves que se llenan los 16 GB.

## Paso 2. En el juego

1. El primer inicio tarda más: prepara shaders nuevos. Espera a que termine.
2. Juega unos 10 minutos: una calle llena de noche con farolas, una carretera mojada con tráfico, una zona con árboles de día, y una piscina o canal.
3. **Fin** quita y pone VIPT. **Mayús + Fin** parte la imagen: izquierda el juego, derecha VIPT. Haz una captura en cada sitio.
4. Apunta los fps con VIPT puesto y quitado en el mismo sitio.

## Paso 3. Las otras dos rondas (opcionales)

Cierra el juego entre una y otra. Todo lo demás se queda igual.

- **Ronda B, Path Tracing completo:** VIPT desactivado. En Pruebas, «Path Tracing completo» en Normal y DLSS en Rendimiento.
- **Ronda C, Path Tracing en Full:** VIPT y «Path Tracing completo» desactivados. «Path Tracing» en Full. En Pruebas: «Luz del Path Tracing completo» en Real, y activados «Luz de
  los carteles en el Path Tracing», «Path Tracing en las lámparas», «Path Tracing en los reflejos», «Path Tracing en el agua» y «Path Tracing en los cristales».
  Estas opciones no hacen nada en las otras rondas.

## Si algo va mal, qué apagar primero

| Lo que ves | Apaga |
|---|---|
| Luz de farolas rara, cuadros oscuros o de otro color | Shaders de luz más cortos |
| Parpadean las farolas o sus sombras | Trabajo de gráfica en paralelo |
| Reflejos con manchas o restos de otra cosa (sin path tracing) | Reflejos con menos memoria de vídeo |
| Paredes negras | Nuestros shaders de fachadas |
| Falta un objeto o parpadea su forma | Formas como programas de vértices |
| Tirones nuevos en la ciudad | Un núcleo para cada hilo de dibujo; después Los hilos ceden el sitio |
| Texturas que no cargan o tirones al conducir rápido | Almacén rápido de texturas |
| Se cierra o se cuelga | Menos RAM y Funciones del motor más rápidas; guarda el registro |
| Muy pocos fps | Perfil de VIPT en Light; después Reflejos con más vida |

Con todo encendido a la vez se sabe si el conjunto va bien, no qué opción da o quita fps. Para eso hay que cambiar una sola cada vez (`MATRIZ_DE_PRUEBAS.md`).
