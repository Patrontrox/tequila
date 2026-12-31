#ifndef PT_FURTHER_HLSLI
#define PT_FURTHER_HLSLI

// Light that came round another corner: from the surface a ray met, one more goes on, and what that meets is lit by the sun, the lamps and what
// glows, once or twice over (the setting traced_bounces). It stands where the title's stored light of that surface was, which is taken behind the
// last one, so that nothing is counted twice.

static const uint  PT_SCENE_FURTHER_SHIFT = 16u;
static const uint  PT_SCENE_FURTHER_MASK  = 3u;
// A lamp mirrored in a smooth surface that only a stray ray meets is a white dot; so smooth is it there at most.
static const float FURTHER_SMOOTHEST = 0.5;

struct PtFurtherLight {
    float3 sun;
    bool   has_sun;
    bool   has_lights;
    PtIcHandle probes;
    bool   has_probes;
    float  shaded_from_probes;
    float3 sky;
};

uint PtFurtherRays() { return (pt_scene_flags >> PT_SCENE_FURTHER_SHIFT) & PT_SCENE_FURTHER_MASK; }

float3 PtStoredLight(PtFurtherLight light, float3 P, float3 Ng, float3 facing) {
    float3 irradiance;
    [branch] if (light.has_probes && PtSampleBindlessIc(light.probes, P + Ng * max(0.05, 0.0018 * length(P)), facing, irradiance)) {
        return max(light.shaded_from_probes * irradiance * PT_INV_PI, 0.0);
    }
    return 0.0;
}

// What arrives at `at` from all around, as light that leaves a white surface there: by `rays` rays one behind the other.
float3 PtArrivesFurther(PtFurtherLight light, Surface at, uint rays, inout uint state) {
    float3 sum = 0.0;
    float3 through = 1.0;
    [loop] for (uint i = 0u; i < rays; ++i) {
        float3 T, B;
        Basis(at.Ns, T, B);
        float3 dir = CosineHemisphere(at.Ns, T, B, WhiteNoise2(state));
        if (dot(dir, at.Ng) <= 0.0) return sum;
        float3 origin = at.P + at.Ng * max(0.015, 0.0018 * length(at.P));
        Surface next;
        uint status = TraceSurface(origin, dir, RAY_START, NEAR_RAY, DIFFUSE_MASK, next);
        if (status == PT_STATUS_MISS) {
            float3 sky = light.sky;
            float3 stored = PtStoredLight(light, at.P, at.Ng, dir);
            return sum + through * (any(stored > 0.0) ? stored : sky);
        }
        if (status != PT_STATUS_HIT) {
            return sum + through * saturate(bounce_albedo > 0.0 ? bounce_albedo : 0.5) * PtStoredLight(light, next.P, next.Ng, next.Ng);
        }
        next.roughness = max(next.roughness, FURTHER_SMOOTHEST);
        float3 own = max(next.Le, 0.0);
        float NoL = dot(next.Ns, to_sun);
        [branch] if (light.has_sun && NoL > 0.0 && dot(next.Ng, to_sun) > 0.0) {
            float seen = 0.0;
            if (TraceVisibility(next.P + next.Ng * max(0.015, 0.0018 * length(next.P)), to_sun, NEAR_RAY, SunKinds(), seen) != PT_STATUS_UNKNOWN) {
                own += EvalBSDF(next, -dir, to_sun) * light.sun * (NoL * seen);
            }
        }
        [branch] if (light.has_lights) {
            bool unknown = false;
            float3 lamps = EstimateLocalRIS(next, -dir, state, unknown);
            if (!unknown) own += lamps;
        }
        sum += through * own;
        through *= PtDiffuseAlbedo(next);
        at = next;
    }
    return sum + through * PtStoredLight(light, at.P, at.Ng, at.Ns);
}

#endif
