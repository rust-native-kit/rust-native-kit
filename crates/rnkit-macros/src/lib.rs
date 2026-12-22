//! Attribute macros keep user code behind the instance's lazy build boundary.
mod api;
mod model;
#[cfg(feature = "translations")]
mod translations;
use proc_macro::TokenStream;
use proc_macro_crate::{FoundCrate, crate_name};
use proc_macro2::TokenStream as Tokens;
use quote::{format_ident, quote};
use syn::{Error, ItemFn, ReturnType, Type, parse_macro_input, parse_quote};

fn kit_path() -> Tokens {
    match crate_name("rust-native-kit") {
        // The package's default library is called rust_native.
        Ok(FoundCrate::Name(alias)) if alias != "rust_native_kit" => {
            let name = format_ident!("{}", alias);
            quote!(::#name)
        }
        _ => quote!(::rust_native),
    }
}

/// Allocate an independent state and hook scope for each mounted instance.
#[proc_macro_attribute]
pub fn component(args: TokenStream, item: TokenStream) -> TokenStream {
    if !args.is_empty() {
        return Error::new_spanned(Tokens::from(args), "expected #[component]")
            .into_compile_error()
            .into();
    }
    expand(parse_macro_input!(item as ItemFn), Role::Component).into()
}

/// Declare a lazy screen. Use `#[screen(result = MyType)]` for a typed result.
#[proc_macro_attribute]
pub fn screen(args: TokenStream, item: TokenStream) -> TokenStream {
    let mut result = None;
    let options = syn::meta::parser(|meta| {
        if !meta.path.is_ident("result") || result.is_some() {
            return Err(meta.error("expected one result = Type"));
        }
        result = Some(meta.value()?.parse::<Box<Type>>()?);
        Ok(())
    });
    parse_macro_input!(args with options);
    expand(parse_macro_input!(item as ItemFn), Role::Screen(result)).into()
}

enum Role {
    Component,
    Screen(Option<Box<Type>>),
}

fn returns_view(output: &ReturnType) -> bool {
    let ReturnType::Type(_, ty) = output else {
        return false;
    };
    let Type::ImplTrait(ty) = ty.as_ref() else {
        return false;
    };
    ty.bounds.len() == 1
        && matches!(ty.bounds.first(),Some(syn::TypeParamBound::Trait(bound))
        if bound.path.segments.last().is_some_and(|segment|segment.ident=="View"))
}

#[cfg(feature = "live")]
fn application_package(root: &std::ffi::OsStr, package: &std::ffi::OsStr) -> bool {
    use std::path::Path;
    let root = Path::new(root);
    let package = Path::new(package);
    if root == package {
        return true;
    }
    // Cargo and the workspace picker can use a symlink or different Win32
    // path prefixes for the same directory.
    matches!((root.canonicalize(),package.canonicalize()), (Ok(a), Ok(b)) if a == b)
}

fn expand(mut f: ItemFn, role: Role) -> Tokens {
    if f.sig.asyncness.is_some()
        || f.sig.constness.is_some()
        || matches!(f.sig.safety, syn::Safety::Unsafe(_))
        || !returns_view(&f.sig.output)
    {
        return Error::new_spanned(&f.sig, "expected a synchronous fn returning impl View")
            .into_compile_error();
    }
    let kit = kit_path();
    let name = &f.sig.ident;
    let label = quote!(concat!(module_path!(), "::", stringify!(#name)));
    let mut registration = Tokens::new();
    let mut capture = Tokens::new();
    if matches!(&role, Role::Screen(None))
        && f.sig.generics.params.is_empty()
        && cfg!(feature = "live")
        && std::env::var("RNKIT_LIVE_BUILD").as_deref() == Ok("vm-guest")
        && let Some(args) = restorable_args(&f)
    {
        let ids = args.iter().map(|(n, _)| n);
        let types = args.iter().map(|(_, ty)| ty);
        let count = args.len();
        let signature = quote!(concat!(#label,"(",#(stringify!(#types),",",)*")"));
        capture = quote! {
            #kit::__private::guest::capture(#signature, vec![#(::std::string::ToString::to_string(&#ids)),*]);
        };
        let types = args.iter().map(|(_, ty)| ty);
        registration = quote! {
            const _: () = {
                #[unsafe(export_name=concat!("__rnkit_route::", #label))]
                extern "C" fn __rnkit_register() {
                    #kit::__private::guest::register(#signature, |args| {
                        if args.len()!=#count {return None;}
                        let mut _values=args.iter();
                        let screen=#name(#(_values.next()?.parse::<#types>().ok()?),*);
                        Some(#kit::View::into_node(screen))
                    });
                }
            };
        };
    }
    let body = f.block;
    #[cfg(feature = "live")]
    let body = {
        let mut live = body.clone();
        let caller = proc_macro2::Ident::new(
            "__rnkit_declaration_caller",
            proc_macro2::Span::mixed_site(),
        );
        let site = quote::quote_spanned!(name.span()=> (file!(),line!(),column!()));
        // Cargo unifies features across the graph. A consumer may enable
        // `live` to inspect a screen without running the dev server. Preserve
        // static labels/constraints and state identity in those builds.
        // The option_env! calls below also track both variables in dep-info,
        // including when the first compilation has no development session.
        if std::env::var_os("RNKIT_LIVE_BUILD").is_some_and(|s| !s.is_empty())
            && let (Some(root), Some(package)) = (
                std::env::var_os("RNKIT_LIVE_ROOT"),
                std::env::var_os("CARGO_MANIFEST_DIR"),
            )
            && application_package(&root, &package)
        {
            rnkit_live_syntax::instrument(&mut live, &kit);
        }
        quote!({
            #kit::__rnkit_live_body!({
                let _ = option_env!("RNKIT_LIVE_ROOT");
                #kit::__private::live::begin(option_env!("RNKIT_LIVE_BUILD"));
                #kit::__private::live::declared(#label, #site.0, #site.1, #site.2, #caller);
                #live
            }, #body)
        })
    };
    f.block = if let Role::Screen(output) = role {
        // Only result screens expose a typed, local navigation() constructor.
        let (result, argument) = match output {
            Some(ty) => (
                ty,
                quote!(
                    #[allow(unused_variables)]
                    navigation
                ),
            ),
            None => (parse_quote!(()), quote!(_)),
        };
        f.sig.output = parse_quote!(-> impl #kit::Screen<Output = #result>);
        parse_quote!({ #kit::__private::screen::<#result, _>(#label, move |#argument| {#capture #body}) })
    } else {
        f.sig.output = parse_quote!(-> impl #kit::SizeExt);
        parse_quote!({ #kit::__private::component(#label, move || #body) })
    };
    #[cfg(feature = "live")]
    {
        let caller = proc_macro2::Ident::new(
            "__rnkit_declaration_caller",
            proc_macro2::Span::mixed_site(),
        );
        f.attrs
            .push(parse_quote!(#[cfg_attr(debug_assertions,track_caller)]));
        let block = f.block;
        f.block = parse_quote!({
            #[cfg(debug_assertions)]
            let #caller=::std::panic::Location::caller();
            #block
        });
    }
    quote!(#f #registration)
}

// Use the signature as part of the key. A change in parameter type must
// not reinterpret a previous value or invoke an arbitrary application parser.
fn restorable_args(f: &ItemFn) -> Option<Vec<(&syn::Ident, &syn::Type)>> {
    f.sig
        .inputs
        .iter()
        .map(|arg| {
            let syn::FnArg::Typed(arg) = arg else {
                return None;
            };
            let syn::Pat::Ident(id) = arg.pat.as_ref() else {
                return None;
            };
            let Type::Path(ty) = arg.ty.as_ref() else {
                return None;
            };
            let ident = ty.path.get_ident()?.to_string();
            if !matches!(
                ident.as_str(),
                "String"
                    | "char"
                    | "bool"
                    | "u8"
                    | "u16"
                    | "u32"
                    | "u64"
                    | "usize"
                    | "i8"
                    | "i16"
                    | "i32"
                    | "i64"
                    | "isize"
                    | "f32"
                    | "f64"
            ) {
                return None;
            }
            Some((&id.ident, arg.ty.as_ref()))
        })
        .collect()
}

/// Create a copyable model with one default-initialized State per named field.
#[proc_macro_attribute]
pub fn model(args: TokenStream, item: TokenStream) -> TokenStream {
    if !args.is_empty() {
        return Error::new_spanned(Tokens::from(args), "expected #[model]")
            .into_compile_error()
            .into();
    }
    model::expand(parse_macro_input!(item as syn::ItemStruct)).into()
}

/// Mark pure single-input work for `compute` on every target, including
/// Web Workers. The constant also has a `.call(value)` method for tests.
#[proc_macro_attribute]
pub fn worker(args: TokenStream, item: TokenStream) -> TokenStream {
    if !args.is_empty() {
        return Error::new_spanned(Tokens::from(args), "expected #[worker]")
            .into_compile_error()
            .into();
    }
    let mut function = parse_macro_input!(item as ItemFn);
    let sig = &function.sig;
    if sig.inputs.len() != 1
        || sig.asyncness.is_some()
        || matches!(sig.safety, syn::Safety::Unsafe(_))
        || !sig.generics.params.is_empty()
        || sig.variadic.is_some()
        || sig.abi.is_some()
    {
        return Error::new_spanned(
            sig,
            "a worker must be a safe synchronous function of one owned input with concrete types",
        )
        .into_compile_error()
        .into();
    }
    let Some(syn::FnArg::Typed(input)) = sig.inputs.first() else {
        return Error::new_spanned(sig, "a worker cannot receive self")
            .into_compile_error()
            .into();
    };
    let ty = input.ty.clone();
    let result = match &sig.output {
        ReturnType::Default => quote!(()),
        ReturnType::Type(_, ty) => quote!(#ty),
    };
    let kit = kit_path();
    let name = sig.ident.clone();
    let vis = std::mem::replace(&mut function.vis, syn::Visibility::Inherited);
    let attrs = std::mem::take(&mut function.attrs);
    let source = format!(
        "{}:{}:{}:{}",
        std::env::var("CARGO_PKG_NAME").unwrap_or_default(),
        std::env::var("CARGO_PKG_VERSION").unwrap_or_default(),
        name.span().unwrap().file(),
        name.span().unwrap().line()
    );
    let digest = source.bytes().fold(0xcbf29ce484222325u64, |h, b| {
        (h ^ b as u64).wrapping_mul(0x100000001b3)
    });
    let export = format_ident!(
        "__rnkit_worker_{digest:016x}_{}",
        name.to_string().trim_start_matches("r#")
    );
    let id = export.to_string();
    quote!{
        #(#attrs)*
        #[allow(non_upper_case_globals)]
        #vis const #name:#kit::Worker<#ty,#result>={
            #function
            #kit::Worker::named(#id,#name)
        };
        #[cfg(all(target_arch="wasm32",target_os="unknown",not(rnkit_vm_guest)))]
        #[doc(hidden)]
        #[#kit::__private::wasm_bindgen::prelude::wasm_bindgen(wasm_bindgen=#kit::__private::wasm_bindgen)]
        pub fn #export(input: ::std::vec::Vec<u8>) -> ::std::result::Result<::std::vec::Vec<u8>,#kit::__private::wasm_bindgen::JsValue>{
            #kit::__private::process_worker(#name,input)
        }
    }.into()
}

/// Kit-internal registration. Host entry calls the generated functions.
#[doc(hidden)]
#[proc_macro_attribute]
pub fn builtin(args: TokenStream, item: TokenStream) -> TokenStream {
    let function = parse_macro_input!(item as ItemFn);
    if args.is_empty() {
        return api::expand(function, true).into();
    }
    let version = parse_macro_input!(args as syn::LitInt);
    version
        .base10_parse()
        .and_then(|version| api::view(function, version, true))
        .unwrap_or_else(|err| err.into_compile_error())
        .into()
}

/// Make a function of each entry of the language files in a folder, such as
/// `translations!("locales")` or `translations!("locales", base = "ko")`.
/// The base has every text and stands in for a language without its own.
#[cfg(feature = "translations")]
#[proc_macro]
pub fn translations(input: TokenStream) -> TokenStream {
    translations::expand(parse_macro_input!(input as translations::Input))
        .unwrap_or_else(|err| err.into_compile_error())
        .into()
}

/// Mark a function that reaches the platform: a socket, a file, a database
/// or a class of the system.
///
/// In a finished app it is the function as written. While the screens run in
/// the interpreter, for hot reload or after an update over the air, the
/// function stays machine code in the app, and a screen calls it with
/// arguments and a result that serde can write and read.
#[proc_macro_attribute]
pub fn api(args: TokenStream, item: TokenStream) -> TokenStream {
    if !args.is_empty() {
        return Error::new_spanned(Tokens::from(args), "expected #[api]")
            .into_compile_error()
            .into();
    }
    api::expand(parse_macro_input!(item as ItemFn), false).into()
}

/// Keep a platform view's constructor and bindings in the app. The first
/// argument is a NativeProp<T>. Other arguments can include callbacks.
#[proc_macro_attribute]
pub fn native_view(args: TokenStream, item: TokenStream) -> TokenStream {
    let mut version = None;
    let options = syn::meta::parser(|meta| {
        if !meta.path.is_ident("version") || version.is_some() {
            return Err(meta.error("expected version = 1"));
        }
        version = Some(
            meta.value()?
                .parse::<syn::LitInt>()?
                .base10_parse::<u32>()?,
        );
        Ok(())
    });
    parse_macro_input!(args with options);
    api::view(
        parse_macro_input!(item as ItemFn),
        version.unwrap_or(1),
        false,
    )
    .unwrap_or_else(|err| err.into_compile_error())
    .into()
}

/// Mark a scenario for the external UI runner. The ordinary Rust test harness
/// lists this test as ignored. It never silently treats a recorded plan as UI.
#[proc_macro_attribute]
pub fn ui(args: TokenStream, item: TokenStream) -> TokenStream {
    let function = parse_macro_input!(item as ItemFn);
    let sig = &function.sig;
    if !args.is_empty()
        || sig.inputs.len() != 1
        || sig.asyncness.is_some()
        || sig.constness.is_some()
        || matches!(sig.safety, syn::Safety::Unsafe(_))
        || sig.abi.is_some()
        || sig.variadic.is_some()
        || !sig.generics.params.is_empty()
        || !matches!(sig.output, ReturnType::Default)
    {
        return Error::new_spanned(
            sig,
            "expected #[rnkit_test::ui] fn scenario(app: &App) { ... }",
        )
        .into_compile_error()
        .into();
    }
    let path = match crate_name("rnkit-test") {
        Ok(FoundCrate::Name(name)) => {
            let id = format_ident!("{}", name);
            quote!(::#id)
        }
        _ => quote!(::rnkit_test),
    };
    let name = &sig.ident;
    let attrs = &function.attrs;
    let vis = &function.vis;
    let args = &sig.inputs;
    let body = function.block;
    quote! {
        #(#attrs)*
        #[test]
        #[ignore = "requires rnkit test <scenario> --target <platform>"]
        #vis fn #name() -> ::std::io::Result<()> {
            #path::ui::record(stringify!(#name), |#args| #body)
        }
    }
    .into()
}
