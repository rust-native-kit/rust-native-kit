//! `#[api]`: a function of the app that stays machine code.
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

/// Each rustc invocation compiles a single crate. Read its sources once, even
/// when many API functions share a helper or a type defined in another file.
#[cfg(feature = "api-checks")]
fn package() -> Result<(u64, Tokens), &'static str> {
    use std::{path::PathBuf, sync::OnceLock};
    static MARK: OnceLock<Result<u64, String>> = OnceLock::new();
    let mut dependencies = Tokens::new();
    let mark = MARK
        .get_or_init(|| {
            let dir = std::env::var_os("CARGO_MANIFEST_DIR").ok_or("missing package directory")?;
            let root = PathBuf::from(dir);
            if !root.join("src").exists() {
                return Ok(0);
            }
            let files = rnkit_live_syntax::api_sources(&root)
                .map_err(|e| format!("cannot read the sources for #[api]: {e}"))?;
            // Cargo cannot see files read by a procedural macro. Even a module
            // compiled for only one target affects the keys on both sides. Ask
            // rustc to track these inputs once per crate, without emitting data.
            let paths = files
                .keys()
                .map(|file| root.join(file).to_string_lossy().into_owned());
            dependencies = quote! {
                const _: () = {
                    #(let _ = ::core::include_bytes!(#paths).len();)*
                };
            };
            Ok(rnkit_live_syntax::package_mark(&files))
        })
        .as_ref()
        .copied()
        .map_err(String::as_str)?;
    Ok((mark, dependencies))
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

// The kit has a single host entry point, so it can register its own
// functions in safe Rust. Application and plugin functions are discovered
// by the linker as before, even when declared in private modules.
fn registration(name: &syn::Ident, key: &str, run: Tokens, builtin: bool) -> Tokens {
    let kit = kit_path();
    if !builtin {
        return quote!(#kit::__api_register! { #key, #run });
    }
    let register = format_ident!("register_{}", name);
    quote! {
        #[cfg(any(feature = "ota", feature = "dev-vm"))]
        pub(crate) fn #register() {
            const RUN: #kit::__private::api::Run = #run;
            static FUNCTION: #kit::__private::api::Function = #kit::__private::api::Function::new(
                #kit::__rnkit_registered_key!(#key, RUN), RUN);
            #kit::__private::api::add(&FUNCTION);
        }
    }
}

