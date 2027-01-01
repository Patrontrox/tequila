// 48e74d16cbfa45e3, pixel: tiled lighting without the sun, in a shorter form.
#ifndef QUAD_MASK
// BINDS: 42fdd800ffe05c54
#define BY_HEAP
#else
// BINDS: 734ee5d5ecc0cbad
#endif
#define WITHOUT_SUN
#define STENCILS float4
#include "../tiled_lighting.hlsli"
