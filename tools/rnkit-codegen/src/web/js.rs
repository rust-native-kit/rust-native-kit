//! BCD contains names, not signatures. Do not infer a receiver, number of
//! arguments or mutability from a name. This catalog supplies reviewed forms.
//! Members are indexed only when their Rust functions are emitted.
use super::names::snake;
use std::{collections::BTreeMap, fmt::Write};

#[derive(Default)]
pub(super) struct Catalog {
    pub names: BTreeMap<(&'static str, &'static str), String>,
    modules: BTreeMap<String, BTreeMap<String, String>>,
}
impl Catalog {
    fn add(
        &mut self,
        owner: &'static str,
        key: &'static str,
        name: &str,
        arguments: &str,
        result: &str,
        body: &str,
    ) {
        let module = match owner {
            "Infinity" | "NaN" | "isNaN" | "undefined" => "global".into(),
            "Intl.Segments" => "segments".into(),
            "WebAssembly.SuspendError" => "suspend_error".into(),
            "Proxy.handler" => "proxy_handler".into(),
            "RegExp" => "regexp".into(),
            _ => snake(owner),
        };
        let path = format!("rnkit_web_sdk::js::{module}::{name}");
        assert!(self.names.insert((owner, key), path).is_none());
        let doc = if key.is_empty() {
            owner.into()
        } else {
            format!("{owner} · {key}")
        };
        let code = format!(
            "    /// `{doc}`\n    #[inline]\n    pub fn {name}({arguments}) -> JsResult<{result}> {{\n        {body}\n    }}\n"
        );
        assert!(
            self.modules
                .entry(module)
                .or_default()
                .insert(name.into(), code)
                .is_none()
        );
    }
    pub fn source(&self) -> String {
        let mut out = include_str!("js_support.rs.in").to_owned();
        for (module, definitions) in &self.modules {
            let _ = writeln!(out, "\npub mod {module} {{\n    use super::*;");
            for function in definitions.values() {
                out.push_str(function)
            }
            out.push_str("}\n");
        }
        out
    }
}

