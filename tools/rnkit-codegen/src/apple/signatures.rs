//! Retain source-level evidence for objc2 lookups. Selector identity does not
//! establish the calling convention, ownership, nullability or availability.
mod compare;
use super::{
    Crate, Declaration, Kind, anywhere,
    ast::{Member, Unit},
    sdk::Owner,
    selector,
};
use std::collections::BTreeMap;

pub(super) const HEADER: &str = "owner\tkind\tselector\tsdk signature\tcrate\trust\trust signature\tfeatures\tintroduced\tdeprecated\tevidence\n";

type Key = (Owner, bool, String);
#[derive(Default)]
pub(super) struct Signatures(BTreeMap<Key, String>);

impl Signatures {
    pub fn read(unit: Option<&Unit>) -> Self {
        let mut signatures = Self::default();
        let Some(unit) = unit else { return signatures };
        for class in unit.classes.values() {
            signatures.add(&class.name, false, &class.members);
        }
        for category in &unit.categories {
            signatures.add(&category.class, false, &category.members);
        }
        for protocol in unit.protocols.values() {
            signatures.add(&protocol.name, true, &protocol.members);
        }
        signatures
    }

    fn add(&mut self, name: &str, protocol: bool, members: &[Member]) {
        let owner = Owner {
            name: name.to_owned(),
            protocol,
        };
        let mut insert = |class, selector: &str, text: String| {
            let entry = self
                .0
                .entry((owner.clone(), class, selector.to_owned()))
                .or_insert_with(|| text.clone());
            if *entry != text && !entry.split(" | ").any(|v| v == text) {
                entry.push_str(" | ");
                entry.push_str(&text);
            }
        };
        for member in members {
            match member {
                Member::Method(m) => {
                    let mut params: Vec<_> = m
                        .parameters
                        .iter()
                        .map(|arg| arg.ty.text.as_str())
                        .collect();
                    if m.variadic {
                        params.push("...");
                    }
                    insert(
                        m.class,
                        &m.selector,
                        format!("({}) -> {}", params.join(", "), m.returns.text),
                    );
                }
                Member::Property(p) => {
                    insert(p.class, &p.getter, format!("() -> {}", p.ty.text));
                    if !p.readonly {
                        insert(p.class, &p.setter, format!("({}) -> void", p.ty.text));
                    }
                }
            }
        }
    }

    pub(super) fn needs_optional_result(&self, key: &Key, krate: &Crate) -> bool {
        self.0
            .get(key)
            .zip(krate.signatures.get(key))
            .is_some_and(|(sdk, rust)| compare::needs_optional_result(sdk, rust, key.1))
    }

    pub fn row(
        &self,
        d: &Declaration,
        own: Option<&Crate>,
        crates: &BTreeMap<String, Crate>,
    ) -> Option<String> {
        let class = match d.kind {
            Kind::ClassMethod | Kind::ClassProperty | Kind::ClassSetter => true,
            Kind::Method | Kind::Property | Kind::Setter => false,
            _ => return None,
        };
        let key = (d.owner.clone()?, class, selector(d).to_owned());
        let (krate, item) = anywhere(own, crates, |found| found.methods.get(&key))?;
        let sdk = self.0.get(&key);
        let rust = krate.signatures.get(&key);
        let evidence = match (sdk, rust) {
            (None, _) => "missing SDK signature",
            (_, None) => "missing Rust signature",
            (Some(s), _) if s.contains(" | ") => "multiple SDK signatures",
            (Some(sdk), Some(rust)) => compare::evidence(sdk, rust, class),
        };
        let clean = |text: Option<&String>| {
            text.map(|s| s.replace(['\n', '\t', '\r'], " "))
                .unwrap_or_default()
        };
        Some(format!(
            "{}\t{} {}\t{}\t{}\t{}\t{}\t{}\t{evidence}\n",
            clean(sdk),
            krate.name,
            krate.version,
            item.rust,
            clean(rust),
            item.features.join("+"),
            d.introduced,
            d.deprecated
        ))
    }
}
