use super::*;
#[test]
fn callable_surface_has_real_signatures() {
    let catalog = Catalog::installed();
    let r = catalog.search(Search::new("Button", None)).unwrap();
    let rows = r["results"].as_array().unwrap();
    assert!(rows.iter().any(|e| e["name"] == "Button"));
    assert!(rows.iter().any(|e| e["name"] == "button"
        && e["signature"] == "fn button<Kind>(face: impl IntoFace<Kind>) -> Button"));
}

#[test]
fn mobile_sheet_and_keyboard_options_are_discoverable() {
    let catalog = Catalog::installed();
    for name in ["Overlay::keyboard_overlay", "Placement::floating_grabber"] {
        let found = catalog.search(Search::new(name, None)).unwrap();
        assert!(
            found["results"]
                .as_array()
                .unwrap()
                .iter()
                .any(|row| row["name"] == name)
        );
    }
}

#[test]
fn device_models_and_native_services_are_discoverable_on_supported_targets() {
    let catalog = Catalog::installed();
    let has = |target, name: &str| {
        let result = catalog
            .search(Search {
                scope: Scope::Common,
                ..Search::new(name, Some(target))
            })
            .unwrap();
        result["results"]
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row["name"] == name)
    };
    for platform in TARGETS {
        for name in [
            "dev::local_server",
            "device::today",
            "device::platform",
            "device::Date::weekday",
            "device::clipboard::copy",
            "transient_state",
            "task_queue",
            "TaskQueue::push",
            "toolbar_button",
            "toolbar_action",
            "back_button",
            "bar_material",
        ] {
            assert!(has(platform, name), "{platform} {name}");
        }
        for name in [
            "Service::run",
            "Callback::forward",
            "Callback::listen",
            "device::data_dir",
            "device::SecretStore::database_key",
            "device::SecretStore::with_legacy_android_key",
            "device::AndroidWrappedKey",
        ] {
            assert_eq!(has(platform, name), platform != "web", "{platform} {name}");
        }
    }
}

#[test]
fn filters_platform_variants_and_reports_native_factories() {
    let c = Catalog::installed();
    for target in TARGETS {
        let common = |query: &str| {
            c.search(Search {
                scope: Scope::Common,
                ..Search::new(query, Some(target))
            })
            .unwrap()
        };
        let b = common("button");
        let row = &b["results"][0];
        assert_eq!(row["name"], "button");
        let native = &row["native"];
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(native["source"].as_str().unwrap());
        let source = std::fs::read_to_string(path).unwrap();
        assert_eq!(
            source
                .lines()
                .nth(native["line"].as_u64().unwrap() as usize - 1)
                .unwrap()
                .trim(),
            native["factory"].as_str().unwrap()
        );
        let compute = common("compute");
        let matches: Vec<_> = compute["results"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|r| r["name"] == "compute")
            .collect();
        assert_eq!(matches.len(), 1);
        assert_eq!(
            matches[0]["source"]
                .as_str()
                .unwrap()
                .ends_with("browser.rs"),
            target == "web"
        );
        assert_eq!(
            common("install_runtime")["total"],
            u64::from(target != "web")
        );
    }
    for query in [
        "dev::state",
        "GridItems::columns",
        "TabScaffold::fixed_header",
        "TabScaffold::haptics",
        "Haptic::play",
        "Items::key",
        "PressChange",
        "ScopeId",
        "col!",
        "component",
        "switch_view",
        "ViewId",
        "ScrollSpec",
        "SheetHeight",
        "DrawerMode",
        "Drawer::on_open_change",
        "Edit",
    ] {
        assert_eq!(
            c.search(Search::new(query, None)).unwrap()["results"][0]["name"],
            query
        );
    }
}

