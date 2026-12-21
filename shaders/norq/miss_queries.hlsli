// VIking: a stand-in for inline ray queries on cards without DXR (LARP_RAY_QUERIES=miss).
//
// The no-RT build of the replacement shaders (apps/larp/build.rs) copies each source, puts this
// file first and spells every `RayQuery<flags>` as `VikingMissQuery`. Every trace is then a
// miss, as a ray against an empty structure is: Proceed() gives false at once, CommittedStatus()
// is COMMITTED_NOTHING and CommittedRayT() is the ray's TMax (DXR's value on a miss, which the
// translator's own miss path keeps too). The candidate and committed getters are never reached
// on a miss; they return zeros so that each program still compiles unchanged.
//
// A program built with VIKING_MISS_OCCLUDED (the irradiance cache's sun visibility, from AURA)
// is told every ray hit instead: COMMITTED_TRIANGLE_HIT at the ray's TMax. Otherwise the sun
// would reach every probe, indoors too, and light rooms and fog in daytime.
//
// Structures are read as raw buffers: a program that only traces against one declares no
// structure view, and the compiler drops the unused binding.
#ifndef VIKING_MISS_QUERIES_HLSLI
#define VIKING_MISS_QUERIES_HLSLI

#define RaytracingAccelerationStructure ByteAddressBuffer

struct VikingMissQuery
{
    float tmax;

    void TraceRayInline(ByteAddressBuffer scene, uint flags, uint mask, RayDesc ray) { tmax = ray.TMax; }
    bool Proceed() { return false; }
    void Abort() {}
    void CommitNonOpaqueTriangleHit() {}
    void CommitProceduralPrimitiveHit(float t) {}

#ifdef VIKING_MISS_OCCLUDED
    uint CommittedStatus() { return COMMITTED_TRIANGLE_HIT; }
#else
    uint CommittedStatus() { return COMMITTED_NOTHING; }
#endif
    float CommittedRayT() { return tmax; }
    uint CommittedInstanceIndex() { return 0; }
    uint CommittedInstanceID() { return 0; }
    uint CommittedInstanceContributionToHitGroupIndex() { return 0; }
    uint CommittedGeometryIndex() { return 0; }
    uint CommittedPrimitiveIndex() { return 0; }
    float2 CommittedTriangleBarycentrics() { return float2(0, 0); }
    bool CommittedTriangleFrontFace() { return false; }
    float3x4 CommittedObjectToWorld3x4() { return (float3x4)0; }

    uint CandidateType() { return CANDIDATE_NON_OPAQUE_TRIANGLE; }
    float CandidateTriangleRayT() { return tmax; }
    uint CandidateInstanceIndex() { return 0; }
    uint CandidateInstanceID() { return 0; }
    uint CandidateInstanceContributionToHitGroupIndex() { return 0; }
    uint CandidateGeometryIndex() { return 0; }
    uint CandidatePrimitiveIndex() { return 0; }
    float2 CandidateTriangleBarycentrics() { return float2(0, 0); }
    bool CandidateTriangleFrontFace() { return false; }
};

#endif
