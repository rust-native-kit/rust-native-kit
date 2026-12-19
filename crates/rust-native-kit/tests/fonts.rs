use rust_native::{Command, Connections, prelude::*};

#[test]
fn a_text_names_its_family_line_height_and_letter_space() {
    let ports = Connections::default();
    let (_, tree) = ports.open(col! {
        text("Plain"),
        text("Styled").bold().font("Pretendard").line_height(28).letter_spacing(-0.5),
    });
    let fonts: Vec<_> = tree
        .iter()
        .filter_map(|op| match op {
            Command::Font(id, font) => Some((*id, font.clone())),
            _ => None,
        })
        .collect();
    assert_eq!(fonts.len(), 1, "a text without a face sends nothing");
    let (id, font) = &fonts[0];
    assert_eq!(font.family.as_deref(), Some("Pretendard"));
    assert_eq!((font.line_height, font.letter_spacing), (28, -50));
    assert_eq!(font.wire(), "Pretendard\u{1f}28\u{1f}-50");
    // The style comes first: a host takes the size and weight from it.
    let order: Vec<u8> = tree
        .iter()
        .filter(|op| op.id() == *id)
        .map(|op| op.opcode())
        .collect();
    let style = order.iter().position(|&code| code == 25).unwrap();
    let face = order.iter().position(|&code| code == 35).unwrap();
    assert!(style < face);
}
