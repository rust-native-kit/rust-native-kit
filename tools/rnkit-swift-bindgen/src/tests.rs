use super::*;
use crate::index::symbol;

fn row(kind: &str, id: &str, path: &str, decl: &str, args: &str, result: &str) -> String {
    format!(
        "Kit\tswift.{kind}\ts:{id}\t- Swift declaration\t{path}\t{decl}\t14.0\t\tframework\t{args}\t{result}\n"
    )
}
fn table(os: &str, rows: &[String]) -> String {
    format!(
        "{HEADER}\n{os}\tplatform\t27.2\tswift\t\t\t\t\t\t\t\n{}",
        rows.concat()
    )
}
fn kit() -> BTreeSet<String> {
    BTreeSet::from(["Kit".to_owned()])
}
fn pen() -> String {
    row("struct", "pen", "Pen", "struct Pen", "", "")
}
fn heading() -> String {
    row(
        "property",
        "width",
        "Pen.width",
        "var width: CGFloat { get set }",
        "",
        "",
    )
}
fn generate_rows(rows: &[String]) -> Report {
    scan(&table("ios", rows), "ios", &kit(), &Exceptions::new()).unwrap()
}

#[test]
fn scanner_and_build_agree_and_input_order_does_not_change_overload_names() {
    let first = row(
        "init",
        "first",
        "Pen.init(_:)",
        "init(_ v: String) throws",
        "String",
        "",
    );
    let second = row(
        "init",
        "second",
        "Pen.init(_:)",
        "init?(_ v: Data)",
        "Data",
        "",
    );
    let a = generate_rows(&[pen(), first.clone(), second.clone()]);
    let b = generate_rows(&[second, first, pen()]);
    assert_eq!(a.inventory, b.inventory);
    let c = build(&a.inventory, "ios", &kit(), &Exceptions::new()).unwrap();
    assert_eq!(c.inventory, a.inventory);
    let module = &c.modules["Kit"];
    assert_eq!(module.rust, a.modules["Kit"].rust);
    assert_eq!(module.swift, a.modules["Kit"].swift);
    assert_eq!(module.calls, 2);
    assert_eq!(module.rust.matches("pub unsafe fn new_").count(), 2);
    assert!(module.rust.contains("value: &[u8]"));
    assert!(module.rust.contains("Option<Pen>"));
    assert!(module.swift.contains("try Pen(p0)"));
    assert!(module.swift.contains("out.pointee.count = -1"));
    assert!(module.swift.contains("catch"));
    assert!(
        build(
            &a.inventory.replace("Kit::Pen::new_", "Kit::Pen::wrong_"),
            "ios",
            &kit(),
            &Exceptions::new()
        )
        .is_err()
    );
}

#[test]
fn sequences_results_and_errors_keep_ownership_separate() {
    let r = generate_rows(&[
        pen(),
        row("struct", "page", "Page", "struct Page", "", ""),
        row(
            "init",
            "init",
            "Page.init(pens:)",
            "init<S>(pens: S) where S : Sequence, S.Element == Pen",
            "S",
            "",
        ),
        row(
            "property",
            "pens",
            "Page.pens",
            "var pens: [Pen] { get set }",
            "",
            "",
        ),
        row(
            "method",
            "mix",
            "Page.mix(_:offset:)",
            "@MainActor mutating func mix(_ data: Data, offset: Int?) throws -> [UInt32]",
            "Data|Int?",
            "[UInt32]",
        ),
    ]);
    let code = &r.modules["Kit"];
    assert!(code.rust.contains("pens: &[Pen]"));
    assert!(code.rust.contains("set_pens(&mut self"));
    assert!(code.rust.contains("mix_offset(&mut self"));
    assert!(code.rust.contains("output.objects(Pen)"));
    assert!(code.rust.contains("values::<u32>"));
    assert!(code.swift.contains("input[0].objects(Pen.self)"));
    assert!(code.swift.contains("input[2].missing ? nil"));
    assert!(
        code.swift
            .contains("try receiver.value.\u{60}mix\u{60}(p0, offset: p1)")
    );
    assert!(code.swift.contains("@MainActor"));
}

