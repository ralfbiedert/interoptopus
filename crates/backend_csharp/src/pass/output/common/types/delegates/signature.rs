//! Renders bare function pointer delegates through the `signature.cs` template, grouped per output file.
//!
//! These are simple `[UnmanagedFunctionPointer(CallingConvention.Cdecl)]` delegate declarations
//! for Rust `extern "C" fn(...)` types, as opposed to the full wrapper classes produced by
//! the `class` pass for named callbacks. Because `[UnmanagedFunctionPointer]` ignores
//! `[NativeMarshalling]`, scalar-backed wrapper types are lowered directly to their native
//! scalar ABI types here.

use crate::lang::types::kind::{DelegateKind, TypeKind, TypePattern};
use crate::output::{FileType, Output};
use crate::pass::{OutputResult, PassInfo, model, output};
use interoptopus_backends::template::Context;
use std::collections::HashMap;

#[derive(Default)]
pub struct Config {}

pub struct Pass {
    info: PassInfo,
    delegates: HashMap<Output, Vec<String>>,
}

impl Pass {
    #[must_use]
    pub fn new(_: Config) -> Self {
        Self { info: PassInfo { name: file!() }, delegates: HashMap::default() }
    }

    pub fn process(
        &mut self,
        _pass_meta: &mut crate::pass::PassMeta,
        output_master: &output::common::master::Pass,
        types: &model::common::types::all::Pass,
        unmanaged_names: &output::common::conversion::unmanaged_names::Pass,
        unmanaged_conversion: &output::common::conversion::unmanaged_conversion::Pass,
    ) -> OutputResult {
        let templates = output_master.templates();

        for file in output_master.outputs_of(FileType::Csharp) {
            let mut rendered = Vec::new();

            for (type_id, ty) in types.iter() {
                if !output_master.type_belongs_to(*type_id, file) {
                    continue;
                }

                let delegate = match &ty.kind {
                    TypeKind::Delegate(d) if d.kind == DelegateKind::Signature => d,
                    _ => continue,
                };
                let signature = &delegate.signature;
                let name = &ty.name;

                let returns_bool = unmanaged_conversion.is_primitive_bool(signature.rval);
                let rval = if returns_bool {
                    "bool".to_string()
                } else if unmanaged_conversion.is_scalar(signature.rval) {
                    unmanaged_names
                        .name(signature.rval)
                        .cloned()
                        .unwrap_or_else(|| types.get(signature.rval).map_or_else(|| "void".to_string(), |t| t.name.clone()))
                } else {
                    types.get(signature.rval).map_or_else(|| "void".to_string(), |t| t.name.clone())
                };

                let mut args: Vec<HashMap<&str, String>> = Vec::new();
                for arg in &signature.arguments {
                    let Some(arg_ty) = types.get(arg.ty) else {
                        continue;
                    };
                    let native_type = if unmanaged_conversion.is_primitive_bool(arg.ty) {
                        "[MarshalAs(UnmanagedType.U1)] bool".to_string()
                    } else if unmanaged_conversion.is_scalar(arg.ty) {
                        unmanaged_names.name(arg.ty).cloned().unwrap_or_else(|| arg_ty.name.clone())
                    } else {
                        arg_ty.name.clone()
                    };
                    let mut m = HashMap::new();
                    m.insert("name", arg.name.clone());
                    m.insert("native_type", native_type);
                    args.push(m);
                }

                let uses_ffi_bool =
                    signature.arguments.iter().map(|a| a.ty).chain([signature.rval]).any(|id| {
                        !unmanaged_conversion.is_primitive_bool(id) && matches!(types.get(id).map(|t| &t.kind), Some(TypeKind::TypePattern(TypePattern::Bool)))
                    });

                let mut context = Context::new();
                context.insert("name", name);
                context.insert("visibility", &ty.visibility.to_string());
                context.insert("rval", &rval);
                context.insert("returns_bool", &returns_bool);
                context.insert("uses_ffi_bool", &uses_ffi_bool);
                context.insert("args", &args);

                let r = templates.render("common/types/delegate/signature.cs", &context)?;
                rendered.push(r);
            }

            rendered.sort();
            self.delegates.insert(file.clone(), rendered);
        }

        Ok(())
    }

    #[must_use]
    pub fn delegates_for(&self, output: &Output) -> Option<&[String]> {
        self.delegates.get(output).map(std::vec::Vec::as_slice)
    }
}
