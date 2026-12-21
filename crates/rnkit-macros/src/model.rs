use super::kit_path;
use proc_macro2::TokenStream;
use quote::quote;
use syn::{Error, Fields, ItemStruct, parse_quote};

pub fn expand(mut item: ItemStruct) -> TokenStream {
    let Fields::Named(fields) = &mut item.fields else {
        return Error::new_spanned(&item, "expected a model with named fields")
            .into_compile_error();
    };
    if !item.generics.params.is_empty() || item.generics.where_clause.is_some() {
        return Error::new_spanned(&item.generics, "generic models are not supported yet")
            .into_compile_error();
    }
    let kit = kit_path();
    let name = &item.ident;
    let mut init = Vec::new();
    for field in &mut fields.named {
        let id = &field.ident;
        let ty = &field.ty;
        // A composite handle (e.g. TaskQueue) already owns reactive state.
        // Be explicit instead of guessing what a field's type alias means.
        let mut mode = None;
        for attr in field.attrs.iter().filter(|a| a.path().is_ident("model")) {
            let Ok(option) = attr.parse_args::<syn::Ident>() else {
                return Error::new_spanned(
                    attr,
                    "expected #[model(handle)] or #[model(transient)]",
                )
                .into_compile_error();
            };
            if mode.is_some() || (option != "handle" && option != "transient") {
                return Error::new_spanned(
                    attr,
                    "choose one of #[model(handle)] and #[model(transient)]",
                )
                .into_compile_error();
            }
            mode = Some(option);
        }
        field.attrs.retain(|a| !a.path().is_ident("model"));
        let cfg = field.attrs.iter().filter(|a| a.path().is_ident("cfg"));
        let default = quote!(<#ty as ::core::default::Default>::default);
        if mode.as_ref().is_some_and(|m| m == "handle") {
            init.push(quote!(#(#cfg)* #id: #default()));
        } else {
            let make = if mode.is_some() {
                quote!(#kit::transient_state)
            } else {
                quote!(#kit::state)
            };
            init.push(quote!(#(#cfg)* #id: #make(#default)));
            field.ty = parse_quote!(#kit::State<#ty>);
        }
    }
    quote! {
        #[derive(Clone,Copy)]
        #item
        impl #kit::Model for #name {
            fn create() -> Self { Self { #(#init,)* } }
        }
    }
}