#[test]
fn bounds_and_page_order() {
    let c = Catalog::installed();
    let base = Search::new("a", None);
    for s in [
        Search::new("..", None),
        Search::new("x\n", None),
        Search::new("text", Some("linux")),
        Search { limit: 0, ..base },
        Search { limit: 51, ..base },
        Search {
            offset: 5001,
            ..base
        },
        Search {
            simulator: true,
            ..base
        },
        Search {
            scope: Scope::Native,
            ..base
        },
    ] {
        assert!(c.search(s).is_err());
    }
    let r = c.search(base).unwrap();
    let p = c
        .search(Search {
            limit: 4,
            offset: 4,
            ..base
        })
        .unwrap();
    assert_eq!(r["total"], p["total"]);
    assert_eq!(p["next"], 8);
    assert_eq!(
        &r["results"].as_array().unwrap()[4..8],
        p["results"].as_array().unwrap()
    );
}

#[test]
fn checks_on_disk_table_boundaries() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir
        .path()
        .join("platforms/windows/rnkit-windows-sdk/api.tsv");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let c = Catalog::at(dir.path().into());
    let s = Search::new("한글", Some("windows"));
    assert!(c.search(s).is_err());
    std::fs::write(&path, "broken\n").unwrap();
    assert!(c.search(s).is_err());
    std::fs::write(&path,"type\tkind\tkey\trust\tfeatures\tdeprecated\r\nTest.한글\ttype\tclass\tcrate::Test::Label\tTest\t\r\n").unwrap();
    let first = c.search(s).unwrap();
    assert_eq!(first["total"], 1);
    assert_eq!(first["results"][0]["line"], 2);
    #[cfg(unix)]
    {
        let outside = tempfile::NamedTempFile::new().unwrap();
        std::fs::remove_file(&path).unwrap();
        std::os::unix::fs::symlink(outside.path(), path).unwrap();
        assert!(c.search(s).is_err());
    }
}

#[test]
#[ignore = "requires the complete RNKit SDK inventory"]
fn native_api_search() {
    let c = Catalog::installed();
    let native = |target, query, simulator| {
        c.search(Search {
            scope: Scope::Native,
            simulator,
            ..Search::new(query, Some(target))
        })
        .unwrap()
    };
    for (target, query, format, rust) in [
        (
            "ios",
            "PKDrawing.init(data:)",
            "swift",
            "PencilKit::PKDrawing::new_data",
        ),
        (
            "ios",
            "rnkit_swift_sdk::PencilKit::PKDrawing::new_data",
            "swift",
            "PencilKit::PKDrawing::new_data",
        ),
        ("ios", "UIButton.buttonWithType:", "apple", "buttonWithType"),
        ("macos", "NSButton", "apple", "objc2_app_kit::NSButton"),
        (
            "android",
            "android.widget.Button",
            "android",
            "crate::android::widget::Button",
        ),
        (
            "android",
            "rnkit_android_libraries::com::google::android::material::button::MaterialButton::set_checked",
            "android-libraries",
            "set_checked",
        ),
        ("windows", "Button.Flyout", "winui", "Flyout"),
        ("web", "Reflect.get", "javascript", "get"),
        (
            "web",
            "WebTransport::new_with_options",
            "web-overload",
            "web_sys::WebTransport::new_with_options",
        ),
    ] {
        let r = native(target, query, false);
        let entry = &r["results"][0];
        assert_eq!(entry["layer"], format, "{query}");
        assert_eq!(entry["rust"], rust, "{query}");
        let line = entry["line"].as_u64().unwrap() as usize;
        let table = std::fs::read_to_string(
            c.root
                .as_deref()
                .unwrap()
                .join(entry["source"].as_str().unwrap()),
        )
        .unwrap();
        assert!(table.lines().nth(line - 1).unwrap().contains(rust));
        assert_eq!(entry["runtime"], "unverified");
    }
    let field = native("ios", "UITextFld", true);
    assert_eq!(field["total"], 0);
    assert_eq!(field["suggestions"][0]["name"], "UIKit.UITextField");
    let title = native("ios", "UIButton.setTtile", false);
    assert_eq!(
        title["suggestions"][0]["name"],
        "UIKit.UIButton.setTitle:forState:"
    );
    let typo = "rnkit_swift_sdk::AVSystemRouting::AVSystemRouteEevnt";
    let query = "AVSystemRouting.AVSystemRouteEvent";
    assert_eq!(native("ios", typo, false)["suggestions"][0]["name"], query);
    let sim = native("ios", typo, true);
    assert!(!sim.to_string().contains(query));
    let matches = |sim| {
        native("ios", query, sim)["results"]
            .as_array()
            .unwrap()
            .iter()
            .any(|e| e["layer"] == "swift" && e["name"] == query)
    };
    assert!(matches(false));
    assert!(!matches(true));
    let u = native(
        "windows",
        "Microsoft.Foundation.WindowsAppSDKContract",
        false,
    );
    assert_eq!(u["results"][0]["status"], "unbound");
    assert!(u["results"][0]["reason"].is_string());
}

