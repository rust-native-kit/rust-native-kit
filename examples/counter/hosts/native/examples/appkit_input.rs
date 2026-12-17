//! Exercise AppKit's real field editor on the main thread of a graphical login.
#[cfg(target_os = "macos")]
fn main() {
    use objc2::{Message, rc::autoreleasepool};
    use objc2_app_kit::{
        NSApplication, NSApplicationActivationPolicy, NSBitmapImageFileType, NSButton,
        NSControlTextEditingDelegate, NSStackView, NSTextField, NSTextInputClient, NSTextView,
    };
    use objc2_foundation::{MainThreadMarker, NSDictionary, NSRange, ns_string};
    use rust_native::{
        Host,
        macos::{AppKit, perform_click},
    };
    autoreleasepool(|_| {
        let app = NSApplication::sharedApplication(MainThreadMarker::new().unwrap());
        app.setActivationPolicy(NSApplicationActivationPolicy::Regular);
        app.finishLaunching();
        let host = Host::new(|events| AppKit::new("Rust Native Kit · Input", events));
        host.mount(counter::fields());
        let window = host.with_runtime(|ui| {
            ui.renderer().show();
            ui.renderer().window().retain()
        });
        if std::env::var_os("RNKIT_LIGHT").is_some() {
            use objc2_app_kit::{NSAppearance, NSAppearanceCustomization, NSAppearanceNameAqua};
            // SAFETY: AppKit exports this named constant on all supported systems.
            let aqua = NSAppearance::appearanceNamed(unsafe { NSAppearanceNameAqua }).unwrap();
            window.setAppearance(Some(&aqua));
        }
        let content = window.contentView().unwrap();
        content.layoutSubtreeIfNeeded();
        window.displayIfNeeded();
        let stack = content
            .subviews()
            .objectAtIndex(0)
            .downcast::<NSStackView>()
            .unwrap();
        let fields = stack.arrangedSubviews();
        let field = |i| fields.objectAtIndex(i).downcast::<NSTextField>().unwrap();
        let (draft, label, code, number) = (field(0), field(1), field(2), field(3));
        let actions = fields
            .objectAtIndex(4)
            .downcast::<NSStackView>()
            .unwrap()
            .arrangedSubviews();
        let plus = actions.objectAtIndex(0).downcast::<NSButton>().unwrap();
        let clear = actions.objectAtIndex(2).downcast::<NSButton>().unwrap();
        println!("AppKit {:?} {:?}", draft.frame(), code.frame());
        for frame in [draft.frame(), code.frame()] {
            assert!((frame.size.width - 220.).abs() <= 1. && (frame.size.height - 48.).abs() <= 1.);
        }
        let (first, second) = (draft.frame().origin, code.frame().origin);
        assert!((first.x - second.x).abs() <= 1. && (first.y - second.y - 94.).abs() <= 2.);
        if let Some(path) = std::env::var_os("RNKIT_CAPTURE") {
            window.makeFirstResponder(None);
            let rect = content.bounds();
            let rep = content.bitmapImageRepForCachingDisplayInRect(rect).unwrap();
            content.cacheDisplayInRect_toBitmapImageRep(rect, &rep);
            // SAFETY: PNG supports the default options represented by an empty dictionary.
            let bytes = unsafe {
                rep.representationUsingType_properties(
                    NSBitmapImageFileType::PNG,
                    &NSDictionary::new(),
                )
            }
            .unwrap();
            std::fs::write(path, bytes.to_vec()).unwrap();
        }
        assert!(window.makeFirstResponder(Some(&draft)));
        let editor = draft
            .currentEditor()
            .unwrap()
            .downcast::<NSTextView>()
            .unwrap();
        let submit = || {
            let delegate = draft.delegate().expect("field delegate");
            // SAFETY: The live field and its own editor are on the main thread.
            unsafe {
                delegate.control_textView_doCommandBySelector(
                    &draft,
                    &editor,
                    objc2::sel!(insertNewline:),
                )
            }
        };
        let current = NSRange::new(isize::MAX as usize, 0);
        for next in [ns_string!("ㅎ"), ns_string!("하"), ns_string!("한")] {
            // SAFETY: A valid NSString, caret after one UTF-16 unit, NSNotFound uses the marked range.
            unsafe {
                editor.setMarkedText_selectedRange_replacementRange(
                    next,
                    NSRange::new(1, 0),
                    current,
                )
            };
            assert!(editor.hasMarkedText());
            assert!(!submit());
            assert_eq!(label.stringValue().to_string(), "");
        }
        for _ in 0..100 {
            perform_click(&plus);
        }
        assert_eq!(
            actions
                .objectAtIndex(1)
                .downcast::<NSTextField>()
                .unwrap()
                .stringValue()
                .to_string(),
            "100"
        );
        assert!(editor.hasMarkedText());
        assert_eq!(editor.string().to_string(), "한");
        assert_eq!(editor.selectedRange(), NSRange::new(1, 0));
        // SAFETY: The same valid input and replacement range as above.
        unsafe { editor.insertText_replacementRange(ns_string!("한"), current) };
        assert_eq!(label.stringValue().to_string(), "한");
        // SAFETY: Append one more syllable to the live marked range.
        unsafe {
            editor.setMarkedText_selectedRange_replacementRange(
                ns_string!("글"),
                NSRange::new(1, 0),
                current,
            )
        };
        editor.unmarkText();
        assert_eq!(label.stringValue().to_string(), "한글");
        assert!(submit());
        let count = actions.objectAtIndex(1).downcast::<NSTextField>().unwrap();
        assert_eq!(count.stringValue().to_string(), "101");
        assert!(window.makeFirstResponder(Some(&code)));
        assert_eq!(count.stringValue().to_string(), "101");
        let editor = code
            .currentEditor()
            .unwrap()
            .downcast::<NSTextView>()
            .unwrap();
        // SAFETY: Both arguments are NSStrings inserted into the current native selection.
        unsafe {
            editor.insertText_replacementRange(ns_string!("123"), current);
            editor.setSelectedRange(NSRange::new(1, 0));
            editor.insertText_replacementRange(ns_string!("가🙂"), current);
        }
        assert_eq!(number.stringValue().to_string(), "123");
        assert_eq!(editor.string().to_string(), "123");
        assert_eq!(editor.selectedRange(), NSRange::new(1, 0));
        perform_click(&clear);
        assert_eq!(editor.string().to_string(), "");
        window.close();
        assert!(host.is_closed());
        assert!(draft.delegate().is_none());
        println!("AppKit input passed");
    });
}

#[cfg(not(target_os = "macos"))]
fn main() {}
