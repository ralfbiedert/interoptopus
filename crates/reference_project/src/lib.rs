#![allow(clippy::missing_safety_doc)]
#![allow(clippy::just_underscores_and_digits)]
#![doc = include_str!("../README.md")]
#![deny(clippy::ptr_cast_constness)]
use interoptopus::inventory::RustInventory;
use interoptopus::{builtins_string, builtins_vec, builtins_wire, constant, extra_type, ffi, function, service};

pub mod constants;
pub mod functions;
/// Reference implementations of patterns.
pub mod patterns {
    // pub mod api_entry;
    pub mod api_table;
    pub mod callback;
    pub mod guard;
    pub mod option;
    pub mod primitive;
    pub mod result;
    pub mod slice;
    pub mod string;
    pub mod surrogate;
    pub mod vec;
}
pub mod services {
    pub mod asynk {
        pub mod async_ctor;
        pub mod basic;
        pub mod cancel;
        pub mod panic;
        pub mod result;
        pub mod rval;
        pub mod sleep;
        pub mod structs;
        pub mod vecstring;
        pub mod wire;
    }
    pub mod basic;
    pub mod callback;
    pub mod dependent;
    pub mod ignored;
    pub mod multiple_ctors;
    pub mod result;
    pub mod rval;
    pub mod slice;
    pub mod string;
}

pub mod plugins;
pub mod types;
pub mod wire;