#[test]
fn incompatible_shapes_cannot_be_implicitly_lowered() {
    let r = generate_rows(&[
        pen(),
        heading(),
        row(
            "method",
            "f",
            "Pen.apply(_:)",
            "func apply(_ f: () -> Int)",
            "() -> Int",
            "()",
        ),
        row(
            "method",
            "g",
            "Pen.end()",
            "func end() async throws -> Bool",
            "",
            "Bool",
        ),
        row(
            "method",
            "h",
            "Pen.write(_:)",
            "func write(_ v: inout Int)",
            "Int",
            "()",
        ),
        row(
            "method",
            "i",
            "Pen.eval()",
            "func eval() -> String??",
            "",
            "String??",
        ),
        row("struct", "j", "Container", "struct Container<T>", "", ""),
        row("enum", "k", "Container.Mode", "enum Mode", "", ""),
        row("enum.case", "l", "Container.Mode.on", "case on", "", ""),
        row(
            "method",
            "m",
            "Pen.init(thing:)",
            "func init(thing: Container.Mode)",
            "Container.Mode",
            "()",
        ),
        row(
            "method",
            "n",
            "Pen.x(_:);fatalError()",
            "func x(_ a: Int)",
            "Int",
            "()",
        ),
    ]);
    assert_eq!(r.modules["Kit"].calls, 2);
    assert!(!r.modules["Kit"].swift.contains("fatalError"));
    for label in [
        "callback",
        "async",
        "inout",
        "nested optional",
        "generic or external owner",
    ] {
        assert!(r.inventory.contains(&format!("- {label}\t")), "{label}");
    }
}
#[test]
fn setter_can_be_newer_than_getter_and_a_rule_can_omit_only_one() {
    let text = table("ios", &[pen(), heading()]);
    let setter = symbol("Kit", "s:width", "set");
    let rules = exceptions(&format!("ios\t{setter}\tsince=19.1"), "ios").unwrap();
    let report = scan(&text, "ios", &kit(), &rules).unwrap();
    let code = &report.modules["Kit"].swift;
    assert!(code.contains("#available(iOS 14.0, *)"));
    assert!(code.contains("#available(iOS 19.1, *)"));
    let rules = exceptions(&format!("ios\t{setter}\tcompiler literal required"), "ios").unwrap();
    let r = scan(&text, "ios", &kit(), &rules).unwrap();
    assert_eq!(r.modules["Kit"].calls, 1);
    assert!(!r.modules["Kit"].rust.contains("set_width"));
    assert!(
        exceptions(
            &format!("both\t{setter}\tmissing\nios\t{setter}\twhy"),
            "ios"
        )
        .is_err()
    );
    assert!(exceptions(&format!("both\t{setter}\tsince=13.2; invalid"), "ios").is_err());
}
#[test]
fn delta_reconstructs_add_remove_and_signature_change() {
    let phone = generate_rows(&[
        pen(),
        heading(),
        row("init", "device", "Pen.init()", "init()", "", ""),
    ]);
    let sim = scan(
        &table(
            "ios-sim",
            &[
                pen(),
                heading().replace("get set", "get"),
                row("property", "sim", "Pen.scale", "let scale: Double", "", ""),
            ],
        ),
        "ios-sim",
        &kit(),
        &Exceptions::new(),
    )
    .unwrap();
    let delta = simulator_delta(&phone.inventory, &sim.inventory).unwrap();
    assert!(delta.contains("- absent in simulator"));
    let restored = simulator_table(&phone.inventory, &delta, &kit()).unwrap();
    assert_eq!(restored, sim.inventory);
    let built = build(&restored, "ios-sim", &kit(), &Exceptions::new()).unwrap();
    assert_eq!(built.modules["Kit"].swift, sim.modules["Kit"].swift);
    assert!(simulator_table(&phone.inventory, &delta.replace("27.2", "26.2"), &kit()).is_err());
    assert!(
        simulator_table(
            &phone.inventory,
            &delta.replace("s:device", "s:lost"),
            &kit()
        )
        .is_err()
    );
}
#[test]
fn identity_and_feature_selection_are_strict() {
    let text = table("ios", &[pen(), heading()]);
    for bad in [
        text.replace("Kit\t", "Bad;Module\t"),
        text.replace("14.0", "1.0.1.2"),
        table("ios", &[pen(), pen()]),
    ] {
        assert!(
            scan(
                &bad,
                "ios",
                &BTreeSet::from(["all".into()]),
                &Exceptions::new()
            )
            .is_err()
        )
    }
    let report = scan(&text, "ios", &kit(), &Exceptions::new()).unwrap();
    let empty = Report::default();
    assert!(manifest(&empty, &report, &empty, &BTreeSet::from(["bad".into()])).is_err());
    assert!(
        manifest(&empty, &report, &empty, &kit())
            .unwrap()
            .contains("Kit = []")
    );
    assert!(
        build(
            &report.inventory,
            "ios",
            &BTreeSet::new(),
            &Exceptions::new()
        )
        .unwrap()
        .modules
        .is_empty()
    );
}

