// 922e1d0ee1e19a85, compute: the sun's shadow as in be6ce5d849d51127, where things stand in the way that let coloured light through (CS_ShadowRenderTiledCascadesAlphaCB).
//
// Where one lane of the console's wave has such a thing in its way, all on its path search the shadow's edge with 12 samples, however narrow it is. The first
// pixel looks for the edge of the coloured light in the same places, and takes its colour from up to nine others. So the waves meet twice more than there.
// The program of shaders/replace is the console's, instruction by instruction, with 17 meetings. The edge is averaged over two or four angles as there.
//
// After Mandy's `shaders/shorter/922e1d0ee1e19a85.compute.hlsl` (`5a1f8b06d` by OreoFR, GPL-3.0-or-later), which has the title's one angle.
//
// Build: dxc -T cs_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -I shaders/replace -Fo 922e1d0ee1e19a85.compute.dxil shaders/native/922e1d0ee1e19a85.compute.hlsl
#define SEE_THROUGH
#include "be6ce5d849d51127.compute.hlsl"
