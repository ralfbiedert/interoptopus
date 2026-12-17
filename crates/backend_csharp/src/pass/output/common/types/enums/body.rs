//! Renders enum body definitions using the `enum_body.cs` template.

use crate::lang::TypeId;
use crate::lang::types::kind::{DataEnum, Primitive, TypeKind, TypePattern, Variant};
use crate::pass::{OutputResult, PassInfo, model, output};
use interoptopus_backends::template::{Context, Value};
use std::collections::HashMap;

#[derive(Default)]
pub struct Config {}

pub struct Pass {
    info: PassInfo,
    enum_body: HashMap<TypeId, String>,
}

impl Pass {
    #[must_use]
    pub fn new(_: Config) -> Self {
        Self { info: PassInfo { name: file!() }, enum_body: HashMap::default() }
    }

    pub fn process(
        &mut self,
        _pass_meta: &mut crate::pass::PassMeta,
        output_master: &output::common::master::Pass,
        types: &model::common::types::all::Pass,
        struct_class: &model::common::types::info::struct_class::Pass,
        disposable: &model::common::types::info::disposable::Pass,
        enum_body_unmanaged_variant: &output::common::types::enums::body_unmanaged_variant::Pass,
        enum_body_unmanaged: &output::common::types::enums::body_unmanaged::Pass,
        enum_body_to_unmanaged: &output::common::types::enums::body_to_unmanaged::Pass,
        enum_body_as_unmanaged: &output::common::types::enums::body_as_unmanaged::Pass,
        enum_body_ctors: &output::common::types::enums::body_ctors::Pass,
        enum_body_from_call: &output::common::types::enums::body_from_call::Pass,
        enum_body_exception_for_variant: &output::common::types::enums::body_exception_for_variant::Pass,
        enum_body_tostring: &output::common::types::enums::body_tostring::Pass,
        managed: &output::common::conversion::unmanaged_conversion::Pass,
        mode: crate::pass::OperationMode,
    ) -> OutputResult {
        let templates = output_master.templates();

        for (type_id, ty) in types.iter() {
            let type_kind = &ty.kind;
            match type_kind {
                TypeKind::DataEnum(_) => {}
                TypeKind::TypePattern(TypePattern::Result(_, _, _)) => {}
                TypeKind::TypePattern(TypePattern::Option(_, _)) => {}
                _ => continue,
            }

            let name = &ty.name;
            let visibility = ty.visibility.to_string();

            // DataEnum carrying a WireOnly variant payload (e.g. `S(String)`) has no
            // FFI-safe Unmanaged form — it only flows through `Wire<T>`. Such enums
            // also hold no native resources (their payloads are GC-managed) so they
            // are not disposable.
            let has_wire_only_payload = match type_kind {
                TypeKind::DataEnum(de) => de
                    .variants
                    .iter()
                    .any(|v| v.ty.is_some_and(|t| matches!(types.get(t).map(|x| &x.kind), Some(TypeKind::WireOnly(_))))),
                _ => false,
            };

            // Managed-only types have no Unmanaged representation:
            //   - Result/Option whose Ok side is a Service.
            //   - DataEnum with WireOnly variant payloads.
            let is_managed_only = has_wire_only_payload
                || match type_kind {
                    TypeKind::TypePattern(TypePattern::Result(ok_ty, _, _) | TypePattern::Option(ok_ty, _)) => {
                        types.get(*ok_ty).is_some_and(|t| matches!(&t.kind, TypeKind::Service))
                    }
                    _ => false,
                };

            let ty = *type_id;
            let struct_or_class = if struct_class.is_struct(ty) { "struct" } else { "class" };
            let is_disposable = if has_wire_only_payload {
                false
            } else {
                disposable.is_disposable(*type_id).unwrap_or(false)
            };

            let unmanaged_variants = enum_body_unmanaged_variant.get(*type_id).unwrap_or(&[]);
            let unmanaged = enum_body_unmanaged.get(*type_id).map_or("", std::string::String::as_str);
            let to_unmanaged = enum_body_to_unmanaged.get(*type_id).map_or("", std::string::String::as_str);
            let as_unmanaged = enum_body_as_unmanaged.get(*type_id).map_or("", std::string::String::as_str);
            let ctors = enum_body_ctors.get(*type_id).map_or("", std::string::String::as_str);
            let from_call = enum_body_from_call.get(*type_id).map_or("", std::string::String::as_str);
            let exception_for_variant = enum_body_exception_for_variant.get(*type_id).map_or("", std::string::String::as_str);
            let to_string = enum_body_tostring.get(*type_id).map_or("", std::string::String::as_str);

            // Collect disposable variant fields for the Dispose() method.
            let disposable_variants: Vec<HashMap<&str, Value>> = if is_disposable {
                let variants: &[Variant] = match type_kind {
                    TypeKind::DataEnum(de) => &de.variants,
                    TypeKind::TypePattern(TypePattern::Option(_, de)) => &de.variants,
                    TypeKind::TypePattern(TypePattern::Result(_, _, de)) => &de.variants,
                    _ => &[],
                };
                variants
                    .iter()
                    .filter(|v| v.ty.is_some_and(|ty| disposable.is_disposable(ty).unwrap_or(false)))
                    .map(|v| {
                        let mut m = HashMap::new();
                        m.insert("name", Value::normal_string(&format!("_{}", v.name)));
                        m.insert("tag", Value::from(v.tag as i64));
                        m
                    })
                    .collect()
            } else {
                Vec::new()
            };

            let marshaller_to_unmanaged = managed.to_unmanaged_name(*type_id);
            let marshaller_to_managed = managed.to_managed_name(*type_id);
            let result_interface = result_interface(type_kind, types, mode);
            let scalar_type = managed.scalar_type(*type_id);
            let is_scalar = scalar_type.is_some();

            let mut context = Context::new();
            context.insert("name", name);
            context.insert("struct_or_class", struct_or_class);
            context.insert("is_disposable", &is_disposable);
            context.insert("is_managed_only", &is_managed_only);
            context.insert("is_scalar", &is_scalar);
            context.insert("scalar_type", scalar_type.unwrap_or(""));
            context.insert("visibility", &visibility);
            context.insert("is_result", &result_interface.is_some());
            context.insert("result_ok_name", result_interface.as_ref().map_or("", |r| r.ok_name.as_str()));
            context.insert("result_err_name", result_interface.as_ref().map_or("", |r| r.err_name.as_str()));
            context.insert("result_ok_is_unit", &result_interface.as_ref().is_some_and(|r| r.ok_is_unit));
            context.insert("result_err_is_unit", &result_interface.as_ref().is_some_and(|r| r.err_is_unit));
            context.insert("result_has_unit_methods", &result_interface.as_ref().is_some_and(|r| r.ok_is_unit || r.err_is_unit));
            context.insert("disposable_variants", &disposable_variants);
            context.insert("unmanaged_variants", &unmanaged_variants);
            context.insert("unmanaged", &unmanaged);
            context.insert("to_unmanaged", &to_unmanaged);
            context.insert("as_unmanaged", &as_unmanaged);
            context.insert("ctors", &ctors);
            context.insert("from_call", &from_call);
            context.insert("exception_for_variant", &exception_for_variant);
            context.insert("to_string", &to_string);
            context.insert("marshaller_to_unmanaged", marshaller_to_unmanaged);
            context.insert("marshaller_to_managed", marshaller_to_managed);

            let rendered = templates.render("common/types/enums/body.cs", &context)?;
            self.enum_body.insert(*type_id, rendered);
        }

        Ok(())
    }

