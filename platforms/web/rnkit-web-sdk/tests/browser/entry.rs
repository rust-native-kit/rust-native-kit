//! One of each kind of binding that `rnkit-codegen` writes for the web, called
//! in a browser. `check.cjs`, next to this file, loads the page and sets
//! what each function gives next to what the browser says itself.
#![cfg(all(target_arch = "wasm32", target_os = "unknown"))]
mod language;
use js_sys::{Array, Function, Object, Promise, Reflect, Uint8Array, WebAssembly};
use rnkit_web_sdk::{
    CssPageDescriptors, CssUnitValue, CssUnparsedValue, ElementExt, GlobalDescriptor,
    MediaDecodingConfigurationExt, NodeFilterExt, NodeListExt, PerformanceExt,
    PerformanceObserverExt, RequestDestination, RequestExt, ResponseExt, SvgPathSegment,
    TableDescriptor, TableKind, TextEncoderExt, UrlPattern, UrlPatternInit, ValueType,
    WebAssemblyGlobalExt, WebAssemblyTableExt, css,
};
use wasm_bindgen::prelude::*;
use web_sys::{Document, Element};

fn document() -> Result<Document, JsValue> {
    let window = web_sys::window().ok_or("no window")?;
    Ok(window.document().ok_or("no document")?)
}

fn element(id: &str) -> Result<Element, JsValue> {
    Ok(document()?.get_element_by_id(id).ok_or("no such element")?)
}

fn list<const N: usize>(values: [JsValue; N]) -> Array {
    let list = Array::new();
    for value in &values {
        list.push(value);
    }
    list
}

/// A type that neither crate has: what makes it from a dictionary that is
/// made here too, an attribute, a method with one of its arguments, and a
/// dictionary that the browser gives, down to a record in it.
#[wasm_bindgen]
pub fn url_pattern() -> Result<Array, JsValue> {
    let init = UrlPatternInit::new();
    init.set_pathname("/books/:id");
    let pattern = UrlPattern::new_with_input(&init)?;
    let book = JsValue::from_str("https://example.com/books/7");
    let film = JsValue::from_str("https://example.com/films/7");
    let found = pattern.exec_with_input(&book)?;
    let pathname = found.and_then(|found| found.get_pathname());
    let groups = pathname.as_ref().and_then(|pathname| pathname.get_groups());
    let id = match &groups {
        Some(groups) => Reflect::get(groups, &"id".into())?,
        None => JsValue::NULL,
    };
    Ok(list([
        init.get_pathname().into(),
        init.get_hash().into(),
        pattern.pathname().into(),
        pattern.test_with_input(&book)?.into(),
        pattern.test_with_input(&film)?.into(),
        pathname.and_then(|pathname| pathname.get_input()).into(),
        id,
        pattern.exec_with_input(&film)?.is_none().into(),
    ]))
}

/// What `web-sys` leaves out of a type that it has: an attribute that can
/// be absent, read and set through the trait for the type.
#[wasm_bindgen]
pub fn aria_label(id: &str) -> Result<Array, JsValue> {
    let element = element(id)?;
    let before = element.aria_label();
    element.set_aria_label(Some("Close"));
    let set = element.aria_label();
    let attribute = element.get_attribute("aria-label");
    element.set_aria_label(None);
    Ok(list([
        before.into(),
        set.into(),
        attribute.into(),
        element.has_attribute("aria-label").into(),
    ]))
}

/// A method that `web-sys` leaves out, which gives a dictionary: how much
/// of the text was read and how many bytes it took, also when the text
/// does not fit.
#[wasm_bindgen]
pub fn encode_into() -> Result<Array, JsValue> {
    let encoder = web_sys::TextEncoder::new()?;
    let (bytes, short) = (
        Uint8Array::new_with_length(8),
        Uint8Array::new_with_length(2),
    );
    let whole = encoder.encode_into("héllo", &bytes)?;
    let part = encoder.encode_into("héllo", &short)?;
    Ok(list([
        whole.get_read().into(),
        whole.get_written().into(),
        bytes.get_index(0).into(),
        bytes.get_index(1).into(),
        bytes.get_index(2).into(),
        part.get_read().into(),
        part.get_written().into(),
    ]))
}

/// A function of a namespace, a type that inherits from another one that
/// is made here, and a method that takes any number of arguments.
#[wasm_bindgen]
pub fn css_px() -> Result<Array, JsValue> {
    let (three, four, half) = (css::px(3.0)?, css::px(4.0)?, css::px(0.5)?);
    let sum = three.add_with_values(&Array::of2(&four, &half))?;
    let made = CssUnitValue::new(2.0, "em")?;
    made.set_value(2.5);
    Ok(list([
        three.value().into(),
        three.unit().into(),
        sum.to("px")?.value().into(),
        sum.to_string().into(),
        made.to_string().into(),
        // A length cannot be made of an angle, so the browser throws.
        three.to("deg").is_err().into(),
    ]))
}

