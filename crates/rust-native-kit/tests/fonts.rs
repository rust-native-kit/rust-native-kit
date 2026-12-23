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
    let lined = |text: Text| {
        let (_, tree) = Connections::default().open(text);
        let font = tree.iter().find_map(|op| match op {
            Command::Font(_, font) => Some((font.lines(), font.wire())),
            _ => None,
        });
        font.unwrap()
    };
    let wire = |lines| format!("\u{1f}0\u{1f}0\u{1f}{lines}");
    assert_eq!(lined(text("under").underline()), (1, wire(1)));
    assert_eq!(lined(text("gone").strikethrough()), (2, wire(2)));
    assert_eq!(
        lined(text("both").underline().strikethrough()),
        (3, wire(3))
    );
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

#[test]
fn a_status_bar_asks_the_device_for_its_letters() {
    use rnkit_platform::device::{Request, Response, install};
    use std::cell::RefCell;
    thread_local! { static ASKED: RefCell<Vec<Request>> = const { RefCell::new(Vec::new()) }; }
    install(|request, reply| {
        ASKED.with_borrow_mut(|all| all.push(request));
        reply(Response::Done);
    });
    StatusBar::new().light().apply();
    StatusBar::new().dark().hidden().apply();
    StatusBar::new().apply();
    assert_eq!(
        ASKED.take(),
        [
            Request::StatusBar {
                light: Some(true),
                hidden: false
            },
            Request::StatusBar {
                light: Some(false),
                hidden: true
            },
            Request::StatusBar {
                light: None,
                hidden: false
            },
        ]
    );
}

#[test]
fn font_and_weight_target_the_native_editor_inside_its_surface() {
    use rust_native::Kind;
    for editor in [text_field(), text_area()] {
        let ports = Connections::default();
        let (_, tree) = ports.open(
            editor
                .font("Pretendard")
                .font_size(15)
                .font_weight(FontWeight::Bold)
                .padding(12)
                .background(Color::WHITE),
        );
        let field = tree
            .iter()
            .find(|op| {
                matches!(
                    op,
                    Command::Create(_, _, Kind::TextField(_) | Kind::TextArea(_), _)
                )
            })
            .unwrap()
            .id();
        let style = tree
            .iter()
            .position(|op| {
                matches!(
                    op, Command::Typography(id, face)
                        if *id == field && face.size == 15 && face.weight == FontWeight::Bold
                )
            })
            .unwrap();
        let family = tree
            .iter()
            .position(|op| {
                matches!(
                    op, Command::Font(id, font)
                        if *id == field && font.family.as_deref() == Some("Pretendard")
                )
            })
            .unwrap();
        assert!(style < family);
    }
}