pub(super) fn catalog() -> Catalog {
    let mut js = Catalog::default();
    js.add(
        "undefined",
        "",
        "undefined",
        "",
        "JsValue",
        "Ok(JsValue::UNDEFINED)",
    );
    js.add("Infinity", "", "infinity", "", "f64", "Ok(f64::INFINITY)");
    js.add("NaN", "", "nan", "", "f64", "Ok(f64::NAN)");
    js.add(
        "isNaN",
        "",
        "is_nan",
        "value: &JsValue",
        "bool",
        "coercive_nan(value)",
    );
    for (key, name) in [
        ("E", "e"),
        ("LN10", "ln10"),
        ("LN2", "ln2"),
        ("LOG10E", "log10_e"),
        ("LOG2E", "log2_e"),
        ("SQRT1_2", "sqrt_1_2"),
        ("SQRT2", "sqrt2"),
    ] {
        js.add(
            "Math",
            key,
            name,
            "",
            "f64",
            &format!(r#"num(get(&global("Math")?, "{key}")?)"#),
        );
    }
    for (key, name, ty, import) in [
        ("getBigInt64", "get_big_int64", "i64", "signed"),
        ("getBigUint64", "get_big_uint64", "u64", "unsigned"),
        ("setBigInt64", "set_big_int64", "i64", "write_signed"),
        ("setBigUint64", "set_big_uint64", "u64", "write_unsigned"),
    ] {
        let set = key.starts_with("set");
        let param = if set {
            format!("value: {ty}, ")
        } else {
            String::new()
        };
        let arg = if set { "value, " } else { "" };
        js.add(
            "DataView",
            key,
            name,
            &format!("view: &DataView, offset: u32, {param}little_endian: bool"),
            if set { "()" } else { ty },
            &format!("view.unchecked_ref::<IntView>().{import}(offset, {arg}little_endian)"),
        );
    }

    // %TypedArray% and the constructors of non-ordinary functions are intrinsics.
    // They cannot be retrieved by reading a same-named property of globalThis.
    for owner in [
        "AsyncFunction",
        "AsyncGeneratorFunction",
        "GeneratorFunction",
    ] {
        js.add(
            owner,
            "object",
            "constructor_of",
            "sample: &Function",
            "Function",
            &format!("exemplar(sample, {owner:?})"),
        );
        js.add(
            owner,
            "",
            "construct",
            "sample: &Function, parameters_and_body: &Array",
            "Function",
            "function(make(&constructor_of(sample)?, parameters_and_body)?)",
        );
    }
    for (owner, source) in [
        ("InternalError", "global(\"InternalError\")?"),
        (
            "WebAssembly.SuspendError",
            "get(&global(\"WebAssembly\")?, \"SuspendError\")?",
        ),
    ] {
        js.add(
            owner,
            "object",
            "constructor",
            "",
            "Function",
            &format!("function({source})"),
        );
        js.add(
            owner,
            "",
            "construct",
            "arguments: &Array",
            "JsValue",
            "make(&constructor()?, arguments)",
        );
    }
    js.add(
        "Iterator",
        "",
        "construct_subclass",
        "new_target: &Function",
        "JsValue",
        r#"subclass(&function(global("Iterator")?)?, &Array::new(), new_target)"#,
    );
    js.add(
        "String",
        "",
        "boxed",
        "value: Option<&JsValue>",
        "JsValue",
        r#"make(&function(global("String")?)?, &value.map_or_else(Array::new, Array::of1))"#,
    );
    js.add("Symbol","","create","description: Option<&str>","JsValue",r#"invoke(&function(global("Symbol")?)?, &JsValue::UNDEFINED, &description.map_or_else(Array::new, |s| Array::of1(&JsValue::from_str(s))))"#);
    js.add(
        "Symbol",
        "matchAll",
        "match_all",
        "",
        "JsValue",
        r#"symbol_key("matchAll")"#,
    );

    for owner in [
        "Array",
        "ArrayBuffer",
        "Map",
        "Promise",
        "RegExp",
        "Set",
        "SharedArrayBuffer",
        "TypedArray",
    ] {
        let source = if owner == "TypedArray" {
            "typed_constructor()?".into()
        } else {
            format!("global({owner:?})?")
        };
        js.add(
            owner,
            "@@species",
            "species",
            "",
            "JsValue",
            &format!(r#"read(&{source}, &symbol_key("species")?)"#),
        );
    }
    js.add(
        "Array",
        "@@unscopables",
        "unscopables",
        "array: &Array",
        "JsValue",
        r#"read(array, &symbol_key("unscopables")?)"#,
    );
    for (owner, ty) in [
        ("Array", "Array"),
        ("Map", "js_sys::Map"),
        ("Set", "js_sys::Set"),
        ("Iterator", "JsValue"),
        ("Intl.Segments", "JsValue"),
        ("TypedArray", "JsValue"),
    ] {
        js.add(
            owner,
            "@@iterator",
            "iterator",
            &format!("value: &{ty}"),
            "JsValue",
            r#"symbolic(value, "iterator", &[])"#,
        );
    }
    js.add(
        "String",
        "@@iterator",
        "iterator",
        "value: &JsString",
        "JsValue",
        r#"primitive("String", value, "iterator", &[])"#,
    );
    js.add(
        "Symbol",
        "@@toPrimitive",
        "to_primitive",
        "value: &js_sys::Symbol, hint: &str",
        "JsValue",
        r#"primitive("Symbol", value, "toPrimitive", &[hint.into()])"#,
    );
    js.add(
        "Date",
        "@@toPrimitive",
        "to_primitive",
        "value: &js_sys::Date, hint: &str",
        "JsValue",
        r#"symbolic(value, "toPrimitive", &[hint.into()])"#,
    );
    js.add(
        "Function",
        "@@hasInstance",
        "has_instance",
        "constructor: &Function, value: &JsValue",
        "bool",
        r#"boolean(symbolic(constructor, "hasInstance", &[value.clone()])?)"#,
    );
    for owner in ["Iterator", "DisposableStack"] {
        js.add(
            owner,
            "@@dispose",
            "dispose",
            "value: &JsValue",
            "()",
            r#"symbolic(value, "dispose", &[]).map(drop)"#,
        );
    }
    for owner in ["AsyncIterator", "AsyncDisposableStack"] {
        js.add(
            owner,
            "@@asyncDispose",
            "async_dispose",
            "value: &JsValue",
            "JsValue",
            r#"symbolic(value, "asyncDispose", &[])"#,
        );
    }
    js.add(
        "AsyncIterator",
        "@@asyncIterator",
        "async_iterator",
        "value: &JsValue",
        "JsValue",
        r#"symbolic(value, "asyncIterator", &[])"#,
    );
    for key in ["@@match", "@@matchAll", "@@replace", "@@search", "@@split"] {
        let symbol = &key[2..];
        let (extra, args) = match key {
            "@@replace" => (", replacement: &JsValue", ", replacement.clone()"),
            "@@split" => (", limit: Option<u32>", ", limit.into()"),
            _ => ("", ""),
        };
        let name = if symbol == "match" {
            "matches".to_owned()
        } else {
            snake(symbol)
        };
        js.add(
            "RegExp",
            key,
            &name,
            &format!("pattern: &js_sys::RegExp, text: &str{extra}"),
            "JsValue",
            &format!("symbolic(pattern, {symbol:?}, &[text.into(){args}])"),
        );
    }
    js.add(
        "RegExp",
        "compile",
        "compile",
        "regexp: &js_sys::RegExp, pattern: &JsValue, flags: Option<&str>",
        "JsValue",
        r#"call(regexp, "compile", &[pattern.clone(), flags.into()])"#,
    );
    add_members(&mut js);
    typed_arrays(&mut js);
    js
}

fn add_members(js: &mut Catalog) {
    // Coercion (including the year offset of Date) happens in JavaScript.
    js.add(
        "Date",
        "getYear",
        "get_year",
        "date: &js_sys::Date",
        "f64",
        r#"num(call(date, "getYear", &[])?)"#,
    );
    js.add(
        "Date",
        "setYear",
        "set_year",
        "date: &js_sys::Date, year: f64",
        "f64",
        r#"num(call(date, "setYear", &[year.into()])?)"#,
    );
    js.add(
        "Date",
        "toGMTString",
        "to_gmt_string",
        "date: &js_sys::Date",
        "String",
        r#"string_value(call(date, "toGMTString", &[])?)"#,
    );
    for name in ["arguments", "caller", "displayName"] {
        js.add(
            "Function",
            name,
            &snake(name),
            "value: &Function",
            "JsValue",
            &format!("get(value, {name:?})"),
        );
    }
    for name in ["columnNumber", "lineNumber", "fileName", "stack"] {
        js.add(
            "Error",
            name,
            &snake(name),
            "error: &js_sys::Error",
            "JsValue",
            &format!("get(error, {name:?})"),
        );
    }
    js.add(
        "Error",
        "captureStackTrace",
        "capture_stack_trace",
        "target: &Object, skip: Option<&Function>",
        "()",
        r#"let receiver = global("Error")?;
        let mut params = vec![target.clone().into()];
        if let Some(skip) = skip { params.push(skip.clone().into()); }
        call(&receiver, "captureStackTrace", &params).map(drop)"#,
    );
    // Legacy String methods produce markup. Return a string without inserting
    // that text into any document.
    for key in [
        "anchor",
        "big",
        "blink",
        "bold",
        "fixed",
        "fontcolor",
        "fontsize",
        "italics",
        "link",
        "small",
        "strike",
        "sub",
        "sup",
    ] {
        let (arg, params) = if matches!(key, "anchor" | "fontcolor" | "fontsize" | "link") {
            (", attribute: &str", "attribute.into()")
        } else {
            ("", "")
        };
        js.add(
            "String",
            key,
            key,
            &format!("value: &JsString{arg}"),
            "String",
            &format!(r#"string_value(method("String", value, "{key}", &[{params}])?)"#),
        );
    }
    for key in [
        "defineGetter",
        "defineSetter",
        "lookupGetter",
        "lookupSetter",
    ] {
        let (arg, params) = if key.starts_with("define") {
            (", accessor: &Function", ", accessor.clone().into()")
        } else {
            ("", "")
        };
        js.add(
            "Object",
            key,
            &snake(key),
            &format!("object: &Object, key: &JsValue{arg}"),
            "JsValue",
            &format!(r#"method("Object", object, "__{key}__", &[key.clone(){params}])"#),
        );
    }
    js.add(
        "Object",
        "proto",
        "proto",
        "object: &Object",
        "JsValue",
        r#"get(object, "__proto__")"#,
    );
    js.add(
        "Proxy.handler",
        "object",
        "new",
        "",
        "Object",
        "Ok(Object::new())",
    );
    for key in [
        "apply",
        "construct",
        "defineProperty",
        "deleteProperty",
        "get",
        "getOwnPropertyDescriptor",
        "getPrototypeOf",
        "has",
        "isExtensible",
        "ownKeys",
        "preventExtensions",
        "set",
        "setPrototypeOf",
    ] {
        js.add("Proxy.handler",key,&snake(key),"handler: &Object, trap: &Function","()",&format!(r#"if write(handler, &"{key}".into(), trap)? {{ Ok(()) }} else {{ Err(invalid("handler rejected trap")) }}"#));
    }
    for key in ["abs", "cbrt", "sqrt", "sign", "pow", "min", "max"] {
        let (arg, params) = match key {
            "pow" => (
                "value: &js_sys::BigInt, power: &js_sys::BigInt",
                "&[value.clone().into(),power.clone().into()]",
            ),
            "min" | "max" => (
                "values: &[js_sys::BigInt]",
                "&values.iter().cloned().map(Into::into).collect::<Vec<_>>()",
            ),
            _ => ("value: &js_sys::BigInt", "&[value.clone().into()]"),
        };
        js.add(
            "BigInt",
            key,
            key,
            arg,
            "JsValue",
            &format!(r#"call(&global("BigInt")?, "{key}", {params})"#),
        );
    }
    for key in ["chunks", "windows"] {
        js.add(
            "Iterator",
            key,
            key,
            "iterator: &JsValue, size: u32",
            "JsValue",
            &format!("call(iterator, {key:?}, &[size.into()])"),
        );
    }
    js.add(
        "Iterator",
        "includes",
        "includes",
        "iterator: &JsValue, value: &JsValue",
        "bool",
        r#"boolean(call(iterator, "includes", &[value.clone()])?)"#,
    );
    js.add(
        "Iterator",
        "join",
        "join",
        "iterator: &JsValue, separator: Option<&str>",
        "String",
        r#"string_value(call(iterator, "join", &[separator.into()])?)"#,
    );
    for key in ["zip", "zipKeyed"] {
        js.add("Iterator",key,&snake(key),"iterables: &JsValue, options: Option<&Object>","JsValue",&format!(r#"call(&global("Iterator")?, "{key}", &[iterables.clone(), options.cloned().into()])"#));
    }
    for key in ["allKeyed", "allSettledKeyed"] {
        js.add("Promise",key,&snake(key),"values: &Object","js_sys::Promise",&format!(r#"call(&global("Promise")?, "{key}", &[values.clone().into()])?.dyn_into().map_err(|_| invalid("expected Promise"))"#));
    }
}

fn typed_arrays(js: &mut Catalog) {
    const OWNER: &str = "TypedArray";
    js.add(
        OWNER,
        "object",
        "constructor",
        "",
        "Function",
        "function(typed_constructor()?)",
    );
    js.add(
        OWNER,
        "name",
        "name",
        "constructor: &Function",
        "String",
        r#"string_value(get(constructor, "name")?)"#,
    );
    js.add(
        OWNER,
        "BYTES_PER_ELEMENT",
        "bytes_per_element",
        "constructor: &Function",
        "f64",
        r#"num(get(constructor, "BYTES_PER_ELEMENT")?)"#,
    );
    js.add(
        OWNER,
        "from",
        "from",
        "constructor: &Function, source: &JsValue, map: Option<&Function>, this: &JsValue",
        "JsValue",
        r#"call(constructor, "from", &[source.clone(), map.cloned().into(), this.clone()])"#,
    );
    js.add(
        OWNER,
        "of",
        "of",
        "constructor: &Function, values: &Array",
        "JsValue",
        r#"invoke(&function(get(constructor, "of")?)?, constructor, values)"#,
    );
    for key in ["entries", "keys", "values", "reverse"] {
        js.add(
            OWNER,
            key,
            key,
            "array: &JsValue",
            "JsValue",
            &format!("typed_method(array, {key:?}, &[])"),
        );
    }
    for key in ["every", "filter", "find", "findIndex", "map", "some"] {
        let (out, convert) = match key {
            "every" | "some" => ("bool", "boolean"),
            "findIndex" => ("f64", "num"),
            _ => ("JsValue", ""),
        };
        let mut body =
            format!("typed_method(array, {key:?}, &[callback.clone().into(), this.clone()])");
        if !convert.is_empty() {
            body = format!("{convert}({body}?)")
        }
        js.add(
            OWNER,
            key,
            &snake(key),
            "array: &JsValue, callback: &Function, this: &JsValue",
            out,
            &body,
        );
    }
    js.add(
        OWNER,
        "lastIndexOf",
        "last_index_of",
        "array: &JsValue, value: &JsValue, from: Option<i32>",
        "f64",
        r#"let mut params=vec![value.clone()];
        if let Some(start)=from { params.push(start.into()); }
        num(typed_method(array, "lastIndexOf", &params)?)"#,
    );
    js.add(
        OWNER,
        "sort",
        "sort",
        "array: &JsValue, compare: Option<&Function>",
        "JsValue",
        r#"typed_method(array, "sort", &[compare.cloned().into()])"#,
    );
    for key in ["reduce", "reduceRight"] {
        js.add(
            OWNER,
            key,
            &snake(key),
            "array: &JsValue, callback: &Function, initial: Option<&JsValue>",
            "JsValue",
            &format!(
                r#"let mut params=vec![callback.clone().into()];
        if let Some(initial)=initial {{ params.push(initial.clone()); }}
        typed_method(array, "{key}", &params)"#
            ),
        );
    }
    js.add(
        OWNER,
        "toString",
        "to_string",
        "array: &JsValue",
        "String",
        r#"string_value(typed_method(array, "toString", &[])?)"#,
    );
    js.add(
        OWNER,
        "join",
        "join",
        "array: &JsValue, separator: Option<&str>",
        "String",
        r#"string_value(typed_method(array, "join", &[separator.into()])?)"#,
    );
    js.add(OWNER,"toLocaleString","to_locale_string","array: &JsValue, locales: &JsValue, options: &JsValue","String",r#"string_value(typed_method(array, "toLocaleString", &[locales.clone(), options.clone()])?)"#);
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_table_entry_has_a_unique_function() {
        let catalog = super::catalog();
        assert_eq!(catalog.names.len(), 139);
        let functions = catalog
            .modules
            .values()
            .map(std::collections::BTreeMap::len)
            .sum::<usize>();
        assert_eq!(functions, catalog.names.len());
        assert_eq!(catalog.source().matches("    pub fn ").count(), functions);
    }
}
