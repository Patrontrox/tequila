// One texel of what an upscaler reads without what is no number, for clean.hlsl: Tequila's crates/larp-gpu/src/dlss/sanitize.rs (GPL-3.0-or-later).
float clean(float v, bool non_negative)
{
    if (!isfinite(v))
        return 0.0;
    return non_negative ? max(v, 0.0) : v;
}
float4 larp_clean(float4 v, bool non_negative)
{
    return float4(clean(v.x, non_negative), clean(v.y, non_negative),
                  clean(v.z, non_negative), clean(v.w, non_negative));
}

// What stands in for the broken colour at `at`: the mean of the finite ones
// around it, one texel away, else two, four, eight or sixteen; 0 where all of
// them are broken. (With four at most the middle of a wider patch came out
// black.) For `endless` light the brightest of them, for it was brighter than
// all. After Mandy's `a2985df87` by underlight3d. The brightest of three or more is left out, so a lone spark beside it
// is not made wider; it never goes into the sum, where it would round the
// colours of a dark place away. `size` texels of `from` are in use.
float3 larp_around(Texture2D<float4> from, int2 at, int2 size, bool endless)
{
    float4 sum = 0.0;
    float3 top = 0.0;
    [loop] for (int reach = 1; reach <= 16 && sum.w == 0.0; reach *= 2)
    {
        top = 0.0;
        [loop] for (uint i = 0; i < 9; i++)
        {
            int2 beside = at + reach * (int2(i % 3, i / 3) - 1);
            if (all(beside >= 0) && all(beside < size))
            {
                float3 v = from.Load(int3(beside, 0)).rgb;
                if (all(isfinite(v)))
                {
                    v = max(v, 0.0);
                    bool brighter = dot(v, 1.0) > dot(top, 1.0);
                    sum += float4(brighter ? top : v, 1.0);
                    top = brighter ? v : top;
                }
            }
        }
        sum += sum.w > 2.0 ? float4(0.0, 0.0, 0.0, -1.0) : float4(top, 0.0);
    }
    return endless ? top : sum.rgb / max(sum.w, 1.0);
}

// The texel at `at`; with `fill`, a broken colour takes those around it.
float4 larp_texel(Texture2D<float4> from, int2 at, int2 size, bool fill)
{
    float4 v = from.Load(int3(at, 0));
    [branch] if (fill && !all(isfinite(v.rgb)))
    {
        // (Endless darkness is none: as if it were no number.)
        bool3 endless = or(isfinite(v.rgb), asuint(v.rgb) == 0x7f800000u);
        v.rgb = larp_around(from, at, size, all(endless));
    }
    return v;
}
