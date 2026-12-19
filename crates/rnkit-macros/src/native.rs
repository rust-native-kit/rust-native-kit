//! `#[native]`: a function of the app that stays machine code.
use crate::kit_path;
use proc_macro2::{Span, TokenStream as Tokens};
use quote::{format_ident, quote};
use syn::{Error, FnArg, ItemFn, ReturnType, Type};

/// The same mark in both builds of the app: the one that keeps the function
/// and the one whose screens ask for it.
fn mark(text: &str) -> u64 {
    text.bytes().fold(0xcbf29ce484222325u64, |h, b| {
        (h ^ b as u64).wrapping_mul(0x100000001b3)
    })
}

/// The file of the function below the package, with `/` on every system.
fn file(span: Span) -> String {
    let span = span.unwrap();
    let path = match span.local_file() {
        Some(path) => std::env::var_os("CARGO_MANIFEST_DIR")
            .and_then(|root| path.strip_prefix(root).ok().map(|p| p.to_path_buf()))
            .unwrap_or(path)
            .to_string_lossy()
            .into_owned(),
        None => span.file(),
    };
    path.replace('\\', "/")
}

pub fn expand(function: ItemFn) -> Tokens {
    let sig = &function.sig;
    let refuse =
        |what: &dyn quote::ToTokens, why: &str| Error::new_spanned(what, why).into_compile_error();
    if !sig.generics.params.is_empty() || sig.generics.where_clause.is_some() {
        return refuse(
            &sig.generics,
            "a native function has concrete types: its arguments travel as bytes",
        );
    }
    if sig.constness.is_some()
        || matches!(sig.safety, syn::Safety::Unsafe(_))
        || sig.abi.is_some()
        || sig.variadic.is_some()
    {
        return refuse(
            sig,
            "a native function is a plain `fn` or `async fn`, without const, unsafe or extern",
        );
    }
    let kit = kit_path();
    let wire = quote!(#kit::__private::native);
    let (mut vars, mut types, mut owned, mut pass) = (vec![], vec![], vec![], vec![]);
    for (index, input) in sig.inputs.iter().enumerate() {
        let FnArg::Typed(input) = input else {
            return refuse(input, "a native function is free: it cannot receive self");
        };
        let var = format_ident!("__a{index}");
        let ty = &*input.ty;
        match ty {
            Type::Reference(to) if to.mutability.is_some() => {
                return refuse(
                    ty,
                    "a native function gets a copy of its arguments, so it cannot change one in place. Return the new value",
                );
            }
            Type::Reference(to) => {
                let of = &to.elem;
                owned.push(quote!(#wire::Owned<#of>));
                pass.push(quote!(&#var));
            }
            Type::ImplTrait(_) => {
                return refuse(ty, "a native function has concrete types: name the type");
            }
            _ => {
                owned.push(quote!(#ty));
                pass.push(quote!(#var));
            }
        }
        types.push(quote!(#ty));
        vars.push(var);
    }
    let result = match &sig.output {
        ReturnType::Default => quote!(()),
        ReturnType::Type(_, ty) if matches!(**ty, Type::ImplTrait(_)) => {
            return refuse(ty, "a native function has concrete types: name the type");
        }
        ReturnType::Type(_, ty) => quote!(#ty),
    };
    let name = &sig.ident;
    let words = name.to_string();
    let key = format!(
        "{}/{}:{}#{:016x}",
        std::env::var("CARGO_PKG_NAME").unwrap_or_default(),
        file(name.span()),
        words.trim_start_matches("r#"),
        mark(&quote!(#function).to_string())
    );
    let (vis, attrs, output) = (&function.vis, &function.attrs, &sig.output);
    let (run, stub) = if sig.asyncness.is_some() {
        (
            quote!(#wire::Run::Later(|input: &[u8]| {
                let (#(#vars,)*): (#(#owned,)*) = #wire::decode(input)?;
                ::std::result::Result::Ok(::std::boxed::Box::pin(async move {
                    #wire::encode(&#name(#(#pass),*).await)
                }))
            })),
            quote! {
                #(#attrs)* #vis async fn #name(#(#vars: #types),*) #output {
                    #[link(wasm_import_module = "rnkit_native")]
                    #[allow(unsafe_code)]
                    unsafe extern "C" {
                        #[link_name = #key]
                        safe fn call(args: *const u8, len: u32, token: u64) -> u32;
                    }
                    #wire::later(call, #words, &(#(#vars,)*)).await
                }
            },
        )
    } else {
        (
            quote!(#wire::Run::Now(|input: &[u8]| {
                let (#(#vars,)*): (#(#owned,)*) = #wire::decode(input)?;
                #wire::encode(&#name(#(#pass),*))
            })),
            quote! {
                #(#attrs)* #vis fn #name(#(#vars: #types),*) #output {
                    #[link(wasm_import_module = "rnkit_native")]
                    #[allow(unsafe_code)]
                    unsafe extern "C" {
                        #[link_name = #key]
                        safe fn call(args: *const u8, len: u32, token: u64) -> u32;
                        #[link_name = "$take"]
                        safe fn take(into: *mut u8);
                    }
                    #wire::now(call, take, #words, &(#(#vars,)*))
                }
            },
        )
    };
    // The kit chooses between the two, so that the app needs no cfg of its
    // own and its compiler has none to wonder about.
    quote! {
        #kit::__native_item! {
            app {
                #function
                // In every build, so that a value that cannot cross is found
                // at once and not only when the screens run in the interpreter.
                const _: fn() = || {
                    fn crosses<T: #wire::Wire>() {}
                    #(crosses::<#owned>();)*
                    crosses::<#result>();
                };
                #kit::__native_register! { #key, #run }
            }
            screen {
                #stub
            }
        }
    }
}
