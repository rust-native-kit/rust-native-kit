//! One AST visitor drives both the procedural macro and the file watcher.
//! Only literal arguments of recognized UI constructors can become slots.
//! A change to any other token falls back to compiling the whole file.
use proc_macro2::{Span, TokenStream};
use quote::{ToTokens, format_ident, quote, quote_spanned};
use rnkit_live_protocol::{Change, Slot, Value};
use syn::{
    Block, Expr, ExprCall, Item, Lit, Token,
    parse::Parser,
    punctuated::Punctuated,
    visit_mut::{self, VisitMut},
};

#[derive(Debug)]
pub struct Source {
    shape: String,
    slots: Vec<(Slot, Value)>,
}
impl Source {
    /// Keep coordinates from the compiled source even if an edited literal
    /// moves every subsequent token on the line.
    pub fn changes(&self, next: &Self) -> Option<Vec<Change>> {
        if self.shape != next.shape || self.slots.len() != next.slots.len() {
            return None;
        }
        let mut changes = Vec::new();
        for ((slot, original), (_, value)) in self.slots.iter().zip(&next.slots) {
            if !original.compatible(value) {
                return None;
            }
            if original != value {
                changes.push(Change {
                    slot: slot.clone(),
                    original: original.clone(),
                    value: value.clone(),
                });
            }
        }
        Some(changes)
    }
}

pub fn analyze(file: &str, source: &str) -> syn::Result<Source> {
    Ok(analyze_tree(file, &mut syn::parse_file(source)?))
}

/// Classify one save from a single parse. The property rewrite touches only
/// screen and component bodies, which the API fingerprint removes in full.
pub fn analyze_save(file: &str, source: &str) -> syn::Result<(Source, ApiSource)> {
    let mut tree = syn::parse_file(source)?;
    let screen = analyze_tree(file, &mut tree);
    Ok((screen, ApiSource::from_tree(tree)))
}

fn analyze_tree(file: &str, tree: &mut syn::File) -> Source {
    api::strip_tests(&mut tree.items);
    let mut rewrite = Rewrite {
        kit: None,
        slots: Vec::new(),
    };
    rewrite.items(&mut tree.items);
    let slots = rewrite
        .slots
        .into_iter()
        .map(|(span, value)| {
            let start = span.start();
            (
                Slot::new(file, start.line as u32, start.column as u32 + 1),
                value,
            )
        })
        .collect();
    Source {
        shape: tree.to_token_stream().to_string(),
        slots,
    }
}

mod api;
pub use api::{ApiSource, api_part, api_sources, native_change, package_mark};

/// Rewrite a single annotated body. The macro caller selects the actual
/// Cargo alias for the facade. No Rust source strings are evaluated at runtime.
pub fn instrument(body: &mut Block, kit: &TokenStream) {
    Rewrite {
        kit: Some(kit),
        slots: Vec::new(),
    }
    .visit_block_mut(body);
}
struct Rewrite<'a> {
    kit: Option<&'a TokenStream>,
    slots: Vec<(Span, Value)>,
}

