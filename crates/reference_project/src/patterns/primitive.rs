use interoptopus::ffi;
use interoptopus::pattern::primitive::{Bool, CChar};

#[ffi]
pub fn pattern_ffi_bool(ffi_bool: Bool) -> Bool {
    !ffi_bool
}

#[ffi]
pub struct BoolPair {
    pub x: Bool,
    pub y: Bool,
}

#[ffi]
#[allow(clippy::too_many_arguments)]
pub fn pattern_ffi_bool_stack(_a: u32, _b: u32, _c: u32, _d: u32, _e: u32, _f: u32, _g: u32, _h: u32, x: Bool, y: Bool) -> BoolPair {
    BoolPair { x, y }
}

#[ffi]
pub fn pattern_ffi_bool_ref(x: &mut Bool) -> Bool {
    *x = !*x;
    *x
}

#[ffi]
pub fn pattern_ffi_cchar(ffi_cchar: CChar) -> CChar {
    ffi_cchar
}

#[ffi]
pub fn pattern_ffi_cchar_const_pointer(ffi_cchar: *const CChar) -> *const CChar {
    ffi_cchar
}

#[ffi]
pub fn pattern_ffi_cchar_mut_pointer(ffi_cchar: *mut CChar) -> *mut CChar {
    ffi_cchar
}
