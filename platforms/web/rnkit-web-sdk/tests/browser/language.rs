//! Test-only calls across the Wasm boundary. Keep these concrete paths in
//! sync with the public names in api-js.tsv and check them in a real realm.
use js_sys::{Array, DataView, Function, JsString, Object};
use rnkit_web_sdk::js;
use wasm_bindgen::prelude::*;

fn arg<T: JsCast>(value: &JsValue) -> Result<&T, JsValue> {
    value
        .dyn_ref()
        .ok_or_else(|| JsValue::from_str(std::any::type_name::<T>()))
}

#[wasm_bindgen]
pub fn builtin(
    name: &str,
    a: JsValue,
    b: JsValue,
    c: JsValue,
    d: JsValue,
) -> Result<JsValue, JsValue> {
    match name {
        "array::iterator" => js::array::iterator(arg::<Array>(&a)?),
        "array::species" => js::array::species(),
        "array::unscopables" => js::array::unscopables(arg::<Array>(&a)?),
        "array_buffer::species" => js::array_buffer::species(),
        "async_disposable_stack::async_dispose" => js::async_disposable_stack::async_dispose(&a),
        "async_function::construct" => {
            js::async_function::construct(arg::<Function>(&a)?, arg::<Array>(&b)?).map(Into::into)
        }
        "async_function::constructor_of" => {
            js::async_function::constructor_of(arg::<Function>(&a)?).map(Into::into)
        }
        "async_generator_function::construct" => {
            js::async_generator_function::construct(arg::<Function>(&a)?, arg::<Array>(&b)?)
                .map(Into::into)
        }
        "async_generator_function::constructor_of" => {
            js::async_generator_function::constructor_of(arg::<Function>(&a)?).map(Into::into)
        }
        "async_iterator::async_dispose" => js::async_iterator::async_dispose(&a),
        "async_iterator::async_iterator" => js::async_iterator::async_iterator(&a),
        "big_int::abs" => js::big_int::abs(arg::<js_sys::BigInt>(&a)?),
        "big_int::cbrt" => js::big_int::cbrt(arg::<js_sys::BigInt>(&a)?),
        "big_int::max" => js::big_int::max(
            &Array::from(&a)
                .iter()
                .map(|v| v.dyn_into())
                .collect::<Result<Vec<_>, _>>()?,
        ),
        "big_int::min" => js::big_int::min(
            &Array::from(&a)
                .iter()
                .map(|v| v.dyn_into())
                .collect::<Result<Vec<_>, _>>()?,
        ),
        "big_int::pow" => js::big_int::pow(arg::<js_sys::BigInt>(&a)?, arg::<js_sys::BigInt>(&b)?),
        "big_int::sign" => js::big_int::sign(arg::<js_sys::BigInt>(&a)?),
        "big_int::sqrt" => js::big_int::sqrt(arg::<js_sys::BigInt>(&a)?),
        "data_view::get_big_int64" => js::data_view::get_big_int64(
            arg::<DataView>(&a)?,
            b.as_f64().ok_or("number")? as u32,
            c.as_bool().ok_or("bool")?,
        )
        .map(Into::into),
        "data_view::get_big_uint64" => js::data_view::get_big_uint64(
            arg::<DataView>(&a)?,
            b.as_f64().ok_or("number")? as u32,
            c.as_bool().ok_or("bool")?,
        )
        .map(Into::into),
        "data_view::set_big_int64" => js::data_view::set_big_int64(
            arg::<DataView>(&a)?,
            b.as_f64().ok_or("number")? as u32,
            i64::try_from(c).map_err(|_| JsValue::from_str("integer"))?,
            d.as_bool().ok_or("bool")?,
        )
        .map(|()| JsValue::UNDEFINED),
        "data_view::set_big_uint64" => js::data_view::set_big_uint64(
            arg::<DataView>(&a)?,
            b.as_f64().ok_or("number")? as u32,
            u64::try_from(c).map_err(|_| JsValue::from_str("integer"))?,
            d.as_bool().ok_or("bool")?,
        )
        .map(|()| JsValue::UNDEFINED),
        "date::get_year" => js::date::get_year(arg::<js_sys::Date>(&a)?).map(Into::into),
        "date::set_year" => {
            js::date::set_year(arg::<js_sys::Date>(&a)?, b.as_f64().ok_or("number")?)
                .map(Into::into)
        }
        "date::to_gmt_string" => js::date::to_gmt_string(arg::<js_sys::Date>(&a)?).map(Into::into),
        "date::to_primitive" => {
            js::date::to_primitive(arg::<js_sys::Date>(&a)?, &b.as_string().ok_or("string")?)
        }
        "disposable_stack::dispose" => {
            js::disposable_stack::dispose(&a).map(|()| JsValue::UNDEFINED)
        }
        "error::capture_stack_trace" => {
            js::error::capture_stack_trace(arg::<Object>(&a)?, b.dyn_ref())
                .map(|()| JsValue::UNDEFINED)
        }
        "error::column_number" => js::error::column_number(arg::<js_sys::Error>(&a)?),
        "error::file_name" => js::error::file_name(arg::<js_sys::Error>(&a)?),
        "error::line_number" => js::error::line_number(arg::<js_sys::Error>(&a)?),
        "error::stack" => js::error::stack(arg::<js_sys::Error>(&a)?),
        "function::arguments" => js::function::arguments(arg::<Function>(&a)?),
        "function::caller" => js::function::caller(arg::<Function>(&a)?),
        "function::display_name" => js::function::display_name(arg::<Function>(&a)?),
        "function::has_instance" => {
            js::function::has_instance(arg::<Function>(&a)?, &b).map(Into::into)
        }
        "generator_function::construct" => {
            js::generator_function::construct(arg::<Function>(&a)?, arg::<Array>(&b)?)
                .map(Into::into)
        }
        "generator_function::constructor_of" => {
            js::generator_function::constructor_of(arg::<Function>(&a)?).map(Into::into)
        }
        "global::infinity" => js::global::infinity().map(Into::into),
        "global::is_nan" => js::global::is_nan(&a).map(Into::into),
        "global::nan" => js::global::nan().map(Into::into),
        "global::undefined" => js::global::undefined(),
        "internal_error::construct" => js::internal_error::construct(arg::<Array>(&a)?),
        "internal_error::constructor" => js::internal_error::constructor().map(Into::into),
        "iterator::chunks" => js::iterator::chunks(&a, b.as_f64().ok_or("number")? as u32),
        "iterator::construct_subclass" => js::iterator::construct_subclass(arg::<Function>(&a)?),
        "iterator::dispose" => js::iterator::dispose(&a).map(|()| JsValue::UNDEFINED),
        "iterator::includes" => js::iterator::includes(&a, &b).map(Into::into),
        "iterator::iterator" => js::iterator::iterator(&a),
        "iterator::join" => js::iterator::join(&a, b.as_string().as_deref()).map(Into::into),
        "iterator::windows" => js::iterator::windows(&a, b.as_f64().ok_or("number")? as u32),
        "iterator::zip" => js::iterator::zip(&a, b.dyn_ref()),
        "iterator::zip_keyed" => js::iterator::zip_keyed(&a, b.dyn_ref()),
        "map::iterator" => js::map::iterator(arg::<js_sys::Map>(&a)?),
        "map::species" => js::map::species(),
        "math::e" => js::math::e().map(Into::into),
        "math::ln10" => js::math::ln10().map(Into::into),
        "math::ln2" => js::math::ln2().map(Into::into),
        "math::log10_e" => js::math::log10_e().map(Into::into),
        "math::log2_e" => js::math::log2_e().map(Into::into),
        "math::sqrt2" => js::math::sqrt2().map(Into::into),
        "math::sqrt_1_2" => js::math::sqrt_1_2().map(Into::into),
        "object::define_getter" => {
            js::object::define_getter(arg::<Object>(&a)?, &b, arg::<Function>(&c)?)
        }
        "object::define_setter" => {
            js::object::define_setter(arg::<Object>(&a)?, &b, arg::<Function>(&c)?)
        }
        "object::lookup_getter" => js::object::lookup_getter(arg::<Object>(&a)?, &b),
        "object::lookup_setter" => js::object::lookup_setter(arg::<Object>(&a)?, &b),
        "object::proto" => js::object::proto(arg::<Object>(&a)?),
        "promise::all_keyed" => js::promise::all_keyed(arg::<Object>(&a)?).map(Into::into),
        "promise::all_settled_keyed" => {
            js::promise::all_settled_keyed(arg::<Object>(&a)?).map(Into::into)
        }
        "promise::species" => js::promise::species(),
        "proxy_handler::apply" => {
            js::proxy_handler::apply(arg::<Object>(&a)?, arg::<Function>(&b)?)
                .map(|()| JsValue::UNDEFINED)
        }
        "proxy_handler::construct" => {
            js::proxy_handler::construct(arg::<Object>(&a)?, arg::<Function>(&b)?)
                .map(|()| JsValue::UNDEFINED)
        }
        "proxy_handler::define_property" => {
            js::proxy_handler::define_property(arg::<Object>(&a)?, arg::<Function>(&b)?)
                .map(|()| JsValue::UNDEFINED)
        }
        "proxy_handler::delete_property" => {
            js::proxy_handler::delete_property(arg::<Object>(&a)?, arg::<Function>(&b)?)
                .map(|()| JsValue::UNDEFINED)
        }
        "proxy_handler::get" => js::proxy_handler::get(arg::<Object>(&a)?, arg::<Function>(&b)?)
            .map(|()| JsValue::UNDEFINED),
        "proxy_handler::get_own_property_descriptor" => {
            js::proxy_handler::get_own_property_descriptor(arg::<Object>(&a)?, arg::<Function>(&b)?)
                .map(|()| JsValue::UNDEFINED)
        }
        "proxy_handler::get_prototype_of" => {
            js::proxy_handler::get_prototype_of(arg::<Object>(&a)?, arg::<Function>(&b)?)
                .map(|()| JsValue::UNDEFINED)
        }
        "proxy_handler::has" => js::proxy_handler::has(arg::<Object>(&a)?, arg::<Function>(&b)?)
            .map(|()| JsValue::UNDEFINED),
        "proxy_handler::is_extensible" => {
            js::proxy_handler::is_extensible(arg::<Object>(&a)?, arg::<Function>(&b)?)
                .map(|()| JsValue::UNDEFINED)
        }
        "proxy_handler::new" => js::proxy_handler::new().map(Into::into),
        "proxy_handler::own_keys" => {
            js::proxy_handler::own_keys(arg::<Object>(&a)?, arg::<Function>(&b)?)
                .map(|()| JsValue::UNDEFINED)
        }
        "proxy_handler::prevent_extensions" => {
            js::proxy_handler::prevent_extensions(arg::<Object>(&a)?, arg::<Function>(&b)?)
                .map(|()| JsValue::UNDEFINED)
        }
        "proxy_handler::set" => js::proxy_handler::set(arg::<Object>(&a)?, arg::<Function>(&b)?)
            .map(|()| JsValue::UNDEFINED),
        "proxy_handler::set_prototype_of" => {
            js::proxy_handler::set_prototype_of(arg::<Object>(&a)?, arg::<Function>(&b)?)
                .map(|()| JsValue::UNDEFINED)
        }
        "regexp::compile" => {
            js::regexp::compile(arg::<js_sys::RegExp>(&a)?, &b, c.as_string().as_deref())
        }
        "regexp::match_all" => {
            js::regexp::match_all(arg::<js_sys::RegExp>(&a)?, &b.as_string().ok_or("string")?)
        }
        "regexp::matches" => {
            js::regexp::matches(arg::<js_sys::RegExp>(&a)?, &b.as_string().ok_or("string")?)
        }
        "regexp::replace" => js::regexp::replace(
            arg::<js_sys::RegExp>(&a)?,
            &b.as_string().ok_or("string")?,
            &c,
        ),
        "regexp::search" => {
            js::regexp::search(arg::<js_sys::RegExp>(&a)?, &b.as_string().ok_or("string")?)
        }
        "regexp::species" => js::regexp::species(),
        "regexp::split" => js::regexp::split(
            arg::<js_sys::RegExp>(&a)?,
            &b.as_string().ok_or("string")?,
            c.as_f64().map(|v| v as u32),
        ),
        "segments::iterator" => js::segments::iterator(&a),
        "set::iterator" => js::set::iterator(arg::<js_sys::Set>(&a)?),
        "set::species" => js::set::species(),
        "shared_array_buffer::species" => js::shared_array_buffer::species(),
        "string::anchor" => {
            js::string::anchor(arg::<JsString>(&a)?, &b.as_string().ok_or("string")?)
                .map(Into::into)
        }
        "string::big" => js::string::big(arg::<JsString>(&a)?).map(Into::into),
        "string::blink" => js::string::blink(arg::<JsString>(&a)?).map(Into::into),
        "string::bold" => js::string::bold(arg::<JsString>(&a)?).map(Into::into),
        "string::boxed" => js::string::boxed((!a.is_undefined()).then_some(&a)),
        "string::fixed" => js::string::fixed(arg::<JsString>(&a)?).map(Into::into),
        "string::fontcolor" => {
            js::string::fontcolor(arg::<JsString>(&a)?, &b.as_string().ok_or("string")?)
                .map(Into::into)
        }
        "string::fontsize" => {
            js::string::fontsize(arg::<JsString>(&a)?, &b.as_string().ok_or("string")?)
                .map(Into::into)
        }
        "string::italics" => js::string::italics(arg::<JsString>(&a)?).map(Into::into),
        "string::iterator" => js::string::iterator(arg::<JsString>(&a)?),
        "string::link" => {
            js::string::link(arg::<JsString>(&a)?, &b.as_string().ok_or("string")?).map(Into::into)
        }
        "string::small" => js::string::small(arg::<JsString>(&a)?).map(Into::into),
        "string::strike" => js::string::strike(arg::<JsString>(&a)?).map(Into::into),
        "string::sub" => js::string::sub(arg::<JsString>(&a)?).map(Into::into),
        "string::sup" => js::string::sup(arg::<JsString>(&a)?).map(Into::into),
        "suspend_error::construct" => js::suspend_error::construct(arg::<Array>(&a)?),
        "suspend_error::constructor" => js::suspend_error::constructor().map(Into::into),
        "symbol::create" => js::symbol::create(a.as_string().as_deref()),
        "symbol::match_all" => js::symbol::match_all(),
        "symbol::to_primitive" => {
            js::symbol::to_primitive(arg::<js_sys::Symbol>(&a)?, &b.as_string().ok_or("string")?)
        }
        "typed_array::bytes_per_element" => {
            js::typed_array::bytes_per_element(arg::<Function>(&a)?).map(Into::into)
        }
        "typed_array::constructor" => js::typed_array::constructor().map(Into::into),
        "typed_array::entries" => js::typed_array::entries(&a),
        "typed_array::every" => {
            js::typed_array::every(&a, arg::<Function>(&b)?, &c).map(Into::into)
        }
        "typed_array::filter" => js::typed_array::filter(&a, arg::<Function>(&b)?, &c),
        "typed_array::find" => js::typed_array::find(&a, arg::<Function>(&b)?, &c),
        "typed_array::find_index" => {
            js::typed_array::find_index(&a, arg::<Function>(&b)?, &c).map(Into::into)
        }
        "typed_array::from" => js::typed_array::from(arg::<Function>(&a)?, &b, c.dyn_ref(), &d),
        "typed_array::iterator" => js::typed_array::iterator(&a),
        "typed_array::join" => js::typed_array::join(&a, b.as_string().as_deref()).map(Into::into),
        "typed_array::keys" => js::typed_array::keys(&a),
        "typed_array::last_index_of" => {
            js::typed_array::last_index_of(&a, &b, c.as_f64().map(|v| v as i32)).map(Into::into)
        }
        "typed_array::map" => js::typed_array::map(&a, arg::<Function>(&b)?, &c),
        "typed_array::name" => js::typed_array::name(arg::<Function>(&a)?).map(Into::into),
        "typed_array::of" => js::typed_array::of(arg::<Function>(&a)?, arg::<Array>(&b)?),
        "typed_array::reduce" => {
            js::typed_array::reduce(&a, arg::<Function>(&b)?, (!c.is_undefined()).then_some(&c))
        }
        "typed_array::reduce_right" => js::typed_array::reduce_right(
            &a,
            arg::<Function>(&b)?,
            (!c.is_undefined()).then_some(&c),
        ),
        "typed_array::reverse" => js::typed_array::reverse(&a),
        "typed_array::some" => js::typed_array::some(&a, arg::<Function>(&b)?, &c).map(Into::into),
        "typed_array::sort" => js::typed_array::sort(&a, b.dyn_ref()),
        "typed_array::species" => js::typed_array::species(),
        "typed_array::to_locale_string" => {
            js::typed_array::to_locale_string(&a, &b, &c).map(Into::into)
        }
        "typed_array::to_string" => js::typed_array::to_string(&a).map(Into::into),
        "typed_array::values" => js::typed_array::values(&a),
        _ => Err(format!("unexpected binding {name}").into()),
    }
}