pub fn inventory() -> RustInventory {
    RustInventory::new()
        // Functions
        .register(builtins_string!())
        .register(builtins_wire!())
        .register(builtins_vec!(u8))
        .register(builtins_vec!(ffi::String))
        .register(builtins_vec!(types::basic::Vec3f32))
        .register(builtins_vec!(types::enums::EnumPayload))
        .register(function!(functions::alignment::alignment_1))
        .register(function!(functions::array::array_1))
        .register(function!(functions::array::array_2))
        .register(function!(functions::array::array_3))
        .register(function!(functions::array::char_array_1))
        .register(function!(functions::array::char_array_2))
        .register(function!(functions::array::char_array_3))
        .register(function!(functions::array::nested_array_1))
        .register(function!(functions::array::nested_array_2))
        .register(function!(functions::array::nested_array_3))
        .register(function!(functions::behavior::behavior_sleep))
        .register(function!(functions::behavior::behavior_panics))
        .register(function!(functions::behavior::behavior_panics_via_result))
        .register(function!(functions::enums::enums_1))
        .register(function!(functions::enums::enums_2))
        .register(function!(functions::enums::enums_3))
        .register(function!(functions::enums::enums_4))
        .register(function!(functions::enums::enums_5))
        .register(function!(functions::enums::enums_unit_stack))
        .register(function!(functions::enums::enums_unit_ref))
        .register(function!(functions::enums::enums_unit_slice))
        .register(function!(functions::fnptrs::fnptr_1))
        .register(function!(functions::fnptrs::fnptr_2))
        .register(function!(functions::fnptrs::fnptr_bool))
        .register(function!(functions::fnptrs::fnptr_primitive_bool))
        .register(function!(functions::fnptrs::fnptr_enum_unit))
        .register(function!(functions::fnptrs::fnptr_transparent))
        .register(function!(functions::generic::generic_1a))
        .register(function!(functions::generic::generic_1b))
        .register(function!(functions::generic::generic_1c))
        .register(function!(functions::generic::generic_2))
        .register(function!(functions::generic::generic_3))
        .register(function!(functions::generic::generic_4))
        .register(function!(functions::generic::generic_5))
        .register(function!(functions::meta::meta_ambiguous_1))
        .register(function!(functions::meta::meta_ambiguous_2))
        .register(function!(functions::meta::meta_ambiguous_3))
        .register(function!(functions::meta::meta_documented))
        .register(function!(functions::meta::meta_visibility1))
        .register(function!(functions::meta::meta_renamed))
        .register(function!(functions::modules::namespaced_inner_option))
        .register(function!(functions::modules::namespaced_inner_slice))
        .register(function!(functions::modules::namespaced_inner_slice_mut))
        .register(function!(functions::modules::namespaced_type))
        .register(function!(functions::primitive::primitive_args_5))
        .register(function!(functions::primitive::primitive_args_10))
        .register(function!(functions::primitive::primitive_bool))
        .register(function!(functions::primitive::primitive_bool_ref))
        .register(function!(functions::primitive::primitive_f32))
        .register(function!(functions::primitive::primitive_f64))
        .register(function!(functions::primitive::primitive_i16))
        .register(function!(functions::primitive::primitive_i32))
        .register(function!(functions::primitive::primitive_i64))
        .register(function!(functions::primitive::primitive_i8))
        .register(function!(functions::primitive::primitive_u16))
        .register(function!(functions::primitive::primitive_u32))
        .register(function!(functions::primitive::primitive_u64))
        .register(function!(functions::primitive::primitive_usize))
        .register(function!(functions::primitive::primitive_isize))
        .register(function!(functions::primitive::primitive_u8))
        .register(function!(functions::primitive::primitive_void))
        .register(function!(functions::primitive::primitive_void2))
        .register(function!(functions::ptrs::ptr1))
        .register(function!(functions::ptrs::ptr2))
        .register(function!(functions::ptrs::ptr3))
        .register(function!(functions::refs::ref1))
        .register(function!(functions::refs::ref2))
        .register(function!(functions::refs::ref3))
        .register(function!(functions::refs::ref4))
        .register(function!(functions::refs::ref5))
        .register(function!(functions::refs::ref6))
        .register(function!(functions::refs::ref7))
        .register(function!(functions::repr::repr1))
        .register(function!(functions::repr::repr_transparent_f32))
        .register(function!(functions::repr::repr_transparent_f32_ref))
        .register(function!(functions::repr::repr_transparent_byte_stack))
        .register(function!(functions::repr::repr_transparent_bool))
        .register(function!(functions::structs::struct1))
        .register(function!(functions::structs::struct2))
        .register(function!(functions::structs::struct3))
        .register(function!(patterns::string::pattern_ascii_pointer_1))
        .register(function!(patterns::string::pattern_ascii_pointer_2))
        .register(function!(patterns::string::pattern_ascii_pointer_3))
        .register(function!(patterns::string::pattern_ascii_pointer_4))
        .register(function!(patterns::string::pattern_ascii_pointer_5))
        .register(function!(patterns::string::pattern_ascii_pointer_return_slice))
        .register(function!(patterns::string::pattern_string_1))
        .register(function!(patterns::string::pattern_string_2))
        .register(function!(patterns::string::pattern_string_3))
        .register(function!(patterns::string::pattern_string_4))
        .register(function!(patterns::string::pattern_string_5))
        .register(function!(patterns::string::pattern_string_6a))
        .register(function!(patterns::string::pattern_string_6b))
        .register(function!(patterns::string::pattern_string_7))
        .register(function!(patterns::string::pattern_string_8))
        .register(function!(patterns::string::pattern_string_9))
        .register(function!(patterns::string::pattern_string_10))
        .register(function!(patterns::string::pattern_string_11))
        .register(function!(patterns::string::pattern_string_12))
        .register(function!(patterns::slice::pattern_ffi_slice_1))
        .register(function!(patterns::slice::pattern_ffi_slice_1b))
        .register(function!(patterns::slice::pattern_ffi_slice_2))
        .register(function!(patterns::slice::pattern_ffi_slice_3))
        .register(function!(patterns::slice::pattern_ffi_slice_4))
        .register(function!(patterns::slice::pattern_ffi_slice_5))
        .register(function!(patterns::slice::pattern_ffi_slice_6))
        // .register(function!(patterns::slice::pattern_ffi_slice_7))
        .register(function!(patterns::slice::pattern_ffi_slice_8))
        .register(function!(patterns::slice::pattern_ffi_slice_9))
        .register(function!(patterns::slice::pattern_ffi_slice_in_struct))
        .register(function!(patterns::slice::pattern_ffi_slice_of_structs_callback))
        .register(function!(patterns::slice::pattern_ffi_slice_delegate))
        .register(function!(patterns::slice::pattern_ffi_slice_delegate_huge))
        .register(function!(patterns::option::pattern_ffi_option_1))
        .register(function!(patterns::option::pattern_ffi_option_2))
        .register(function!(patterns::option::pattern_ffi_option_3))
        .register(function!(patterns::option::pattern_ffi_option_4))
        .register(function!(patterns::primitive::pattern_ffi_bool))
        .register(function!(patterns::primitive::pattern_ffi_bool_stack))
        .register(function!(patterns::primitive::pattern_ffi_bool_ref))
        .register(function!(patterns::primitive::pattern_ffi_cchar))
        .register(function!(patterns::primitive::pattern_ffi_cchar_const_pointer))
        .register(function!(patterns::primitive::pattern_ffi_cchar_mut_pointer))
        .register(function!(patterns::result::pattern_result_1))
        .register(function!(patterns::result::pattern_result_2))
        .register(function!(patterns::result::pattern_result_3))
        .register(function!(patterns::result::pattern_result_4))
        .register(function!(patterns::guard::pattern_api_guard))
        .register(function!(patterns::callback::pattern_callback_1))
        .register(function!(patterns::callback::pattern_callback_2))
        // .register(function!(patterns::callback::pattern_callback_3))
        .register(function!(patterns::callback::pattern_callback_4))
        .register(function!(patterns::callback::pattern_callback_5))
        .register(function!(patterns::callback::pattern_callback_6))
        .register(function!(patterns::callback::pattern_callback_7))
        .register(function!(patterns::callback::pattern_callback_8))
        .register(function!(patterns::callback::pattern_callback_9))
        .register(function!(patterns::callback::pattern_callback_flags))
        .register(function!(patterns::callback::pattern_callback_enum_flags))
        .register(function!(patterns::callback::pattern_callback_transparent_flags))
        .register(function!(patterns::surrogate::pattern_surrogates_1))
        .register(function!(patterns::vec::pattern_vec_1))
        .register(function!(patterns::vec::pattern_vec_2))
        .register(function!(patterns::vec::pattern_vec_3))
        .register(function!(patterns::vec::pattern_vec_4))
        .register(function!(patterns::vec::pattern_vec_5))
        .register(function!(patterns::vec::pattern_vec_6))
        .register(function!(patterns::vec::pattern_vec_7))
        .register(function!(patterns::vec::pattern_vec_8))
        // Wire
        .register(function!(wire::array::wire_accept_byte_array))
        .register(function!(wire::array::wire_return_byte_array))
        .register(function!(wire::basic::wire_accept_string_1))
        .register(function!(wire::basic::wire_accept_string_2))
        .register(function!(wire::basic::wire_accept_enum_1))
        .register(function!(wire::basic::wire_accept_enum_2))
        .register(function!(wire::nested::wire_deeply_nested_1))
        .register(function!(wire::nested::wire_deeply_nested_2))
        .register(function!(wire::option::wire_option_1))
        .register(function!(wire::option::wire_option_2))
        .register(function!(wire::option::wire_option_3))
        .register(function!(wire::option::wire_option_4))
        // Constants
        .register(constant!(constants::U8))
        .register(constant!(constants::F32_MIN_POSITIVE))
        .register(constant!(constants::COMPUTED_I32))
        // Extra Types
        .register(extra_type!(types::generic::ExtraType<f32>))
        .register(extra_type!(types::num::EnumNum))
        .register(extra_type!(types::num::IVec3))
        .register(extra_type!(types::num::TransparentNum))
        // Services
        .register(service!(services::asynk::async_ctor::ServiceAsyncCtor))
        .register(service!(services::asynk::basic::ServiceAsyncBasic))
        .register(service!(services::asynk::cancel::ServiceAsyncCancel))
        .register(service!(services::asynk::panic::ServiceAsyncPanic))
        .register(service!(services::asynk::sleep::ServiceAsyncSleep))
        .register(service!(services::asynk::vecstring::ServiceAsyncVecString))
        .register(service!(services::asynk::result::ServiceAsyncResult))
        .register(service!(services::asynk::rval::ServiceAsyncRval))
        .register(service!(services::asynk::structs::ServiceAsyncStructs))
        .register(service!(services::asynk::wire::ServiceAsyncWire))
        .register(service!(services::basic::ServiceBasic))
        .register(service!(services::dependent::ServiceMain))
        .register(service!(services::dependent::ServiceDependent))
        .register(service!(services::result::ServiceResult))
        .register(service!(services::rval::ServiceRval))
        .register(service!(services::callback::ServiceCallbacks))
        .register(service!(services::ignored::ServiceIgnoringMethods))
        .register(service!(services::multiple_ctors::ServiceMultipleCtors))
        .register(service!(services::slice::ServiceVariousSlices))
        .register(service!(services::string::ServiceStrings))
        .validate()
}
