//! Accessibility metadata. One optional slot per control, no extra
//! container and no subscription for a static label or identifier.
use crate::{Attributes, IntoText, NativeHook, Prop, SizeExt};
use rnkit_core::{Accessibility, Hook};

#[derive(Default)]
#[doc(hidden)]
pub struct Semantics {
    label: Option<Prop<String>>,
    hint: Option<Prop<String>>,
    identifier: Option<String>,
    heading: u8,
}
impl Semantics {
    #[doc(hidden)]
    pub fn finish(self) -> Option<NativeHook> {
        let dynamic = matches!(self.label, Some(Prop::Dynamic(_)))
            || matches!(self.hint, Some(Prop::Dynamic(_)));
        if !dynamic {
            let fixed = |prop| match prop {
                Some(Prop::Fixed(s)) => Some(s),
                _ => None,
            };
            let attributes = Accessibility {
                label: fixed(self.label),
                hint: fixed(self.hint),
                identifier: self.identifier,
                heading: self.heading,
            };
            return (attributes.flags() != 0).then(|| NativeHook::Once(Hook::new(attributes)));
        }
        fn read(prop: &Option<Prop<String>>) -> Option<String> {
            prop.as_ref().map(|p| match p {
                Prop::Fixed(s) => s.clone(),
                Prop::Dynamic(f) => f(),
            })
        }
        Some(NativeHook::bound(
            move || Accessibility {
                label: read(&self.label),
                hint: read(&self.hint),
                identifier: self.identifier.clone(),
                heading: self.heading,
            },
            Hook::from_shared,
        ))
    }
}
impl Attributes {
    fn semantics(&mut self) -> &mut Semantics {
        if !matches!(self.native.first(), Some(NativeHook::Accessibility(_))) {
            // Other modifiers may already have inserted a hook at the front.
            if let Some(i) = self
                .native
                .iter()
                .position(|h| matches!(h, NativeHook::Accessibility(_)))
            {
                self.native[..=i].rotate_right(1);
            } else {
                self.native
                    .insert(0, NativeHook::Accessibility(Box::default()));
            }
        }
        let NativeHook::Accessibility(props) = &mut self.native[0] else {
            unreachable!()
        };
        props
    }
    /// A pressable and a value control already use their text binding for
    /// speech. Override it at the source so later title changes cannot win.
    #[doc(hidden)]
    pub fn accessible_title(&mut self, fallback: Prop<String>) -> Prop<String> {
        self.native
            .iter_mut()
            .find_map(|hook| match hook {
                NativeHook::Accessibility(props) => props.label.take(),
                _ => None,
            })
            .unwrap_or(fallback)
    }
    #[doc(hidden)]
    pub fn name(&mut self, label: Prop<String>) {
        self.semantics().label = Some(label);
    }
    #[doc(hidden)]
    pub fn heading(&mut self, level: u8) {
        assert!(
            (1..=6).contains(&level),
            "heading level must be 1 through 6"
        );
        self.semantics().heading = level;
    }
}

/// Describe a control to assistive technology without replacing the visible
/// string or installing another press handler.
pub trait AccessibilityExt: SizeExt {
    /// A short, localized name. Keep visible words in the name for voice input.
    fn accessibility_label(mut self, name: impl IntoText) -> Self {
        self.attributes().semantics().label = Some(name.into_text());
        self
    }
    /// Describe the result of an action. The platform decides when to speak it.
    fn accessibility_hint(mut self, hint: impl IntoText) -> Self {
        self.attributes().semantics().hint = Some(hint.into_text());
        self
    }
    /// A stable non-localized identifier for native and browser UI tests.
    /// Do not put a user's data here.
    fn test_id(mut self, id: impl Into<String>) -> Self {
        let id = id.into();
        assert!(
            !id.is_empty() && !id.contains('\0'),
            "test identifier must be nonempty and contain no NUL"
        );
        self.attributes().semantics().identifier = Some(id);
        self
    }
}
impl<T: SizeExt> AccessibilityExt for T {}