    #[must_use]
    pub fn get(&self, type_id: TypeId) -> Option<&String> {
        self.enum_body.get(&type_id)
    }
}

struct ResultInterface {
    ok_name: String,
    err_name: String,
    ok_is_unit: bool,
    err_is_unit: bool,
}

fn result_interface(type_kind: &TypeKind, types: &model::common::types::all::Pass, mode: crate::pass::OperationMode) -> Option<ResultInterface> {
    let TypeKind::TypePattern(TypePattern::Result(ok_ty, err_ty, _)) = type_kind else {
        return None;
    };

    let ok_ty = super::resolve_service_variant(*ok_ty, types, mode);
    let err_ty = super::resolve_service_variant(*err_ty, types, mode);
    let ok_is_unit = is_unit_type(ok_ty, types);
    let err_is_unit = is_unit_type(err_ty, types);
    let ok_name = result_type_name(ok_ty, types);
    let err_name = result_type_name(err_ty, types);

    Some(ResultInterface { ok_name, err_name, ok_is_unit, err_is_unit })
}

fn result_type_name(type_id: TypeId, types: &model::common::types::all::Pass) -> String {
    if is_unit_type(type_id, types) {
        "Unit".to_string()
    } else {
        types.get(type_id).map_or_else(|| "Unit".to_string(), |t| t.name.clone())
    }
}

fn is_unit_type(type_id: TypeId, types: &model::common::types::all::Pass) -> bool {
    matches!(types.get(type_id).map(|t| &t.kind), Some(TypeKind::Primitive(Primitive::Void) | TypeKind::TypePattern(TypePattern::CVoid)))
}
