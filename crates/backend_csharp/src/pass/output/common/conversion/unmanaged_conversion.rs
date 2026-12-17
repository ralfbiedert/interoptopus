//! Provides unmanaged FFI representations and conversion expressions for managed/unmanaged
//! type marshalling.
//!
//! Classifies each C# type into [`UnmanagedRepr`]:
//! - `AsIs`: primitives, pointers, and blittable structs passed directly.
//! - `Scalar`: managed wrapper types whose Rust ABI is a primitive scalar (`Bool`,
//!   fieldless `#[ffi]` enums, and scalar `#[ffi(transparent)]` structs).
//! - `Struct`: managed types marshalled through a nested `{Name}.Unmanaged` struct.

use crate::lang::TypeId;
use crate::lang::types::kind::{Primitive, TypeKind, TypePattern};
use crate::lang::types::{ManagedConversion, UnmanagedRepr, csharp};
use crate::pass::{OutputResult, PassInfo, model};
use interoptopus::lang::types::Layout;
use std::collections::{HashMap, HashSet};

#[derive(Default)]
pub struct Config {}

pub struct Pass {
    info: PassInfo,
    reprs: HashMap<TypeId, UnmanagedRepr>,
}

impl Pass {
    #[must_use]
    pub fn new(_: Config) -> Self {
        Self { info: PassInfo { name: file!() }, reprs: HashMap::default() }
    }

    pub fn process(
        &mut self,
        _pass_meta: &mut crate::pass::PassMeta,
        managed_conversion: &model::common::types::info::managed_conversion::Pass,
        types: &model::common::types::all::Pass,
    ) -> OutputResult {
        let primitive_bool = csharp::primitive_bool();

        for (type_id, ty) in types.iter() {
            let Some(mc) = managed_conversion.managed_conversion(*type_id) else {
                continue;
            };

            let repr = classify_unmanaged_repr(*type_id, ty, mc, types, primitive_bool);
            self.reprs.insert(*type_id, repr);
        }

        Ok(())
    }

    #[must_use]
    pub fn repr(&self, ty: TypeId) -> Option<&UnmanagedRepr> {
        self.reprs.get(&ty)
    }

    #[must_use]
    pub fn is_scalar(&self, ty: TypeId) -> bool {
        matches!(self.reprs.get(&ty), Some(UnmanagedRepr::Scalar { .. }))
    }

    #[must_use]
    pub fn scalar_type(&self, ty: TypeId) -> Option<&str> {
        match self.reprs.get(&ty) {
            Some(UnmanagedRepr::Scalar { scalar_name, .. }) => Some(scalar_name.as_str()),
            _ => None,
        }
    }

    #[must_use]
    pub fn is_primitive_bool(&self, ty: TypeId) -> bool {
        matches!(self.reprs.get(&ty), Some(UnmanagedRepr::Scalar { is_primitive_bool: true, .. }))
    }

    #[must_use]
    pub fn to_managed_expr(&self, ty: TypeId, expr: &str) -> String {
        match self.reprs.get(&ty) {
            Some(UnmanagedRepr::AsIs) => expr.to_string(),
            Some(UnmanagedRepr::Scalar { managed_name, .. }) => format!("{managed_name}.FromUnmanaged({expr})"),
            Some(UnmanagedRepr::Struct { conversion: ManagedConversion::To }) => format!("{expr}.ToManaged()"),
            Some(UnmanagedRepr::Struct { conversion: ManagedConversion::Into }) => format!("{expr}.IntoManaged()"),
            Some(UnmanagedRepr::Struct { conversion: ManagedConversion::AsIs }) => expr.to_string(),
            None => panic!("Unknown conversion for type {ty:?}"),
        }
    }

    #[must_use]
    pub fn to_unmanaged_expr(&self, ty: TypeId, expr: &str) -> String {
        let suffix = self.to_unmanaged_suffix(ty);
        format!("{expr}{suffix}")
    }

    #[must_use]
    pub fn as_unmanaged_expr(&self, ty: TypeId, expr: &str) -> String {
        let suffix = self.as_unmanaged_suffix(ty);
        format!("{expr}{suffix}")
    }

