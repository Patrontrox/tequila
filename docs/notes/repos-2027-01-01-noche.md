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

**CNF v2** (`v2027.01.01.10.14`, commit `ee424ca0e9`) está en `git.gtahub.st/recklessfish/cnf-v2`, copia del administrador de GTAHub. Solo hay un texto y el programa compilado (226 MB);
no publica el código. No lo hemos descargado. Lo que su texto y los complementos de otros cuentan:

- exige shader model 6.7, mallas, trazado de rayos 1.1 y VRS 2; DLSS, su generación de fotogramas (hasta x4) y Reflex; FSR en lo demás. Nosotros tenemos x6, DLSS 5 y XeSS;
- prepara los pipelines en la pantalla de carga con una lista que viene con el programa. Nosotros también;
- **convierte una vez el sonido del juego de XMA a PCM** (un minuto, 815 MB) y así no lo descodifica al jugar. Es la idea que nos falta mirar;
- guarda en disco texturas ya desempaquetadas (hasta 18 GB) y otros datos (hasta 10 GB). Nosotros: Fast-Stream y la caché de DirectStorage;
- no trae teclado ni ratón ni DLSS 5: otros los añaden. En una RX 9070 XT se ven cuadros de espejo en el suelo seco (`NeonSpecter/cnf2.0-blocky-shadows-workaround`).

Con código abierto sobre CNF (GPL-3.0): `Thanontos/CNF-Inevitable-Build` (GTAHub, 1.0.18 del 23 de diciembre, versión clásica) y `fsamareanu/CNF-Larp-Custom` (GitHub, de hoy, medido en una
RTX 4090). Leídos sus cambios escritos, no su código. Están los primeros en `pendientes.md`.
