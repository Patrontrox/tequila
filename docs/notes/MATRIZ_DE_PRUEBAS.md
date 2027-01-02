# Matriz de pruebas de la página «Pruebas»

Para cada interruptor: cómo viene, qué clase de prueba hay hoy y qué falta medir en una gráfica de verdad (RTX 5070 Ti). Estado a 1 de enero de 2027.

Clases de prueba, de menos a más: **código** (solo leído), **sintética** (prueba automática con datos inventados o con tarjeta por software), **GPU real** (medida fuera del juego),
**en juego**. Nada de esta tabla está medido en GPU real por nosotros; «en juego» quiere decir que el dueño lo usó y no vio fallos, no que haya cifras.

| Interruptor | Viene | Prueba de hoy | Qué falta |
|---|---|---|---|
| `steady_leaves` | sí, desde test.28 | en juego, sin cifras | vídeo de árboles con viento, sí y no |
| `engine_functions` | no | dos en juego, sin cifras; tres nuevas solo con tests. Mandy midió unos 0,5 ms menos en una RTX 4070 portátil | ms de procesador en calle llena, sí y no |
| `leaf_shadows` | sí, desde test.28 | código | captura de sombra de palmera al mediodía |
| `fine_hair` | sí | código | captura de un primer plano |
| `facade_programs` | sí | sintética | capturas de fachadas; paredes negras |
| `written_parts` | sí | sintética | ms de procesador con rayos en calle llena, sí y no; cambia al momento |
| `ray_groups` | sí | sintética | tiempo de gráfica de los reflejos en un interior con muchos materiales, cámara fija, sí y no, 3 pasadas; capturas iguales |
| `steadyGlow` (launcher) | sí | código; las pruebas de EngineHook con el programa interpretado | vídeo de noche con farolas a más de 60 m, y de niebla en los faros de un coche, sí y no (prepara shaders) |
| `shorter_lights` | no | sintética: ocho formas dibujadas junto a las anteriores con tarjeta por software | ms de gráfica de noche con muchas farolas, no y sí (reinicio) |
| `shared_rays` | no | sintética | memoria de vídeo y capturas de agua y cristales sin path tracing, no y sí (reinicio) |
| `fine_reflections` | sí | sintética | ms de gráfica con rayos en Ultra, sí y no, en calle mojada con palmeras |
| `farther_reflections` | no | sintética | ms de gráfica y vídeo en carretera mojada con tráfico, sí y no; cambia al momento |
| `lighting_parts` | auto: sí en un 9700X con gráfica dedicada | sintética | ms de procesador en calle llena, sí y no |
| `workers_look` | sí | sintética | fps medios y percentil 99 en calle llena, sí y no |
| `lights_first` | no | sintética | percentil 99 en calle llena de noche, no y sí (cambia al momento) |
| `workers_yield` | no | sintética | fps medios y percentil 99 en calle llena, no y sí (cambia al momento) |
| `cores_apart` | no | sintética | percentil 99 en la misma ruta, no y sí (al reiniciar) |
| `gates_apart` | sí | sintética | sombra de una verja abierta junto a otras cerradas, con RT, no y sí (cambia al momento) |
| `fast_reads` | sí | sintética | fps medios y percentil 99 en la misma ruta, no y sí (cambia al momento) |
| `card_load` | no | código | cuelgues en 20 arranques en frío y los 10 primeros fotogramas tras un corte a negro, no y sí (reinicio) |
| `see_through_ahead` | sí | sintética | tirones al ver por primera vez cristales y objetos transparentes (reinicio; con no y sí, mirar en el registro "pipelines no list has") |
| `side_by_side` | auto: sí en NVIDIA | sintética | ms de gráfica de noche con farolas, sí y no |
| `reflex_within` | sí | sintética | latencia con Reflex |
| `glass_guard` | sí | código | nada: evita un cierre conocido |
| `traced_light`, `traced_view`, `traced_glow`, `traced_bounces` | normal, no, sí, 1 | sintética | capturas y ms por nivel |
| `full_paths` | no | sintética: un cuadro entero con tarjeta por software | ms en Bajo y Normal con DLSS Rendimiento y RR; capturas de noche, interior y agua |
| `traced_lamps` | no | sintética | captura de noche junto a farolas; luz que atraviese paredes finas |
| `lively_reflections`, `mirror_screen` | no, su luz | sintética | vídeo de suelo mojado |
| `traced_mirrors`, `traced_water`, `traced_glass` | no, sí, sí | sintética | captura de escaparate y de canal, ms |
| `vertex_shapes` | sí | sintética | ms de gráfica, sí y no |
| `rr_water` | sí, desde test.28 | sintética | vídeo de agua en movimiento |
| `tick_pacing` | prueba | sintética | tiempos entre cuadros con x3 y x4 |
| `texture_pacing` | normal | sintética | vídeo de un giro rápido en coche |
| `memory_guard` | no | sintética | 20 minutos de juego con la memoria casi llena |
| `far_simulation` | no | ninguna: solo compila y compara el programa | ms de procesador y fps en una calle llena de día, sí y no; mirar cómo se mueve la gente a lo lejos |
| `less_ram` | no | sintética | registro de una sesión, sí y no |
| `more_textures` | no | medida por otros (RTX 4090, clásica) | la misma vuelta en coche dos veces, sí y no: tirones y memoria de la gráfica; cambia al momento |
| `detailed_log` | no | sintética | nada: es para medir |

Sin interruptor, con variable en Debug (cambiar estas tres prepara otra vez los shaders afectados): `LARP_WATER_CELLS`, `LARP_TOWER_WINDOWS`, `LARP_RAIN_WIDTH`. Prueba de hoy: sintética, instrucción
a instrucción. Falta: captura de cristal bajo el agua, vídeo de rascacielos de noche y de lluvia.

## Cómo medir sin engañarse

1. Mismo sitio, misma hora y mismo tiempo del juego; un solo interruptor cada vez.
2. Un minuto cada vez, en orden sí, no, no, sí. El registro de la sesión da la mediana y los percentiles 95 y 99 de los tiempos entre cuadros.
3. Para gráficos, el límite de fps quitado y la gráfica por encima del 95 %; para procesador, al revés.
4. Los cambios menores que la diferencia entre los dos «sí» no cuentan.