    #[must_use]
    pub fn to_unmanaged_suffix(&self, ty: TypeId) -> &'static str {
        match self.reprs.get(&ty) {
            Some(UnmanagedRepr::AsIs) => "",
            Some(UnmanagedRepr::Scalar { is_primitive_bool: true, .. }) => ".ToPrimitive()",
            Some(UnmanagedRepr::Scalar { is_primitive_bool: false, .. }) => ".ToUnmanaged()",
            Some(UnmanagedRepr::Struct { conversion: ManagedConversion::To }) => ".ToUnmanaged()",
            Some(UnmanagedRepr::Struct { conversion: ManagedConversion::Into }) => ".IntoUnmanaged()",
            Some(UnmanagedRepr::Struct { conversion: ManagedConversion::AsIs }) => "",
            None => panic!("Unknown conversion for type {ty:?}"),
        }
    }

    #[must_use]
    pub fn to_managed_suffix(&self, ty: TypeId) -> &'static str {
        match self.reprs.get(&ty) {
            Some(UnmanagedRepr::AsIs) => "",
            Some(UnmanagedRepr::Scalar { .. }) => panic!("Scalar-backed type {ty:?} requires `to_managed_expr`, not a postfix suffix"),
            Some(UnmanagedRepr::Struct { conversion: ManagedConversion::To }) => ".ToManaged()",
            Some(UnmanagedRepr::Struct { conversion: ManagedConversion::Into }) => ".IntoManaged()",
            Some(UnmanagedRepr::Struct { conversion: ManagedConversion::AsIs }) => "",
            None => panic!("Unknown conversion for type {ty:?}"),
        }
    }

    #[must_use]
    pub fn to_unmanaged_name(&self, ty: TypeId) -> &'static str {
        match self.reprs.get(&ty) {
            Some(UnmanagedRepr::AsIs) => "",
            Some(UnmanagedRepr::Scalar { is_primitive_bool: true, .. }) => "ToPrimitive",
            Some(UnmanagedRepr::Scalar { is_primitive_bool: false, .. }) => "ToUnmanaged",
            Some(UnmanagedRepr::Struct { conversion: ManagedConversion::To }) => "ToUnmanaged",
            Some(UnmanagedRepr::Struct { conversion: ManagedConversion::Into }) => "IntoUnmanaged",
            Some(UnmanagedRepr::Struct { conversion: ManagedConversion::AsIs }) => "",
            None => panic!("Unknown conversion for type {ty:?}"),
        }
    }

    #[must_use]
    pub fn to_managed_name(&self, ty: TypeId) -> &'static str {
        match self.reprs.get(&ty) {
            Some(UnmanagedRepr::AsIs) => "",
            Some(UnmanagedRepr::Scalar { .. }) => "FromUnmanaged",
            Some(UnmanagedRepr::Struct { conversion: ManagedConversion::To }) => "ToManaged",
            Some(UnmanagedRepr::Struct { conversion: ManagedConversion::Into }) => "IntoManaged",
            Some(UnmanagedRepr::Struct { conversion: ManagedConversion::AsIs }) => "",
            None => panic!("Unknown conversion for type {ty:?}"),
        }
    }

    #[must_use]
    pub fn as_unmanaged_suffix(&self, ty: TypeId) -> &'static str {
        match self.reprs.get(&ty) {
            Some(UnmanagedRepr::AsIs) => "",
            Some(UnmanagedRepr::Scalar { is_primitive_bool: true, .. }) => ".ToPrimitive()",
            Some(UnmanagedRepr::Scalar { is_primitive_bool: false, .. }) => ".AsUnmanaged()",
            Some(UnmanagedRepr::Struct { .. }) => ".AsUnmanaged()",
            None => panic!("Unknown conversion for type {ty:?}"),
        }
    }
}

fn classify_unmanaged_repr(
    type_id: TypeId,
    ty: &crate::lang::types::Type,
    mc: ManagedConversion,
    types: &model::common::types::all::Pass,
    primitive_bool: TypeId,
) -> UnmanagedRepr {
    match &ty.kind {
        TypeKind::TypePattern(TypePattern::Bool) => {
            UnmanagedRepr::Scalar { scalar_name: "byte".to_string(), managed_name: ty.name.clone(), is_primitive_bool: type_id == primitive_bool }
        }
        TypeKind::DataEnum(e) | TypeKind::TypePattern(TypePattern::Option(_, e) | TypePattern::Result(_, _, e)) if e.variants.iter().all(|v| v.ty.is_none()) => {
            UnmanagedRepr::Scalar { scalar_name: e.discriminant_type.cs_name().to_string(), managed_name: ty.name.clone(), is_primitive_bool: false }
        }
        TypeKind::Composite(c) if c.repr.layout == Layout::Transparent && c.fields.len() == 1 => {
            let mut visited = HashSet::new();
            visited.insert(type_id);
            if let Some(scalar_name) = resolve_scalar_name(c.fields[0].ty, types, &mut visited) {
                UnmanagedRepr::Scalar { scalar_name: scalar_name.to_string(), managed_name: ty.name.clone(), is_primitive_bool: false }
            } else {
                UnmanagedRepr::Struct { conversion: mc }
            }
        }
        _ => match mc {
            ManagedConversion::AsIs => UnmanagedRepr::AsIs,
            ManagedConversion::To | ManagedConversion::Into => UnmanagedRepr::Struct { conversion: mc },
        },
    }
}

/// Resolves a type to its underlying C# scalar primitive name if Rust gives it scalar ABI.
fn resolve_scalar_name(ty_id: TypeId, types: &model::common::types::all::Pass, visited: &mut HashSet<TypeId>) -> Option<&'static str> {
    if !visited.insert(ty_id) {
        return None;
    }

    let ty = types.get(ty_id)?;
    match &ty.kind {
        TypeKind::Primitive(Primitive::Void) => None,
        TypeKind::Primitive(Primitive::Bool) => Some("byte"),
        TypeKind::Primitive(p) => Some(p.cs_name()),
        TypeKind::Pointer(_) => Some("IntPtr"),
        TypeKind::TypePattern(TypePattern::Bool | TypePattern::CChar) => Some("byte"),
        TypeKind::TypePattern(TypePattern::Version) => Some("ulong"),
        TypeKind::DataEnum(e) | TypeKind::TypePattern(TypePattern::Option(_, e) | TypePattern::Result(_, _, e)) if e.variants.iter().all(|v| v.ty.is_none()) => {
            Some(e.discriminant_type.cs_name())
        }
        TypeKind::Composite(c) if c.repr.layout == Layout::Transparent && c.fields.len() == 1 => resolve_scalar_name(c.fields[0].ty, types, visited),
        _ => None,
    }
}
