use crate::types::basic::Vec3f32;
use crate::types::complex::Layer3;
use crate::types::enums::{EnumDocumented, EnumNegative, EnumPayload};
use interoptopus::ffi;

#[ffi]
pub struct EnumDocumentedPair {
    pub x: EnumDocumented,
    pub y: EnumDocumented,
}

#[ffi]
pub fn enums_1(_: EnumPayload) {}

#[ffi]
pub fn enums_2(x: EnumPayload) -> EnumPayload {
    match x {
        EnumPayload::A => x,
        EnumPayload::B(x) => EnumPayload::B(Vec3f32 { x: x.x * 2.0, y: x.y * 2.0, z: x.z * 2.0 }),
        EnumPayload::C(x) => EnumPayload::C(x * 2),
    }
}

#[ffi]
pub fn enums_3(x: &mut EnumPayload) -> &EnumPayload {
    match x {
        EnumPayload::A => (),
        EnumPayload::B(v) => *x = EnumPayload::B(Vec3f32 { x: v.x * 2.0, y: v.y * 2.0, z: v.z * 2.0 }),
        EnumPayload::C(v) => *x = EnumPayload::C(*v * 2),
    }

    x
}

#[ffi]
pub fn enums_4(x: Layer3<ffi::String>) -> ffi::String {
    match x {
        Layer3::A(x) => x.maybe_3,
        Layer3::B(x) => x.layer_1.maybe_3,
    }
}

#[ffi]
pub fn enums_5(x: EnumNegative) -> EnumNegative {
    x
}

#[ffi]
#[allow(clippy::too_many_arguments)]
pub fn enums_unit_stack(_a: u32, _b: u32, _c: u32, _d: u32, _e: u32, _f: u32, _g: u32, _h: u32, x: EnumDocumented, y: EnumDocumented) -> EnumDocumentedPair {
    EnumDocumentedPair { x, y }
}

#[ffi]
pub fn enums_unit_ref(x: &mut EnumDocumented) -> EnumDocumented {
    match *x {
        EnumDocumented::A => {
            *x = EnumDocumented::B;
            EnumDocumented::B
        }
        EnumDocumented::B => {
            *x = EnumDocumented::C;
            EnumDocumented::C
        }
        EnumDocumented::C => {
            *x = EnumDocumented::A;
            EnumDocumented::A
        }
    }
}

#[ffi]
pub fn enums_unit_slice(s: ffi::Slice<EnumDocumented>) -> EnumDocumented {
    match s.as_slice().last() {
        Some(EnumDocumented::B) => EnumDocumented::B,
        Some(EnumDocumented::C) => EnumDocumented::C,
        Some(EnumDocumented::A) | None => EnumDocumented::A,
    }
}
