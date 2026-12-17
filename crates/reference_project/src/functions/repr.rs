use crate::types::transparent::{Transparent, TransparentBool, TransparentByte, TransparentBytePair, TransparentF32};
use interoptopus::ffi;

#[ffi]
pub fn repr1(x: Transparent, _r: &Transparent) -> Transparent {
    x
}

#[ffi]
pub fn repr_transparent_f32(x: TransparentF32) -> TransparentF32 {
    TransparentF32(x.0 * 2.0)
}

#[ffi]
pub fn repr_transparent_f32_ref(x: &mut TransparentF32) -> TransparentF32 {
    x.0 += 1.5;
    *x
}

#[ffi]
#[allow(clippy::too_many_arguments)]
pub fn repr_transparent_byte_stack(
    _a: u32,
    _b: u32,
    _c: u32,
    _d: u32,
    _e: u32,
    _f: u32,
    _g: u32,
    _h: u32,
    x: TransparentByte,
    y: TransparentByte,
) -> TransparentBytePair {
    TransparentBytePair { x, y }
}

#[ffi]
pub fn repr_transparent_bool(x: TransparentBool) -> TransparentBool {
    TransparentBool(!x.0)
}