pub fn expand(function: ItemFn, builtin: bool) -> Tokens {
    let sig = &function.sig;
    let refuse =
        |what: &dyn quote::ToTokens, why: &str| Error::new_spanned(what, why).into_compile_error();
    if !sig.generics.params.is_empty() || sig.generics.where_clause.is_some() {
        return refuse(
            &sig.generics,
            "an #[api] function has concrete types: its arguments travel as bytes",
        );
    }
    if sig.constness.is_some()
        || matches!(sig.safety, syn::Safety::Unsafe(_))
        || sig.abi.is_some()
        || sig.variadic.is_some()
    {
        return refuse(
            sig,
            "an #[api] function is a plain `fn` or `async fn`, without const, unsafe or extern",
        );
    }
    let kit = kit_path();
    let wire = quote!(#kit::__private::api);
    let (mut vars, mut types, mut owned, mut pass) = (vec![], vec![], vec![], vec![]);
    for (index, input) in sig.inputs.iter().enumerate() {
        let FnArg::Typed(input) = input else {
            return refuse(input, "an #[api] function is free: it cannot receive self");
        };
        let var = format_ident!("__a{index}");
        let ty = &*input.ty;
        match ty {
            Type::Reference(to) if to.mutability.is_some() => {
                return refuse(
                    ty,
                    "an #[api] function gets a copy of its arguments, so it cannot change one in place. Return the new value",
                );
            }
            Type::Reference(to) => {
                let of = &to.elem;
                owned.push(quote!(#wire::Owned<#of>));
                pass.push(quote!(&#var));
            }
            Type::ImplTrait(_) => {
                return refuse(ty, "an #[api] function has concrete types: name the type");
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
            return refuse(ty, "an #[api] function has concrete types: name the type");
        }
        ReturnType::Type(_, ty) => quote!(#ty),
    };
    let name = &sig.ident;
    let words = name.to_string();
    let (key, dependencies) = match identity(&function, "") {
        Ok(info) => info,
        Err(err) => return err.into_compile_error(),
    };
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
                    #[link(wasm_import_module = "rnkit_api")]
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
                    #[link(wasm_import_module = "rnkit_api")]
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
    let register = registration(name, &key, run, builtin);
    // The kit chooses between the two, so that the app needs no cfg of its
    // own and its compiler has none to wonder about.
    quote! {
        #dependencies
        #kit::__api_item! {
            app {
                #function
                // In every build, so that a value that cannot cross is found
                // at once and not only when the screens run in the interpreter.
                const _: fn() = || {
                    fn crosses<T: #wire::Wire>() {}
                    #(crosses::<#owned>();)*
                    crosses::<#result>();
                };
                #register
            }
            screen {
                #stub
            }
        }
    }
}

fn identity(function: &ItemFn, suffix: &str) -> syn::Result<(String, Tokens)> {
    let name = &function.sig.ident;
    let words = name.to_string();
    let body = mark(&quote!(#function).to_string());
    #[cfg(feature = "api-checks")]
    let (body, dependencies) = match package() {
        Ok((shared, inputs)) => (mark(&format!("{body:016x}/{shared:016x}")), inputs),
        Err(error) => return Err(Error::new_spanned(name, error)),
    };
    #[cfg(not(feature = "api-checks"))]
    let dependencies = Tokens::new();
    let key = format!(
        "{}/{}:{}{suffix}#{:016x}",
        std::env::var("CARGO_PKG_NAME").unwrap_or_default(),
        file(name.span()),
        words.trim_start_matches("r#"),
        body
    );
    Ok((key, dependencies))
}

pub fn view(function: ItemFn, version: u32, builtin: bool) -> syn::Result<Tokens> {
    let sig = &function.sig;
    if sig.asyncness.is_some()
        || sig.constness.is_some()
        || matches!(sig.safety, syn::Safety::Unsafe(_))
        || sig.abi.is_some()
        || sig.variadic.is_some()
        || !sig.generics.params.is_empty()
        || sig.generics.where_clause.is_some()
        || sig.inputs.is_empty()
    {
        return Err(Error::new_spanned(
            sig,
            "expected a plain fn taking a NativeProp<T> followed by optional wire arguments and returning Native",
        ));
    }
    let kit = kit_path();
    let wire = quote!(#kit::__private::api);
    let (key, dependencies) = identity(&function, &format!("@{version}"))?;
    let (vis, attrs, name, output) = (&function.vis, &function.attrs, &sig.ident, &sig.output);
    let mut types = Vec::new();
    for arg in &sig.inputs {
        let FnArg::Typed(arg) = arg else {
            return Err(Error::new_spanned(arg, "a native view is a free function"));
        };
        types.push(&arg.ty);
    }
    let prop = types.remove(0);
    let vars: Vec<_> = (0..types.len())
        .map(|i| format_ident!("__arg{i}"))
        .collect();
    let register = registration(
        name,
        &key,
        quote!(#wire::Run::View(|request, initial| {
            #wire::make_view(|| {
                let (#(#vars,)*): (#(#types,)*) = #wire::decode(&request.args)?;
                #wire::build_view(&request.key, initial, move |prop| #name(prop, #(#vars),*))
            })
        })),
        builtin,
    );
    Ok(quote! {
        #dependencies
        #kit::__api_item! {
            app {
                #function
                #register
            }
            screen {
                #(#attrs)* #vis fn #name(__prop: #prop, #(#vars: #types),*) #output {
                    #[link(wasm_import_module = "rnkit_view")]
                    unsafe extern "C" {
                        #[link_name = #key]
                        safe fn require();
                    }
                    require();
                    #wire::request_view(#key, __prop, (#(#vars,)*))
                }
            }
        }
    })
}