#[test]
fn packed_index_matches_the_public_surface() {
    let snapshot = include_str!("../api.json").trim_end();
    assert_eq!(
        snapshot.len(),
        COMMON.len(),
        "refresh tools/rnkit-api/api.json"
    );
    assert!(snapshot == COMMON, "refresh tools/rnkit-api/api.json");
}

#[test]
fn relocated_sdk_checks_its_marker_and_facade() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let bin = root.join("bin/rnkit");
    let stamp = root.join("rnkit-sdk.json");
    std::fs::create_dir_all(root.join("crates/rust-native-kit")).unwrap();
    std::fs::write(
        &stamp,
        json!({"schema": 1, "version": env!("CARGO_PKG_VERSION")}).to_string(),
    )
    .unwrap();
    assert!(installed_sdk(&bin).is_none());
    std::fs::write(root.join("crates/rust-native-kit/Cargo.toml"), "").unwrap();
    assert_eq!(installed_sdk(&bin).unwrap(), root);
    std::fs::write(&stamp, r#"{"schema":1,"version":"mismatch"}"#).unwrap();
    assert!(installed_sdk(&bin).is_none());
}

#[test]
fn matches_across_chunks_include_the_right_source_line() {
    use std::fmt::Write;
    let root = tempfile::tempdir().unwrap();
    let path = root
        .path()
        .join("platforms/windows/rnkit-windows-sdk/api.tsv");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let mut body = "type\tkind\tkey\trust\tfeatures\tdeprecated\n".to_string();
    for i in 1..=10023 {
        writeln!(
            body,
            "앱.Widget{i}\ttype\tclass\tcrate::SDK::Widget{i}\tTest\t"
        )
        .unwrap();
    }
    // Longer than the read buffer, with the final line lacking a newline.
    writeln!(
        body,
        "앱.가나다\ttype\tclass\tcrate::SDK::March\t{}\t",
        "a".repeat(300_000)
    )
    .unwrap();
    body.push_str("앱.WidgetEnd\ttype\tclass\tcrate::SDK::WidgetEnd\tTest\t");
    std::fs::write(&path, body).unwrap();
    let catalog = Catalog::at(root.path().into());
    for (term, line) in [
        ("Widget1", 2),
        ("Widget9003", 9004),
        ("가나다", 10025),
        ("WidgetEnd", 10026),
    ] {
        let response = catalog
            .search(Search {
                scope: Scope::Native,
                ..Search::new(term, Some("windows"))
            })
            .unwrap();
        assert_eq!(response["results"][0]["line"], line, "{term}");
    }
    assert!(catalog.common.get().is_none());
}

#[test]
fn spelling_suggestions_are_bounded_and_do_not_count_as_declarations() {
    let catalog = Catalog::installed();
    for (query, expected) in [
        ("butotn", "button"),
        ("Butotn", "Button"),
        ("Button.on_perss", "Button::on_press"),
        ("rust_native::Button::on_perss()", "Button::on_press"),
        ("TextField.set_vlaue", "TextField::value"),
    ] {
        let response = catalog
            .search(Search {
                limit: 1,
                ..Search::new(query, None)
            })
            .unwrap();
        assert_eq!(response["results"], json!([]));
        assert_eq!(response["total"], 0);
        assert_eq!(response["suggestions"].as_array().unwrap().len(), 1);
        let hint = &response["suggestions"][0];
        assert_eq!(hint["name"], expected, "{query}");
        assert_eq!(hint["status"], "public");
        assert!(hint["source"].is_string() && hint["line"].is_number());
    }
    for (query, offset) in [
        ("Page.on_perss", 0),
        ("butotn", 5),
        ("Button", 0),
        ("noSuchThingxyz", 0),
        ("한글", 0),
    ] {
        let r = catalog
            .search(Search {
                offset,
                ..Search::new(query, None)
            })
            .unwrap();
        assert!(r.get("suggestions").is_none(), "{query}");
    }
}