/// A type of `js-sys` inside a namespace, made with a number of arguments
/// that the crate does not take, from a dictionary that cannot be without
/// a value of an enum.
#[wasm_bindgen]
pub fn global() -> Result<Array, JsValue> {
    let descriptor = GlobalDescriptor::new(ValueType::I32);
    let unset = descriptor.get_mutable();
    descriptor.set_mutable(true);
    let global = WebAssembly::Global::new_1(&descriptor)?;
    let first = global.value();
    global.set_value(&JsValue::from(5));
    Ok(list([
        (descriptor.get_value() == ValueType::I32).into(),
        Reflect::get(&descriptor, &"value".into())?,
        unset.into(),
        descriptor.get_mutable().into(),
        first,
        global.value(),
    ]))
}

/// A method of a type inside a namespace, with a number of arguments that
/// `js-sys` does not take: without a value the place in the table is
/// emptied, and a place that the table does not have is an error.
#[wasm_bindgen]
pub fn table() -> Result<Array, JsValue> {
    let descriptor = TableDescriptor::new(TableKind::Anyfunc, &JsValue::from(1));
    let table = WebAssembly::Table::new(&descriptor)?;
    table.set_1(&JsValue::from(0))?;
    Ok(list([
        Reflect::get(&descriptor, &"element".into())?,
        table.length().into(),
        table.set_1(&JsValue::from(5)).is_err().into(),
    ]))
}

/// A type that no object of JavaScript stands for. A value is used as one,
/// and asking whether it is one says no without asking the browser.
#[wasm_bindgen]
pub fn hidden_type() -> Array {
    let segment: SvgPathSegment = Object::new().unchecked_into();
    segment.set_type("M");
    segment.set_values(&Array::of2(&JsValue::from(10), &JsValue::from(20)));
    list([
        segment.type_().into(),
        segment.values().length().into(),
        segment.dyn_ref::<SvgPathSegment>().is_none().into(),
    ])
}

/// An enum that `web-sys` has without every value: what the browser gives
/// comes as the whole enum, and a value that the crate lacks goes in.
#[wasm_bindgen]
pub fn whole_enum() -> Result<Array, JsValue> {
    let request = web_sys::Request::new_with_str("https://example.com/")?;
    let configuration = web_sys::MediaDecodingConfiguration::new(web_sys::MediaDecodingType::File);
    let file = configuration.get_type_();
    configuration.set_type_(rnkit_web_sdk::MediaDecodingType::Webrtc);
    Ok(list([
        (request.destination_() == RequestDestination::None).into(),
        (file == rnkit_web_sdk::MediaDecodingType::File).into(),
        (configuration.get_type_() == rnkit_web_sdk::MediaDecodingType::Webrtc).into(),
        Reflect::get(&configuration, &"type".into())?,
    ]))
}

/// A name of JavaScript that cannot be written after a dot, next to the
/// one that can, in a rule of a style sheet.
#[wasm_bindgen]
pub fn dashed_name() -> Result<Array, JsValue> {
    let document = document()?;
    let style = document.create_element("style")?;
    style.set_text_content(Some("@page { margin-top: 3cm; }"));
    document.head().ok_or("no head")?.append_child(&style)?;
    let sheet = style.unchecked_ref::<web_sys::HtmlStyleElement>().sheet();
    let sheet: web_sys::CssStyleSheet = sheet.ok_or("no sheet")?.unchecked_into();
    let rule = sheet.css_rules()?.item(0).ok_or("no rule")?;
    let descriptors: CssPageDescriptors = rule
        .unchecked_ref::<web_sys::CssPageRule>()
        .style()
        .unchecked_into();
    let read = [descriptors.margin_top_(), descriptors.margin_top()];
    descriptors.set_margin_top_("1cm");
    let set = descriptors.margin_top();
    let text = rule.css_text();
    style.remove();
    let [dashed, plain] = read;
    Ok(list([dashed.into(), plain.into(), set.into(), text.into()]))
}

/// A method that `web-sys` has with one argument, with the two that the
/// standard takes: the function is called with the second as `this`.
#[wasm_bindgen]
pub fn for_each(id: &str) -> Result<Array, JsValue> {
    let seen = Array::new();
    let callback = Function::new_with_args("node, index", "this.push(index + node.textContent)");
    element(id)?
        .child_nodes()
        .for_each_with_this_arg(&callback, &seen)?;
    Ok(seen)
}

/// An attribute of the class itself, not of a value of it, that is a list.
#[wasm_bindgen]
pub fn entry_types() -> Array {
    web_sys::PerformanceObserver::supported_entry_types()
}

/// Constants of a type, which Rust has without asking the browser.
#[wasm_bindgen]
pub fn constants() -> Array {
    type Filter = web_sys::NodeFilter;
    list([
        Filter::SHOW_ALL.into(),
        Filter::SHOW_TEXT.into(),
        Filter::FILTER_REJECT.into(),
    ])
}

