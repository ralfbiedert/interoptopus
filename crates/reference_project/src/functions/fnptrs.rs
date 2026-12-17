use crate::types::aliases::{FnPtrCharArray, FnPtru8u8};
use crate::types::arrays::CharArray;
use crate::types::enums::EnumDocumented;
use crate::types::transparent::TransparentF32;
use interoptopus::ffi;

#[ffi]
pub fn fnptr_1(callback: FnPtru8u8, x: u8) -> u8 {
    callback(x)
}

#[ffi]
pub fn fnptr_2(callback: FnPtrCharArray, x: CharArray) {
    callback(x)
}

#[ffi]
pub fn fnptr_bool(callback: extern "C" fn(ffi::Bool) -> ffi::Bool) -> ffi::Bool {
    callback(ffi::Bool::FALSE)
}

#[ffi]
pub fn fnptr_primitive_bool(callback: extern "C" fn(u32, bool) -> bool) -> bool {
    callback(42, false)
}

#[ffi]
pub fn fnptr_enum_unit(callback: extern "C" fn(EnumDocumented) -> EnumDocumented, x: EnumDocumented) -> EnumDocumented {
    callback(x)
}

#[ffi]
pub fn fnptr_transparent(callback: extern "C" fn(TransparentF32) -> TransparentF32, x: TransparentF32) -> TransparentF32 {
    callback(x)
}