#[test]
fn native_hints_are_mapped_only_and_use_real_source_lines() {
    let root = tempfile::tempdir().unwrap();
    let path = root
        .path()
        .join("platforms/windows/rnkit-windows-sdk/api.tsv");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, "type\tkind\tkey\trust\tfeatures\tdeprecated\nExample.Widget\ttype\tclass\tcrate::Widget\tTest\t\nExample.Widget\tmethod\tsetTitle\tcrate::Widget::set_title\tTest\t\nExample.Widget\tmethod\tsetTime\t- unsupported\tTest\t\n").unwrap();
    let c = Catalog::at(root.path().into());
    let r = c
        .search(Search {
            scope: Scope::Native,
            ..Search::new("Widget.setTile", Some("windows"))
        })
        .unwrap();
    assert_eq!(r["total"], 0);
    let hints = r["suggestions"].as_array().unwrap();
    assert_eq!(hints.len(), 1);
    assert_eq!(hints[0]["name"], "Example.Widget.setTitle");
    assert_eq!(hints[0]["line"], 3);
    assert_eq!(hints[0]["runtime"], "unverified");
    assert!(c.common.get().is_none());
}

#[test]
fn summary_counts_searchable_records_by_layer_and_uses_the_simulator_overlay() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let apple = root.join("platforms/apple");
    std::fs::create_dir_all(apple.join("rnkit-swift-sdk")).unwrap();
    std::fs::write(
        apple.join("api-ios.tsv"),
        concat!(
            "type\tkind\tkey\trust\tfeatures\tintroduced\tdeprecated\n",
            "ios\tplatform\t1\tobjc2\t\t\t\n",
            "Kit\tframework\t\t- no headers\t\t\t\n",
            "Kit\ttype\tItem\tKit::Item\t\t\t\n",
            "Item\tmethod\tshow\t- missing\t\t\t\n"
        ),
    )
    .unwrap();
    let header = concat!(
        "module\tkind\tkey\trust\tpath\tdeclaration\tintroduced\tdeprecated\torigin\tparameters\tresult\n",
        "ios\tplatform\t1\tswift\t\t\t\t\t\t\t\n"
    );
    let swift = apple.join("rnkit-swift-sdk/api-ios.tsv");
    std::fs::write(swift,format!("{header}Kit\tswift.func\tA\ta\tshow\t\t\t\t\t\t\nKit\tswift.class\tB\tB\tB\t\t\t\t\t\t\n")).unwrap();
    let delta = apple.join("rnkit-swift-sdk/simulator.tsv");
    std::fs::write(&delta,format!("{header}Kit\tswift.func\tA\t- absent in simulator\tshow\t\t\t\t\t\t\nKit\tswift.class\tB\t- no bridge\tB\t\t\t\t\t\t\n")).unwrap();
    let c = Catalog::at(root.into());
    let device = c.summary(Some("ios"), false).unwrap();
    let sim = c.summary(Some("ios"), true).unwrap();
    assert_eq!(device["runtime"], "unverified");
    assert_eq!(device["layers"][0], sim["layers"][0]);
    let first = &sim["layers"][0];
    assert_eq!(
        first["rows"],
        json!({"total":2,"mapped":1,"review":0,"unbound":1})
    );
    assert_eq!(first["calls"], first["byKind"]["method"]);
    let reason = &first["unboundReasons"][0];
    assert_eq!(reason["reason"], "missing");
    assert_eq!(reason["line"], 5);
    assert_eq!(reason["rows"], 1);
    assert_eq!(reason["calls"], 1);
    assert_eq!(device["layers"][1]["rows"]["mapped"], 2);
    let second = &sim["layers"][1];
    assert_eq!(second["rows"]["total"], 1);
    assert_eq!(second["rows"]["unbound"], 1);
    assert_eq!(second["calls"]["total"], 0);
    assert_eq!(second["sources"].as_array().unwrap().len(), 2);
    assert!(c.summary(None, true).is_err());
    assert!(c.summary(Some("unknown"), false).is_err());
    assert!(c.summary(None, false).is_err());
    std::fs::write(&delta, header.replace("\t1\t", "\t2\t")).unwrap();
    assert!(c.summary(Some("ios"), true).is_err());
}