#[test]
fn attribute_scope_keys_and_never_have_no_runtime_receiver() {
    let rows = [
        row(
            "struct",
            "scope",
            "AttributeScopes.BookAttributes",
            "struct BookAttributes",
            "",
            "",
        ),
        row(
            "property",
            "key",
            "AttributeScopes.BookAttributes.title",
            "let title: Int",
            "",
            "",
        ),
        row(
            "enum",
            "unit",
            "AttributeScopes.BookAttributes.Unit",
            "enum Unit",
            "",
            "",
        ),
        row(
            "enum.case",
            "value",
            "AttributeScopes.BookAttributes.Unit.page",
            "case page",
            "",
            "",
        ),
        row("enum", "never", "Never", "enum Never", "", ""),
        row(
            "property",
            "id",
            "Never.id",
            "var id: Never { get }",
            "",
            "",
        ),
    ];
    let table = table("ios", &rows).replace("Kit\t", "Swift\t");
    let r = scan(
        &table,
        "ios",
        &BTreeSet::from(["Swift".to_string()]),
        &Exceptions::new(),
    )
    .unwrap();
    assert!(r.inventory.contains("- uninhabited type"));
    assert!(r.inventory.contains("- attribute scope key"));
    assert_eq!(r.modules["Swift"].calls, 1);
    assert!(r.modules["Swift"].rust.contains("pub unsafe fn page("));
}

#[test]
fn swift_value_receivers_and_exclusive_hasher_borrows() {
    let rows = [
        row("struct", "name", "String", "@frozen struct String", "", ""),
        row("init", "empty_string", "String.init()", "init()", "", ""),
        row(
            "property",
            "empty",
            "String.isEmpty",
            "var isEmpty: Bool { get }",
            "",
            "",
        ),
        row(
            "method",
            "hash",
            "String.hash(into:)",
            "func hash(into hasher: inout Hasher)",
            "Hasher",
            "()",
        ),
        row("struct", "hasher", "Hasher", "struct Hasher", "", ""),
        row("init", "new", "Hasher.init()", "init()", "", ""),
    ];
    let table = table("macos", &rows).replace("Kit\t", "Swift\t");
    let selected = BTreeSet::from(["Swift".into()]);
    let report = scan(&table, "macos", &selected, &Exceptions::new()).unwrap();
    let code = &report.modules["Swift"];
    assert_eq!(report.supported, 6);
    assert_eq!(code.calls, 6);
    assert!(
        code.rust
            .contains("pub unsafe fn new() -> ::core::result::Result<String,")
    );
    assert!(code.rust.contains("String(output.handle()?)"));
    assert!(code.rust.contains("pub unsafe fn from_rust(value: &str)"));
    assert!(code.rust.contains("pub unsafe fn to_rust(&self)"));
    assert!(code.rust.contains("pub use crate::SwiftHasher as Hasher;"));
    assert!(code.rust.contains("into: &mut crate::SwiftHasher"));
    assert!(
        code.swift
            .contains("let p0: RNKitBox<Swift.Hasher> = input[1].box(Swift.Hasher.self)")
    );
    assert!(code.swift.contains("into: &p0.value"));
    assert!(code.swift.contains("let value: String = receiver.value"));
    let built = build(&report.inventory, "macos", &selected, &Exceptions::new()).unwrap();
    assert_eq!(built.modules["Swift"].rust, code.rust);
}
