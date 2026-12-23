//! A system whose fonts and codecs this package does not know yet. Letters are
//! about as wide as in most fonts, so that a layout can be tested.
use crate::{Face, Letters, Outline};

pub(crate) fn positions(face: &Face, text: &str) -> Vec<f64> {
    let mut at = 0.;
    let mut all = vec![0.];
    for letter in text.chars() {
        at += if letter.is_ascii() { 0.54 } else { 0.92 } + f64::from(face.bold) * 0.02;
        all.extend(std::iter::repeat_n(at, letter.len_utf16()));
    }
    all
}
pub(crate) fn bounds(face: &Face, text: &str) -> [f64; 4] {
    if text.trim().is_empty() {
        return [0.; 4];
    }
    [0., -0.8, face.width(text), 0.2]
}
pub(crate) fn draw(_: &Face, _: &str, _: f32, _: Option<Outline>) -> Letters {
    Letters::default()
}
pub(crate) fn decode(_: &[u8], _: u32, _: u32) -> Option<Vec<u8>> {
    None
}
pub(crate) fn photo(_: &[u8], _: f64) -> Option<(u32, u32, Vec<u8>)> {
    None
}

#[test]
fn a_line_has_a_place_for_each_unit_and_its_end() {
    let face = Face::new("Any");
    assert_eq!(face.positions(""), [0.]);
    let places = face.positions("a가😀");
    assert_eq!(places.len(), 5);
    assert!(places.is_sorted());
    assert_eq!(face.width("a가😀"), places[4]);
    assert_eq!(face.bounds("  "), [0.; 4]);
}