#[test]
fn summary_distinguishes_reviewed_shapes_from_unbound_web_overloads() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let web = root.join("platforms/web");
    std::fs::create_dir_all(&web).unwrap();
    for name in ["api.tsv", "api-js.tsv"] {
        std::fs::write(
            web.join(name),
            "type\tkind\tkey\trust\tfeatures\tspec\tchrome\tfirefox\tsafari\tdeprecated\n",
        )
        .unwrap();
    }
    let file = web.join("api.overloads.tsv");
    let mut text = String::from(
        "type\tkind\tkey\tidl\targuments\tevidence\trust\timport signature\tfeatures\tcfg\tsource\n",
    );
    for (key, evidence, path) in [
        ("A", "input types", "Web::a"),
        ("B", "arity", "Web::b"),
        ("C", "no import", ""),
    ] {
        text.push_str(&format!(
            "Test\tmethod\t{key}\t()\t0\t{evidence}\t{path}\t\t\t\t\n"
        ));
    }
    std::fs::write(&file, &text).unwrap();
    let c = Catalog::at(root.into());
    let report = c.summary(Some("web"), false).unwrap();
    let layer = &report["layers"][2];
    assert_eq!(
        layer["calls"],
        json!({"total":3,"mapped":1,"review":1,"unbound":1})
    );
    assert_eq!(layer["calls"], layer["rows"]);
    assert_eq!(layer["unboundReasons"][0]["reason"], "no import");
    let results = c
        .search(Search {
            scope: Scope::Native,
            ..Search::new("Test", Some("web"))
        })
        .unwrap();
    for key in ["review", "mapped", "unbound"] {
        assert_eq!(
            results["results"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|row| row["status"] == key)
                .count(),
            1
        );
    }
    std::fs::write(&file, text + "truncated").unwrap();
    assert!(c.summary(Some("web"), false).is_err());
}

#[test]
fn network_apis_have_target_aware_signatures_features_and_examples() {
    let catalog = Catalog::installed();
    for target in TARGETS {
        for (name, feature, output) in [
            ("ApiRequest::json", "http", "Result<T, ApiError>"),
            ("QueryCache::query", "query", "Query<K, V, E>"),
            (
                "Socket::connect",
                "websocket",
                "Result<SocketConnection, SocketError>",
            ),
            (
                "SocketConnection::frames",
                "websocket",
                "Result<SocketMessage, SocketError>",
            ),
            ("GrpcClient::new", "grpc", "Result<Self, GrpcError>"),
            ("network_events", "network", "NetworkPage"),
        ] {
            let result = catalog
                .search(Search {
                    scope: Scope::Common,
                    ..Search::new(name, Some(target))
                })
                .unwrap();
            let row = &result["results"][0];
            assert_eq!(row["name"], name, "{target}");
            assert!(row["signature"].as_str().unwrap().contains(output), "{row}");
            assert_eq!(row["features"], json!([feature]));
            assert!(row["usage"].is_string() && row["guide"].is_string());
            assert_eq!(
                row["conditions"].to_string().contains("rnkit_vm_guest"),
                matches!(feature, "http" | "websocket" | "grpc")
            );
        }
        let channel = catalog
            .search(Search {
                scope: Scope::Common,
                ..Search::new("GrpcClient::channel", Some(target))
            })
            .unwrap();
        assert_eq!(
            channel["results"]
                .as_array()
                .unwrap()
                .iter()
                .any(|r| r["name"] == "GrpcClient::channel"),
            target != "web"
        );
    }
}
