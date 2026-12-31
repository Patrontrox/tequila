#ifndef PT_GLOW_HLSLI
#define PT_GLOW_HLSLI

// What glows by itself: signs, screens, lit windows. No record we know says which surfaces do, but the picture of the frame before shows it. Where a ray
// met something that is on the screen, and that picture has it far brighter than sun, lamps and stored light make it, the rest is its own light
// (src/render/raw_seen.rs keeps the picture, src/render/pt/reuse.rs where its camera stood).
//
// Only what is over white in the picture and over four times what we found counts, so that light which merely bounces is not counted twice, and a
// sign is at most so bright: rays that find a small one are few, and each would be a white dot.

static const float GLOW_FROM   = 1.0;
static const float GLOW_BEYOND = 4.0;
static const float GLOW_MOST   = 8.0;
// What is as smooth as this shows the glow of something else.
static const float GLOW_ROUGH  = 0.15;
static const uint  EXPOSURE_SHADED_FROM_PICTURE = 0u;
static const uint  EXPOSURE_PICTURE_FROM_SHADED = 4u;
// (Behind the reasons and their cases.)
static const uint  STAT_GLOWS = STAT_REAL_OOB_SUBCASES + PT_OOB_SUBCASES;

static uint pt_glowed = 0u;

// Where a camera at the origin shows P, from 0 to 1. False: behind it or beside the picture.
bool PtShownAt(float3 P, float3 x, float3 y, float3 z, out float2 uv, out float far) {
    far = dot(P, z) / dot(z, z);
    uv = 0.0;
    if (!(far > 0.0)) return false;
    uv = float2(0.5 + 0.5 * dot(P, x) / (dot(x, x) * far), 0.5 - 0.5 * dot(P, y) / (dot(y, y) * far));
    return all(uv > 0.0) && all(uv < 1.0);
}

// The own light of what a ray met, `found` being all the light known to leave it.
float3 PtGlow(Surface hit, float3 found) {
    [branch] if (pt_scene_pad2 == 0u || hit.roughness < GLOW_ROUGH || dot(hit.Ng, hit.P) >= 0.0) return 0.0;
    float2 uv;
    float z;
    if (!PtShownAt(hit.P, ray_x, ray_y, ray_z, uv, z)) return 0.0;
    int2 at = clamp(int2(floor(uv * float2(size) + jitter)), 0, int2(size) - 1);
    float depth = DepthAt(at);
    if (IsSky(depth) || !(abs(LinearZ(depth) - z) < 0.05 + 0.02 * z)) return 0.0;
    if (!PtShownAt(hit.P + pt_seen_step, pt_seen_x, pt_seen_y, pt_seen_z, uv, z)) return 0.0;
    bool scaled, shown;
    float shaded_from_picture = ReadExposureWord(EXPOSURE_SHADED_FROM_PICTURE, scaled);
    float picture_from_shaded = ReadExposureWord(EXPOSURE_PICTURE_FROM_SHADED, shown);
    if (!scaled || !shown) return 0.0;
    Texture2D<float4> picture = ResourceDescriptorHeap[pt_scene_pad2];
    float3 there = max(picture.SampleLevel(pt_linear_clamp, uv, 0.0).rgb * shaded_from_picture, 0.0);
    float bright = PtBrdfLuma(there);
    float white = bright * picture_from_shaded;
    if (!PtFinite3(there) || !(white > GLOW_FROM) || !(bright > GLOW_BEYOND * PtBrdfLuma(found))) return 0.0;
    pt_glowed = 1u;
    return max(there * min(1.0, GLOW_MOST / white) - found, 0.0);
}

void PtFlushGlow() {
    uint n = WaveActiveSum(pt_glowed);
    if (WaveIsFirstLane() && n != 0u) stats.InterlockedAdd(4u * STAT_GLOWS, n);
}

#endif