/// What a type that can be gone through stands for, and a value that is
/// asked whether it is of a type that is made here.
#[wasm_bindgen]
pub fn style_map(id: &str) -> Result<Array, JsValue> {
    let map = element(id)?.computed_style_map()?;
    let width: CssUnitValue = map.get("width")?.dyn_into()?;
    let keys = map.keys().next()?;
    Ok(list([
        width.value().into(),
        width.unit().into(),
        map.has("width")?.into(),
        (map.size() > 100).into(),
        Reflect::get(&keys, &"done".into())?,
        map.get("no-such-property").is_err().into(),
    ]))
}

/// What a map stands for: a value by its key, or nothing.
#[wasm_bindgen]
pub fn event_counts() -> Result<Array, JsValue> {
    let window = web_sys::window().ok_or("no window")?;
    let counts = window.performance().ok_or("no performance")?.event_counts();
    Ok(list([
        counts.get("click").into(),
        counts.get("no-such-event").into(),
        counts.has("click").into(),
        (counts.size() > 10).into(),
    ]))
}

/// What is read and set by a number, and what makes a value from a list.
#[wasm_bindgen]
pub fn indexed() -> Result<Array, JsValue> {
    let value = CssUnparsedValue::new(&Array::of2(&"a".into(), &"b".into()))?;
    let before = value.get(1);
    value.set(0, &"c".into())?;
    Ok(list([
        value.length().into(),
        before,
        value.get(0),
        value.get(5).is_undefined().into(),
        value.to_string().into(),
    ]))
}

/// A method of the class itself, under a name that `web-sys` has for
/// another one.
#[wasm_bindgen]
pub fn response_json() -> Result<Array, JsValue> {
    let data = Object::new();
    Reflect::set(&data, &"a".into(), &1.into())?;
    let response = web_sys::Response::json_static(&data)?;
    Ok(list([
        response.status().into(),
        response.headers().get("content-type")?.into(),
    ]))
}

/// A method that gives a promise, for the page to wait for.
#[wasm_bindgen]
pub fn request_bytes() -> Result<Promise, JsValue> {
    let init = web_sys::RequestInit::new();
    init.set_method("POST");
    init.set_body(&"abc".into());
    web_sys::Request::new_with_str_and_init("https://example.com/", &init)?.bytes()
}

/// Three drawImage arities, then two distinct three-argument isPointInPath
/// imports. Compare observable pixels and hit tests in a real browser.
#[wasm_bindgen]
pub fn canvas_overloads() -> Result<Array, JsValue> {
    use web_sys::{CanvasRenderingContext2d, CanvasWindingRule, HtmlCanvasElement, Path2d};
    fn canvas(width: u32) -> Result<(HtmlCanvasElement, CanvasRenderingContext2d), JsValue> {
        let element = document()?
            .create_element("canvas")?
            .dyn_into::<HtmlCanvasElement>()?;
        element.set_width(width);
        element.set_height(1);
        let context = element
            .get_context("2d")?
            .ok_or("missing 2d context")?
            .dyn_into()?;
        Ok((element, context))
    }
    let (image, src) = canvas(2)?;
    src.set_fill_style_str("#ff0000");
    src.fill_rect(0., 0., 1., 1.);
    src.set_fill_style_str("#0000ff");
    src.fill_rect(1., 0., 1., 1.);
    let (_dst, ctx) = canvas(7)?;
    ctx.set_image_smoothing_enabled(false);
    ctx.draw_image_with_html_canvas_element(&image, 0., 0.)?;
    ctx.draw_image_with_html_canvas_element_and_dw_and_dh(&image, 2., 0., 4., 1.)?;
    ctx.draw_image_with_html_canvas_element_and_sw_and_sh_and_dx_and_dy_and_dw_and_dh(
        &image, 1., 0., 1., 1., 6., 0., 1., 1.,
    )?;
    let result = Array::new();
    let pixels = ctx.get_image_data(0., 0., 7., 1.)?.data();
    for pixel in pixels.0.chunks_exact(4) {
        result.push(&u32::from_be_bytes(pixel.try_into().unwrap()).into());
    }
    let path = Path2d::new()?;
    path.rect(0., 0., 1., 1.);
    result.push(
        &ctx.is_point_in_path_with_path_2d_and_f64(&path, 0.5, 0.5)
            .into(),
    );
    result.push(
        &ctx.is_point_in_path_with_f64_and_canvas_winding_rule(
            0.5,
            0.5,
            CanvasWindingRule::Nonzero,
        )
        .into(),
    );
    Ok(result)
}

/// Both the fixed and packed imports must preserve order and node identity.
#[wasm_bindgen]
pub fn variadic_append() -> Result<Array, JsValue> {
    let document = document()?;
    let target = document.create_element("section")?;
    let a = document.create_element("b")?;
    let b = document.create_element("i")?;
    a.set_text_content(Some("A"));
    b.set_text_content(Some("B"));
    target.append_with_node_2(&a, &b)?;
    target.append_with_str_2("한", "글")?;
    target.append_with_str(&list(["!".into(), "?".into()]))?;
    Ok(list([
        target.text_content().into(),
        target
            .first_child()
            .is_some_and(|v| v.is_same_node(Some(&a)))
            .into(),
    ]))
}
