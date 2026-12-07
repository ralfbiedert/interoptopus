use quote::quote;
use syn::{Item, ItemFn, parse_quote};

#[test]
fn retains_function_documentation() {
    let item: ItemFn = parse_quote! {
        /// Read a value through a caller-owned pointer.
        ///
        /// # Safety
        /// `input` must point to an initialized, readable `u32` for this call.
        #[ffi]
        pub unsafe fn read_value(input: *const u32) -> u32 {
            unsafe { *input }
        }
    };
    let expected: Vec<_> = item
        .attrs
        .iter()
        .filter(|attr| attr.path().is_ident("doc"))
        .map(|attr| quote!(#attr).to_string())
        .collect();
    let expanded = interoptopus_proc_impl::ffi(quote! {}, quote! { #item });
    let file: syn::File = syn::parse2(expanded).unwrap();
    let function = file
        .items
        .iter()
        .find_map(|item| if let Item::Fn(function) = item { Some(function) } else { None })
        .unwrap();
    let actual: Vec<_> = function
        .attrs
        .iter()
        .filter(|attr| attr.path().is_ident("doc"))
        .map(|attr| quote!(#attr).to_string())
        .collect();

    assert_eq!(actual, expected, "The exported function must retain its documentation");
}
