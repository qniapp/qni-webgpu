struct EvalConditionParams {
  output_slot: u32,
  count: u32,
  negate_mask: u32,
  _pad: u32,
  slots_0: vec4<u32>,
  slots_1: vec4<u32>,
};

@group(0) @binding(0) var<storage, read_write> aux: array<vec4<f32>>;
@group(0) @binding(1) var<uniform> params: EvalConditionParams;

@compute @workgroup_size(1)
fn main() {
  var satisfied: bool = true;
  for (var i: u32 = 0u; i < params.count; i = i + 1u) {
    var slot: u32;
    if (i < 4u) {
      slot = params.slots_0[i];
    } else {
      slot = params.slots_1[i - 4u];
    }
    let measured = aux[slot].z >= 0.5;
    let negated = ((params.negate_mask >> i) & 1u) != 0u;
    let expected = !negated;
    if (measured != expected) {
      satisfied = false;
    }
  }
  aux[params.output_slot] = vec4<f32>(0.0, 0.0, select(0.0, 1.0, satisfied), 0.0);
}