impl Rewrite<'_> {
    fn items(&mut self, items: &mut [Item]) {
        for item in items {
            match item {
                Item::Fn(f)
                    if f.attrs.iter().any(|a| {
                        a.path()
                            .segments
                            .last()
                            .is_some_and(|s| s.ident == "screen" || s.ident == "component")
                    }) =>
                {
                    self.visit_block_mut(&mut f.block);
                }
                Item::Mod(module) => {
                    if let Some((_, items)) = &mut module.content {
                        self.items(items)
                    }
                }
                _ => {}
            }
        }
    }
    fn record(&mut self, expr: &mut Expr, span: Span, kind: &str, value: Value) {
        let index = self.slots.len();
        self.slots.push((span, value));
        let call = if let Some(kit) = self.kit {
            let name = format_ident!("{kind}");
            let position = quote_spanned!(span=>#kit::__private::live::location(file!(),env!("CARGO_MANIFEST_DIR"),option_env!("RNKIT_LIVE_ROOT"),line!(),column!()));
            quote!(#kit::__private::live::#name(#position,#expr))
        } else {
            quote!(__rnkit_live_slot!(#kind,#index))
        };
        *expr = syn::parse2(call).expect("well-formed property");
    }
    fn string(&mut self, expr: &mut Expr) {
        if let Expr::Lit(literal) = expr
            && literal.attrs.is_empty()
            && let Lit::Str(s) = &literal.lit
            && s.suffix().is_empty()
        {
            let span = s.span();
            let value = Value::Text(s.value());
            self.record(expr, span, "label", value)
        }
    }
    fn length(&mut self, expr: &mut Expr, name: &str, kind: fn(u16) -> Value) {
        if let Expr::Lit(literal) = expr
            && literal.attrs.is_empty()
            && let Lit::Int(i) = &literal.lit
            && matches!(i.suffix(), "" | "u16")
            && let Ok(size) = i.base10_parse::<u16>()
        {
            let span = i.span();
            self.record(expr, span, name, kind(size));
        }
    }
    fn color(&mut self, expr: &mut Expr) {
        let Expr::Call(call) = expr else { return };
        if call.args.len() != 3 || !call.attrs.is_empty() {
            return;
        }
        let Expr::Path(path) = call.func.as_ref() else {
            return;
        };
        if path.qself.is_some()
            || !path.attrs.is_empty()
            || path.path.segments.len() != 2
            || path.path.segments[0].ident != "Color"
            || path.path.segments[1].ident != "rgb"
            || path.path.segments.iter().any(|s| !s.arguments.is_empty())
        {
            return;
        }
        let mut rgb = [0u8; 3];
        for (dest, arg) in rgb.iter_mut().zip(&call.args) {
            let Expr::Lit(lit) = arg else { return };
            let Lit::Int(i) = &lit.lit else { return };
            if !lit.attrs.is_empty() || !matches!(i.suffix(), "" | "u8") {
                return;
            }
            let Ok(n) = i.base10_parse::<u8>() else {
                return;
            };
            *dest = n;
        }
        let span = path.path.segments[0].ident.span();
        self.record(expr, span, "rgb", Value::Rgb(rgb))
    }
}
fn function(call: &ExprCall) -> Option<String> {
    let Expr::Path(path) = call.func.as_ref() else {
        return None;
    };
    path.path.get_ident().map(ToString::to_string)
}
fn container(mac: &syn::Macro) -> bool {
    mac.path
        .get_ident()
        .is_some_and(|id| id == "col" || id == "row" || id == "stack")
}
fn base(expr: &Expr) -> &Expr {
    match expr {
        Expr::MethodCall(m) => base(&m.receiver),
        Expr::Paren(p) => base(&p.expr),
        _ => expr,
    }
}
fn linear(expr: &Expr) -> bool {
    match base(expr) {
        Expr::Macro(m) => m
            .mac
            .path
            .get_ident()
            .is_some_and(|n| n == "col" || n == "row"),
        Expr::Call(c) => function(c).as_deref() == Some("view"),
        _ => false,
    }
}
fn view(expr: &Expr) -> bool {
    match expr {
        Expr::MethodCall(m) => view(&m.receiver),
        Expr::Macro(m) => container(&m.mac),
        Expr::Call(c) => matches!(
            function(c).as_deref(),
            Some("text" | "button" | "view" | "icon" | "text_field" | "text_area" | "scroll_view")
        ),
        Expr::Paren(p) => view(&p.expr),
        _ => false,
    }
}
impl VisitMut for Rewrite<'_> {
    fn visit_macro_mut(&mut self, mac: &mut syn::Macro) {
        if !container(mac) {
            return;
        }
        let parser = Punctuated::<Expr, Token![,]>::parse_terminated;
        if let Ok(mut args) = parser.parse2(mac.tokens.clone()) {
            for arg in &mut args {
                self.visit_expr_mut(arg);
            }
            mac.tokens = args.into_token_stream();
        }
    }
    // A callback can run long after view construction, outside its state
    // scope. Its implementation and nested items always need compilation.
    fn visit_expr_closure_mut(&mut self, _: &mut syn::ExprClosure) {}
    fn visit_item_mut(&mut self, _: &mut Item) {}
    fn visit_expr_mut(&mut self, node: &mut Expr) {
        visit_mut::visit_expr_mut(self, node);
        match node {
            Expr::Call(call) => {
                if let (Some("text" | "button"), 1) = (function(call).as_deref(), call.args.len()) {
                    self.string(&mut call.args[0]);
                }
            }
            Expr::MethodCall(method) if view(&method.receiver) && method.turbofish.is_none() => {
                match (method.method.to_string().as_str(), method.args.len()) {
                    ("label", 1) => self.string(&mut method.args[0]),
                    ("background" | "foreground", 1) => self.color(&mut method.args[0]),
                    ("border", 2) => self.color(&mut method.args[1]),
                    ("radius", 1) => self.length(&mut method.args[0], "radius", Value::Radius),
                    ("elevation", 1) => {
                        self.length(&mut method.args[0], "elevation", Value::Elevation)
                    }
                    ("font_size", 1) if matches!(base(&method.receiver), Expr::Call(c) if function(c).as_deref()==Some("text")) => {
                        self.length(&mut method.args[0], "font_size", Value::FontSize)
                    }
                    ("gap", 1) if linear(&method.receiver) => {
                        self.length(&mut method.args[0], "gap", Value::Gap)
                    }
                    ("padding", 1) if linear(&method.receiver) => {
                        self.length(&mut method.args[0], "padding", Value::Padding)
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_part_of_a_file_for_the_app_changes_with_its_functions_and_not_with_its_screens() {
        let file = |screen: &str, helper: &str, body: &str| {
            format!(
                "use rust_native::prelude::*;\n\
                 #[screen]\npub fn home() -> impl View {{ text(\"{screen}\") }}\n\
                 fn helper() -> u32 {{ {helper} }}\n\
                 mod inner {{ #[rust_native::api]\npub async fn load(id: u64) -> u32 {{ {body} }} }}\n"
            )
        };
        let first = api_part(&file("one", "1", "super::helper()"));
        assert!(first.is_some());
        // A screen changes, and so does the layout of the source.
        assert_eq!(api_part(&file("two", "1", "super::helper()")), first);
        assert_eq!(
            api_part(&file("one", "1", "super::helper()").replace("u32 {", "u32   {\n")),
            first
        );
        // What the function says, or what it may call, changes.
        assert_ne!(api_part(&file("one", "1", "super::helper() + 1")), first);
        assert_ne!(api_part(&file("one", "2", "super::helper()")), first);
        // No `#[api]` function, or no Rust at all.
        assert_eq!(
            api_part("#[screen]\nfn home() -> impl View { text(\"a\") }\nfn helper() {}"),
            None
        );
        assert_eq!(api_part("fn broken( {"), None);
    }
    fn read(code: &str) -> Source {
        analyze("src/page.rs", code).unwrap()
    }
    const PAGE: &str = r#"#[screen]
fn page() -> impl View {
    col! {text("첫째"), row!{button("둘째").on_press(|| note("logic"))}}
        .background(Color::rgb(0, 40, 255)).radius(12)
}"#;
    #[test]
    fn save_and_compiler_agree_on_api_identity_after_property_extraction() {
        let source = r#"
            #[api] fn send(body: String) { write(body) }
            mod parts {
                #[kit::component] fn reply() -> impl View { text("select") }
                fn write(body: String) { save(body) }
            }
            #[screen] fn chat() -> impl View { button("send").radius(12) }
        "#;
        let before = analyze("chat.rs", source).unwrap();
        let api = ApiSource::parse(source).unwrap();
        let edit = source.replace("select", "답장").replace("12", "24");
        let (screen, same) = analyze_save("chat.rs", &edit).unwrap();
        assert_eq!(same, api);
        assert_eq!(before.changes(&screen).unwrap().len(), 2);
        let helper = edit.replace("save(body)", "store(body)");
        let (_, changed) = analyze_save("chat.rs", &helper).unwrap();
        assert_ne!(changed, api);
        assert_eq!(Some(changed), ApiSource::parse(&helper));
    }

    #[test]
    fn inline_tests_change_neither_the_screen_shape_nor_the_host_key() {
        let before = "#[api] fn run() {} #[screen] fn page() -> impl View { text(\"ok\") }";
        let next = format!(
            "{before} #[test] fn test_it() {{}} #[cfg(test)] mod checks {{ fn helper() {{}} }}"
        );
        let (screen, api) = analyze_save("src/lib.rs", &next).unwrap();
        assert_eq!(Some(api), ApiSource::parse(before));
        assert_eq!(read(before).changes(&screen).unwrap().len(), 0);
    }

    #[test]
    fn only_known_literals_may_change_and_keys_keep_original_spans() {
        let first = read(PAGE);
        let next = read(
            &PAGE
                .replace("첫째", "a longer string")
                .replace("둘째", "바꾼 단추")
                .replace("40,", "84,")
                .replace("12)", "16)"),
        );
        let changes = first.changes(&next).unwrap();
        assert_eq!(changes.len(), 4);
        assert_eq!(changes[0].slot, Slot::new("src/page.rs", 3, 16));
        assert_eq!(
            changes[1].slot.column,
            PAGE.lines()
                .nth(2)
                .unwrap()
                .split("\"둘째")
                .next()
                .unwrap()
                .chars()
                .count() as u32
                + 1
        );
        assert_eq!(changes[2].value, Value::Rgb([0, 84, 255]));
        assert_eq!(changes[3].value, Value::Radius(16));
        assert!(
            first
                .changes(&read(
                    &PAGE.replace("둘째", "changed").replace("logic", "edit")
                ))
                .is_none()
        );
        assert!(
            first
                .changes(&read(&PAGE.replace("radius(12)", "radius(size)")))
                .is_none()
        );
        assert!(
            first
                .changes(&read(&PAGE.replace("0, 40", "0, 257")))
                .is_none()
        );
        assert!(
            first
                .changes(&read(&PAGE.replace("button(", "text(")))
                .is_none()
        );
        assert!(analyze("src/file.rs", "#[screen] fn half() {").is_err());
    }
    #[test]
    fn layout_edits_only_instrument_supported_constructors() {
        let code = r#"#[screen] fn page()->impl View {
            col!{text("Hi").font_size(12),stack!{text("Here")}.padding(3)}
               .gap(8).padding(10).elevation(4)
        }"#;
        let first = read(code);
        let changed = code
            .replace("12", "21")
            .replace("8)", "2)")
            .replace("10)", "20)");
        let edits = first.changes(&read(&changed)).unwrap();
        assert_eq!(
            edits.into_iter().map(|e| e.value).collect::<Vec<_>>(),
            vec![Value::FontSize(21), Value::Gap(2), Value::Padding(20)]
        );
        assert!(
            first
                .changes(&read(&code.replace("padding(3)", "padding(6)")))
                .is_none()
        );
        assert!(
            first
                .changes(&read(&code.replace("gap(8)", "gap(8+1)")))
                .is_none()
        );
    }

    #[test]
    fn no_rewrites_in_helpers_callbacks_or_arbitrary_macros() {
        let page = r#"#[component] fn a() -> impl View {
          let h=move || text("inside");
          foreign!{text("inside")}
          button("ok")
        }
        fn helper(){let _=text("inside");}"#;
        let source = read(page);
        assert_eq!(source.slots.len(), 1);
        assert!(
            source
                .changes(&read(&page.replace("inside", "x")))
                .is_none()
        );
        assert_eq!(
            source
                .changes(&read(&page.replace("ok", "x")))
                .unwrap()
                .len(),
            1
        );
    }
}
