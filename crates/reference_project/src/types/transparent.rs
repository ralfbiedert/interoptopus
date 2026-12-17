use crate::types::basic::Tupled;
use interoptopus::ffi;

#[ffi(transparent)]
#[allow(dead_code)]
pub struct Transparent(pub Tupled);

#[ffi(transparent)]
#[derive(Copy, Clone)]
pub struct TransparentByte(pub u8);

#[ffi(transparent)]
#[derive(Copy, Clone)]
pub struct TransparentF32(pub f32);

#[ffi(transparent)]
#[derive(Copy, Clone)]
pub struct TransparentBool(pub ffi::Bool);

#[ffi]
pub struct TransparentBytePair {
    pub x: TransparentByte,
    pub y: TransparentByte,
}
