// Reflections by path tracing (src/render/pt/mirror.rs). For each pixel whose reflection the title traced a ray for, one of ours is traced by how the
// surface shines, and what it meets is lit by the sun, every lamp of the frame, its own glow and, behind that, the title's stored light. A surface that
// mirrors itself has one ray more.
//
// The title's sample stays where ours has nothing better: the sky, what cannot be read, what is far (the air between is in the title's alone), and what
// the picture shows, for that has its finished light already. It stays as well where it is far brighter than ours and bright in the picture: which
// surfaces glow is in no record we know (Surface.Le is always nought), so a sign would be a dark one in our mirror.

#define PT_NO_BIN_DIAG
#include "pt_gi_shared.hlsli"

// Of the scene's constants, words that nothing else reads in this program.
#define RAYS_SLOT     pt_probe_mode
#define DISTANCE_SLOT pt_scene_pad0
#define MIRROR_FLAGS  pt_scene_pad1
// For water: the depth of what the picture shows, as in_depth is then that of the water. For glass: the layer of the panes.
#define SHOWN_SLOT    pt_scene_pad2
#define PANES_SLOT    pt_scene_pad2

static const uint  KEEPS_SEEN = 1u;
static const uint  HALF_RAYS  = 2u;
// The surfaces are those of water, kept by the pass for Ray Reconstruction (shaders/guides.hlsl): how rough in six bits, and above them whose they are.
static const uint  WATER      = 4u;
static const uint  WATER_TURN_SHIFT = 8u;
// The surfaces are panes of glass, in two words each: how it faces in three bytes with how rough above them in five bits, and its depth.
static const uint  GLASS      = 8u;
static const uint  EXPOSURE_SHADED_FROM_SAMPLE = 0u;
static const uint  EXPOSURE_SHOWN_FROM_SHADED  = 4u;
static const uint  STAT_MIRROR_GLOWS = STAT_REAL_NO_EXPOSURE;
static const float GLOWS_FROM   = 1.0;
static const float GLOWS_BEYOND = 4.0;
static const float FARTHEST = 200.0;
// A lamp in a mirror in a mirror is a few white dots in a hundred pictures. So smooth is what a ray meets at most.
static const float SMOOTHEST_HIT = 0.25;
static const float MIRRORS_BELOW = 0.45;
static const float MIRRORS_FROM  = 0.15;
static const float MOST = 64512.0;

struct Mirror {
    float3 live_sun;
    bool   has_sun;
    bool   has_lights;
    bool   ic_usable;
    float  shaded_from_cache;
    PtIcHandle ic;
};

float3 Kept(Mirror m, float3 at, float3 facing) {
    float3 light = 0.0;
    [branch] if (m.ic_usable) {
        float3 found;
        if (PtSampleBindlessIc(m.ic, at, facing, found)) light = max(m.shaded_from_cache * found * PT_INV_PI, 0.0);
    }
    return light;
}

float3 Off(Surface hit) { return hit.P + hit.Ng * max(0.05, 0.0018 * length(hit.P)); }

// The light that leaves what a ray met, without what it mirrors.
float3 Shade(Mirror m, Surface hit, float3 V, inout uint state, inout uint sun_lit, inout uint lamp_lit) {
    float3 light = max(hit.Le, 0.0);
    Surface lit = hit;
    lit.roughness = max(hit.roughness, SMOOTHEST_HIT);
    float NoL = dot(hit.Ns, to_sun);
    [branch] if (m.has_sun && NoL > 0.0 && dot(hit.Ng, to_sun) > 0.0) {
        float seen = 0.0;
        TraceVisibility(hit.P + hit.Ng * max(0.015, 0.0018 * length(hit.P)), to_sun, NEAR_RAY, SunKinds(), seen);
        if (seen > 0.0) {
            sun_lit += 1u;
            light += EvalBSDF(lit, V, to_sun) * m.live_sun * (NoL * seen);
        }
    }
    [branch] if (m.has_lights) {
        bool unknown = false;
        float3 lamps = EstimateLocalRIS(lit, V, state, unknown);
        if (!unknown && any(lamps > 0.0)) {
            lamp_lit += 1u;
            light += lamps;
        }
    }
    return light + PtDiffuseAlbedo(hit) * Kept(m, Off(hit), hit.Ns);
}

