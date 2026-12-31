// More rays for the sun's shadow ("Ray-traced sun shadows" at Ultra): a traced program runs the code of the next finer one of its kind, so a tile
// of 16x16 pixels gets two rays where it got one: all its pixels for half of them, half for a quarter, a quarter for an eighth. Which tiles are
// worth how much stays the engine's choice.
//
// Why the code fits: the programs of a kind bind the same, read their tiles from the same list and write the same pictures, and in the engine's own
// frames a tile goes from one to the other. They differ in the groups a tile has: 8 for all pixels, 4 for half, 2 for a quarter, 1 for an eighth.
// So a group here does the work of two of the finer program's, one after the other. After Fidelity (808squigg), which does so for the half rate,
// GPL-3.0-or-later.
//
// A file of this folder is compiled under its own hash as a second form (`larp-pack`: FINER). It includes the finer program with `main` named
// otherwise, and then this.

[WaveSize(32)]
[numthreads(32, 1, 1)]
void main(uint3 group_id : SV_GroupID, uint lane : SV_GroupIndex)
{
    // (The list's place of a group: its number, and the first of this part of the dispatch, which the program adds by itself.)
    uint first = asuint(_62_m0[1u]).w;
    uint group = group_id.x + first;
#ifdef FINER_ALL_PIXELS
    // Two groups beside each other in a row, and those of the lower half of 8x8 pixels behind both: the two halves of a block together
    // (sun_block.hlsli).
    uint top = ((group & ~1u) << 1u) | (group & 1u);
    const uint step = 2u;
    sun_block_start();
#else
    uint top = group << 1u;
    const uint step = 1u;
#endif
#ifdef FINER_LANE
    gl_LocalInvocationIndex = lane;
#endif
    [loop] for (uint k = 0u; k < 2u; k++)
    {
        gl_WorkGroupID = uint3(top + step * k - first, group_id.yz);
        rt_contribution = 0u;
        rt_geometry = 0u;
        rt_primitive = 0u;
        comp_main();
    }
#ifdef FINER_ALL_PIXELS
    sun_block_store(asuint(_62_m0[1u]).y + 320u);
#endif
}
