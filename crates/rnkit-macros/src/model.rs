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
        let cfg = field.attrs.iter().filter(|a| a.path().is_ident("cfg"));
        init.push(quote!(#(#cfg)* #id: #kit::state(<#ty as ::core::default::Default>::default)));
        field.ty = parse_quote!(#kit::State<#ty>);
    }
    quote! {
        #[derive(Clone,Copy)]
        #item
        impl #kit::Model for #name {
            fn create() -> Self { Self { #(#init,)* } }
        }
    }
}