// Whether the picture shows this place.
bool OnScreen(Surface hit) {
    float z = dot(hit.P, ray_z) / dot(ray_z, ray_z);
    if (!(z > 0.0) || dot(hit.Ng, hit.P) >= 0.0) return false;
    float2 ndc = float2(dot(hit.P, ray_x) / dot(ray_x, ray_x), dot(hit.P, ray_y) / dot(ray_y, ray_y)) / z;
    int2 at = int2(floor(float2(0.5 + 0.5 * ndc.x, 0.5 - 0.5 * ndc.y) * float2(size) + jitter));
    if (any(at < 0) || any(at >= int2(size))) return false;
    float depth = DepthAt(at);
    [branch] if ((MIRROR_FLAGS & WATER) != 0u) {
        Texture2D<float> shown = ResourceDescriptorHeap[SHOWN_SLOT];
        depth = abs(shown.Load(int3(at, 0)));
    }
    return !IsSky(depth) && abs(LinearZ(depth) - z) < 0.05 + 0.02 * z;
}

// Where a surface throws what comes from V, by its microfacets. False: into itself.
bool Mirrored(float3 V, float3 Ns, float3 Ng, float alpha, float2 u, out float3 L) {
    float3 T, B;
    Basis(Ns, T, B);
    float3 H = PtSampleGgxVndfLocal(float3(dot(V, T), dot(V, B), dot(V, Ns)), alpha, u);
    L = normalize(reflect(-V, normalize(T * H.x + B * H.y + Ns * H.z)));
    return dot(L, Ns) > 0.0 && dot(L, Ng) > 0.0;
}

