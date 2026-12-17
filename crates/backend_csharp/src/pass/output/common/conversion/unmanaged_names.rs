//! Maps each type to its unmanaged C# FFI type name.
//!
//! Uses the plain managed name for `AsIs`, the underlying scalar primitive for
//! scalar-backed wrappers (`Bool`, fieldless enums, scalar `#[ffi(transparent)]`
//! structs), or `Name.Unmanaged` for struct-backed types.

use crate::lang::TypeId;
use crate::lang::types::UnmanagedRepr;
use crate::pass::{OutputResult, PassInfo, model, output};
use std::collections::HashMap;

#[derive(Default)]
pub struct Config {}

pub struct Pass {
    info: PassInfo,
    names: HashMap<TypeId, String>,
}

impl Pass {
    #[must_use]
    pub fn new(_: Config) -> Self {
        Self { info: PassInfo { name: file!() }, names: HashMap::default() }
    }

    pub fn process(
        &mut self,
        _pass_meta: &mut crate::pass::PassMeta,
        types: &model::common::types::all::Pass,
        unmanaged_conversion: &output::common::conversion::unmanaged_conversion::Pass,
    ) -> OutputResult {
        for (type_id, ty) in types.iter() {
            let managed_name = &ty.name;

            let unmanaged_name = match unmanaged_conversion.repr(*type_id) {
                Some(UnmanagedRepr::AsIs) | None => managed_name.clone(),
                Some(UnmanagedRepr::Scalar { scalar_name, .. }) => scalar_name.clone(),
                Some(UnmanagedRepr::Struct { .. }) => format!("{managed_name}.Unmanaged"),
            };

            self.names.insert(*type_id, unmanaged_name);
        }

        Ok(())
    }

    #[must_use]
    pub fn name(&self, ty: TypeId) -> Option<&String> {
        self.names.get(&ty)
    }
}
