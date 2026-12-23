//! Keep the host's WinUI implementation small without creating a second set
//! of types. The public namespace features still turn on the full projection.
//! A downstream request for a namespace is additive under Cargo unification.
use super::*;

const CONTROLS: &str = "UI_Xaml_Controls";
const PRIMITIVES: &str = "UI_Xaml_Controls_Primitives";
const PEERS: &str = "UI_Xaml_Automation_Peers";
const HOST: &str = "_rnkit_controls";
const PEER_TYPES: &str = "_rnkit_peers";
const GROUPS: [(&str, &str); 3] = [(CONTROLS, HOST), (PRIMITIVES, HOST), (PEERS, PEER_TYPES)];

// These classes expose inherent methods in the adapter-only build. Enum and
// interface definitions, inheritance, vtables and layouts stay identical.
// Collection iterators call First and must retain their implementations too.
const HOST_CLASSES: &[&str] = &[
    "BitmapIcon",
    "Border",
    "Button",
    "ButtonBase",
    "Canvas",
    "CheckBox",
    "ColumnDefinition",
    "ComboBox",
    "ContentDialog",
    "ContentDialogClosingEventArgs",
    "Control",
    "ControlTemplate",
    "DatePickedEventArgs",
    "DatePicker",
    "DatePickerFlyout",
    "DatePickerValueChangedEventArgs",
    "FlyoutBase",
    "Grid",
    "IconElement",
    "Image",
    "ItemCollection",
    "ItemsControl",
    "MenuFlyout",
    "MenuFlyoutItem",
    "Panel",
    "PasswordBox",
    "Popup",
    "ProgressBar",
    "RadioButton",
    "RangeBaseValueChangedEventArgs",
    "RowDefinition",
    "ScrollViewer",
    "Selector",
    "Slider",
    "SplitView",
    "StackPanel",
    "TextBlock",
    "TextBox",
    "TimePickedEventArgs",
    "TimePicker",
    "TimePickerFlyout",
    "TimePickerValueChangedEventArgs",
    "ToggleButton",
    "ToggleSwitch",
    "Viewbox",
];

pub(super) fn split(
    features: &mut BTreeMap<String, BTreeSet<String>>,
    tree: &mut BTreeMap<Vec<String>, String>,
) -> Result<()> {
    // Map the two mutually dependent Controls namespaces to a common type
    // feature. Peers can be requested on its own, without Controls.
    for (name, private) in GROUPS {
        let Some(deps) = features.get(name).cloned() else {
            return err(format!("missing required WinUI namespace {name}"));
        };
        let projected = deps.into_iter().filter_map(|dep| {
            let mapped = GROUPS
                .iter()
                .find(|(key, _)| *key == dep)
                .map_or(dep, |(_, feature)| String::from(*feature));
            (mapped != private).then_some(mapped)
        });
        features
            .entry(private.into())
            .or_default()
            .extend(projected);
        features.get_mut(name).unwrap().insert(private.into());
    }
    let mut found = BTreeSet::new();
    for (path, source) in tree {
        let namespace = path.join("_");
        for (name, private) in GROUPS {
            let attr = format!(r#"feature = "{name}""#);
            if source.contains(&attr) {
                *source = source.replace(&attr, &format!(r#"feature = "{private}""#));
            }
        }
        if GROUPS.iter().any(|(name, _)| *name == namespace) {
            *source = gate_methods(source, &namespace, &mut found);
        }
    }
    for name in HOST_CLASSES {
        if !found.contains(*name) {
            return err(format!(
                "expected the WinUI host class {name} in generated bindings"
            ));
        }
    }
    Ok(())
}

fn gate_methods(source: &str, namespace: &str, found: &mut BTreeSet<String>) -> String {
    let mut classes = BTreeSet::new();
    let mut keep = BTreeSet::new();
    for line in source.lines() {
        if let Some(class) = line
            .strip_prefix("pub struct ")
            .and_then(|s| s.strip_suffix("(windows_core::IUnknown);"))
        {
            if HOST_CLASSES.contains(&class) {
                found.insert(class.to_owned());
            } else {
                classes.insert(class);
            }
        } else if let Some(collection) = line
            .strip_prefix("impl IntoIterator for ")
            .and_then(|s| s.strip_suffix(" {"))
        {
            keep.insert(collection);
        }
    }
    let mut out = String::with_capacity(source.len() + classes.len() * 50);
    for line in source.split_inclusive('\n') {
        if let Some(class) = line
            .trim_end()
            .strip_prefix("impl ")
            .and_then(|s| s.strip_suffix(" {"))
            && classes.contains(class)
            && !keep.contains(class)
        {
            let _ = writeln!(out, "#[cfg(feature = \"{namespace}\")]");
        }
        out.push_str(line);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_unused_inherent_methods_require_the_full_namespace() {
        let source = "pub struct Toggle(windows_core::IUnknown);\nimpl Toggle {\n}\n\
                      impl windows_core::RuntimeType for Toggle {\n}\n\
                      pub struct Items(windows_core::IUnknown);\nimpl Items {\n}\n\
                      impl IntoIterator for Items {\n}\n\
                      pub struct Button(windows_core::IUnknown);\nimpl Button {\n}\n";
        let mut found = BTreeSet::new();
        let output = gate_methods(source, CONTROLS, &mut found);
        let expected = source.replace(
            "impl Toggle {",
            "#[cfg(feature = \"UI_Xaml_Controls\")]\nimpl Toggle {",
        );
        assert_eq!(output, expected);
        assert!(found.contains("Button"));
    }
}