[RootSignature(PT_SCENE_BINDLESS_ROOT)]
[numthreads(8, 8, 1)]
void main(uint3 id : SV_DispatchThreadID) {
    uint2 px = id.xy;
    uint total = 0u, hits = 0u, misses = 0u, unknown = 0u, kept = 0u, sun_lit = 0u, lamp_lit = 0u, replaced = 0u, glows = 0u;
    if (all(px < size)) {
        float4 stock = in_stock.Load(int3(px, 0));
        gi_out[px] = stock;
        Texture2D<uint> rays = ResourceDescriptorHeap[RAYS_SLOT];
        uint word = rays[(MIRROR_FLAGS & HALF_RAYS) != 0u ? px >> 1u : px];
        float4 surface = in_normal.Load(int3(px, 0));
        float depth = DepthAt(px);
        bool there = true;
        if ((MIRROR_FLAGS & WATER) != 0u) {
            uint bits = uint(round(saturate(surface.w) * 255.0));
            there = (bits >> 6u) == ((MIRROR_FLAGS >> WATER_TURN_SHIFT) & 3u) && (bits & 63u) != 0u && any(surface.xyz > 0.0) && depth <= 1.0;
            surface.w = float(bits & 63u) / 63.0;
        }
        bool pane = (MIRROR_FLAGS & GLASS) != 0u;
        [branch] if (pane) {
            Texture2D<uint2> panes = ResourceDescriptorHeap[PANES_SLOT];
            uint2 of = panes.Load(int3(px, 0));
            float before = asfloat(of.y);
            // (Only a pane in front of what the picture shows. Greater is nearer.)
            there = (of.x & 0xFFFFFFu) != 0u && before > 0.0 && before <= 1.0 && before >= depth * 0.999;
            surface = float4(float3(of.x & 0xFFu, (of.x >> 8u) & 0xFFu, (of.x >> 16u) & 0xFFu) / 255.0, float((of.x >> 24u) & 31u) / 31.0);
            if (there) depth = before;
        }
        bool scaled, cached;
        float shaded_from_sample = ReadExposureWord(EXPOSURE_SHADED_FROM_SAMPLE, scaled);
        bool traced = there && word != 0xFFFFFFFFu && (word & 0x20000000u) == 0u;
        float z = LinearZ(depth);
        float3 P = Position(px, z);
        float3 V = normalize(-P);
        float3 Ns = DecodeTitleNormal(surface.xyz);
        [branch] if (traced && scaled && !IsSky(depth) && !LeftOfDivider(px) && surface.w >= 0.0 && surface.w <= 1.0 && dot(Ns, V) > 0.0) {
            // (The depth around it is not that of the pane.)
            float3 Ng = Ns;
            [branch] if (!pane) Ng = GeometricNormal(px, z, P, Ns);
            uint state = SeedPixel(px, frame_index ^ 0x51ED270Bu);
            uint seed_x = NextUint(state);
            float3 dir;
            [branch] if (Mirrored(V, Ns, Ng, max(1e-3, surface.w * surface.w), OwenSobol2(0u, uint2(seed_x, NextUint(state))), dir)) {
                total = 1u;
                Surface hit;
                uint status = TraceSurface(BiasedOrigin(P, Ng, z), dir, RAY_START, NEAR_RAY, DIFFUSE_MASK, hit);
                float went = length(hit.P - P);
                misses = uint(status == PT_STATUS_MISS);
                hits = uint(status == PT_STATUS_HIT);
                unknown = 1u - misses - hits;
                bool stays = hits == 0u || went > FARTHEST;
                if (!stays && (MIRROR_FLAGS & KEEPS_SEEN) != 0u && OnScreen(hit)) {
                    kept = 1u;
                    stays = true;
                }
                [branch] if (!stays) {
                    Mirror m = (Mirror)0;
                    bool refused = false;
                    m.live_sun = ResolveBounceLiveSun(refused);
                    m.has_sun = !refused && any(m.live_sun > 0.0) && dot(to_sun, to_sun) > 0.5;
                    m.has_lights = (pt_scene_flags & PT_SCENE_FLAG_LIGHTS_BOUND) != 0u && pt_pc_light_count > 0u;
                    m.ic = ResolveBindlessIc();
                    // (Its scale lies behind the other two only where the title's stored light goes with them.)
                    cached = false;
                    if (m.ic.valid) m.shaded_from_cache = ReadExposureWord(EXPOSURE_SHADED_FROM_CACHE, cached);
                    m.ic_usable = cached;

                    float3 back = -dir;
                    float3 light = Shade(m, hit, back, state, sun_lit, lamp_lit);
                    // What it mirrors itself: by a ray if it is much, else about as much as arrives from there.
                    float NoV = saturate(dot(hit.Ns, back));
                    float3 F = PtSchlickF(NoV, PtF0(hit));
                    float3 on = reflect(dir, hit.Ns);
                    float3 mirrored = Kept(m, Off(hit), on);
                    [branch] if (hit.roughness < MIRRORS_BELOW && PtBrdfLuma(F) > MIRRORS_FROM && NoV > 0.0
                                 && Mirrored(back, hit.Ns, hit.Ng, PtAlpha(hit), WhiteNoise2(state), on)) {
                        Surface behind;
                        uint second = TraceSurface(hit.P + hit.Ng * max(0.015, 0.0018 * length(hit.P)), on, RAY_START, NEAR_RAY, DIFFUSE_MASK, behind);
                        if (second == PT_STATUS_HIT) {
                            uint none = 0u;
                            mirrored = Shade(m, behind, -on, state, none, none);
                        }
                    }
                    light += F * mirrored;
                    bool shows;
                    float shown_from_shaded = ReadExposureWord(EXPOSURE_SHOWN_FROM_SHADED, shows);
                    float theirs = PtBrdfLuma(stock.rgb) * shaded_from_sample;
                    glows = uint(shows && theirs * shown_from_shaded > GLOWS_FROM && theirs > GLOWS_BEYOND * PtBrdfLuma(light));
                    if (glows == 0u && all(isfinite(light))) {
                        replaced = 1u;
                        gi_out[px] = float4(clamp(light / shaded_from_sample, 0.0, MOST), stock.a);
                        // (Ray Reconstruction is told how far this ray went, not the title's.)
                        if (DISTANCE_SLOT != 0u) {
                            RWTexture2D<float2> distances = ResourceDescriptorHeap[DISTANCE_SLOT];
                            distances[px] = float2(went, 0.0);
                        }
                    }
                }
            }
        }
    }
    uint4 a = WaveActiveSum(uint4(hits, misses, unknown, kept));
    uint4 b = WaveActiveSum(uint4(sun_lit, lamp_lit, total, replaced));
    uint c = WaveActiveSum(glows);
    if (WaveIsFirstLane()) {
        [unroll] for (uint i = 0u; i < 4u; ++i) if (a[i] != 0u) stats.InterlockedAdd(4u * i, a[i]);
        [unroll] for (uint k = 0u; k < 3u; ++k) if (b[k] != 0u) stats.InterlockedAdd(4u * (STAT_REAL_SUN_LIT + k), b[k]);
        if (b.w != 0u) stats.InterlockedAdd(4u * STAT_REAL_REPLACED, b.w);
        if (c != 0u) stats.InterlockedAdd(4u * STAT_MIRROR_GLOWS, c);
        stats.InterlockedMax(4u * STAT_TICK, frame_index);
    }
}
