// Soft shadows as in real life: sharp where feet touch the floor, and softer the further the shadow falls.
// three.js has no shadows like that, so this replaces its shadow sum for spotlights (the PCSS method): first look
// how far away the thing is that blocks the light, then blur the shadow's edge by that distance.

export const NEAREST = 0.5, FURTHEST = 30;   // metres from the lamp; every shadow lamp uses the same

const LOOKS = 8;         // samples to find what blocks the light
const BLURS = 12;        // samples to blur the edge

// Without `textureLod` Windows unrolls the loops below, and then preparing one material takes about half a second.
const SOFT_SHADOW = `
  #if __VERSION__ >= 300
    #define SHADOW_AT(map, place) textureLod(map, place, 0.0)
  #else
    #define SHADOW_AT(map, place) texture2D(map, place)
  #endif
  float metresAway(float depth) {
    return ${(2 * NEAREST * FURTHEST).toFixed(2)} / (${(FURTHEST + NEAREST).toFixed(2)} - (depth * 2.0 - 1.0) * ${(FURTHEST - NEAREST).toFixed(2)});
  }
  vec2 spiral(int i, float count, float turn) {
    float angle = float(i) * 2.399963 + turn;
    return sqrt((float(i) + 0.5) / count) * vec2(cos(angle), sin(angle));
  }
  float getShadow(sampler2D shadowMap, vec2 shadowMapSize, float shadowBias, float lampSize, vec4 shadowCoord) {
    vec3 place = shadowCoord.xyz / shadowCoord.w;
    place.z += shadowBias;
    if (place.x < 0.0 || place.x > 1.0 || place.y < 0.0 || place.y > 1.0 || place.z > 1.0) return 1.0;
    float turn = 6.2831853 * fract(52.9829189 * fract(dot(gl_FragCoord.xy, vec2(0.06711056, 0.00583715))));
    float here = metresAway(place.z);
    float blocked = 0.0, distance = 0.0;
    float search = 0.35 * lampSize / here;
    for (int i = 0; i < ${LOOKS}; i++) {
      float depth = unpackRGBAToDepth(SHADOW_AT(shadowMap, place.xy + spiral(i, ${LOOKS}.0, turn) * search));
      if (depth < place.z) { blocked += 1.0; distance += metresAway(depth); }
    }
    if (blocked < 0.5) return 1.0;
    if (blocked > ${LOOKS}.0 - 0.5) return 0.0;
    float blocker = distance / blocked;
    float blur = max(1.2 / shadowMapSize.x, lampSize * (here - blocker) / blocker / here);
    float lit = 0.0;
    for (int i = 0; i < ${BLURS}; i++) {
      lit += step(place.z, unpackRGBAToDepth(SHADOW_AT(shadowMap, place.xy + spiral(i, ${BLURS}.0, turn) * min(blur, 0.06))));
    }
    return lit / ${BLURS}.0;
  }`;

export function useSoftShadows() {
  const chunks = THREE.ShaderChunk;
  const start = chunks.shadowmap_pars_fragment.indexOf('float getShadow(');
  const end = chunks.shadowmap_pars_fragment.indexOf('vec2 cubeToUV(');
  if (start < 0 || end < 0) return;   // already replaced, or another three.js: its own shadows stay
  chunks.shadowmap_pars_fragment = chunks.shadowmap_pars_fragment.slice(0, start) + SOFT_SHADOW + '\n' + chunks.shadowmap_pars_fragment.slice(end);
}
