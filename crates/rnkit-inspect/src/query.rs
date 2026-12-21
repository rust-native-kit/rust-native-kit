use super::{Item, Registry, SESSION, Tree};
use rnkit_inspect_protocol::{
    Answer, Binding, Call, Fault, METHODS, Probe, Read, Report, VERSION, Window,
};
use std::ops::Bound::{Excluded, Unbounded};

pub fn handle(request: Probe, build: &str) -> Answer {
    let result = if build != request.build || request.version != VERSION {
        Err(Fault::stale_run())
    } else if let Err(fault) = request.call.validate() {
        Err(fault)
    } else if let Some(result) = (request.call.method != "session.open")
        .then(|| super::screen::answer(&request.call))
        .flatten()
    {
        result
    } else {
        SESSION.with_borrow_mut(|registry| registry.query(&request.call, build))
    };
    request.respond(result)
}
/// The interpreter has no source of randomness, and only its host asks it.
#[cfg(rnkit_vm_guest)]
fn token() -> Result<String, Fault> {
    Ok("guest".into())
}
#[cfg(not(rnkit_vm_guest))]
fn token() -> Result<String, Fault> {
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes).map_err(|_| Fault::new(-32009, "SESSION_UNAVAILABLE"))?;
    Ok(format!("{:032x}", u128::from_le_bytes(bytes)))
}
fn page<'a, T: 'a, U>(
    mut range: impl Iterator<Item = (&'a u64, &'a T)>,
    limit: usize,
    map: impl Fn(&T) -> U,
) -> (Vec<U>, Option<u64>) {
    let mut last = None;
    let items = range
        .by_ref()
        .take(limit)
        .map(|(&n, v)| {
            last = Some(n);
            map(v)
        })
        .collect();
    (items, range.next().and(last))
}
impl Registry {
    pub(super) fn query(&mut self, call: &Call, build: &str) -> Result<Report, Fault> {
        call.validate()?;
        let p = &call.params;
        let method = call.method.as_str();
        if method == "session.open" {
            if self.run.is_empty() {
                self.run = token()?;
            }
            return Ok(Report::Session {
                version: VERSION,
                run: self.run.clone(),
                build: build.to_owned(),
                platform: if cfg!(all(target_arch = "wasm32", target_os = "unknown")) {
                    "web"
                } else {
                    std::env::consts::OS
                }
                .to_owned(),
                methods: METHODS.iter().copied().map(str::to_owned).collect(),
            });
        }
        if !cfg!(rnkit_vm_guest) && Some(self.run.as_str()) != p.run.as_deref() {
            return Err(Fault::stale_run());
        }
        let range = (Excluded(p.after.unwrap_or(0)), Unbounded);
        match method {
            "window.list" => {
                let (windows, next) = page(self.windows.range(range), p.page(), |t| Window {
                    changes: self.changes,
                    ..t.info.clone()
                });
                Ok(Report::Windows { windows, next })
            }
            "profile.start" => self.recorder.start(p),
            "profile.stop" => Ok(self.recorder.stop()),
            "trace.since" => self.recorder.read(p),
            "network.since" => Ok(Report::Network {
                page: rnkit_network::network_events(p.after.unwrap_or(0), p.page()),
            }),
            "screen.read" => self.screen(call),
            _ => {
                let window = p.window.ok_or_else(Fault::invalid)?;
                let tree = self.windows.get(&window).ok_or_else(Fault::stale_window)?;
                let revision = tree.info.revision;
                if method == "tree.snapshot" {
                    if p.revision.is_some_and(|r| r != revision) {
                        return Err(Fault::stale_tree());
                    }
                    let (nodes, next) = page(tree.nodes.range(range), p.page(), |v| v.node.clone());
                    return Ok(Report::Tree {
                        window,
                        revision,
                        nodes,
                        next,
                    });
                }
                let view = p.view.ok_or_else(Fault::invalid)?;
                let item = tree.nodes.get(&view).ok_or_else(Fault::stale_view)?;
                if method == "view.inspect" {
                    let node = item.node.clone();
                    let owner = tree
                        .nodes
                        .get(&node.scope)
                        .filter(|_| node.scope != view)
                        .map(|v| v.node.clone());
                    return Ok(Report::View {
                        window,
                        node,
                        owner,
                    });
                }
                if method != "state.dependencies" {
                    return Err(Fault::denied());
                }
                let bindings = self.bindings(tree, item, &mut 512);
                Ok(Report::Dependencies {
                    window,
                    view,
                    properties: item.bindings.len(),
                    bindings,
                })
            }
        }
    }

    /// Cap the copied edges as well as the number of properties. The reply
    /// holds both untruncated totals.
    pub(super) fn bindings(&self, tree: &Tree, item: &Item, budget: &mut usize) -> Vec<Binding> {
        item.bindings
            .iter()
            .take(128)
            .filter_map(|&id| {
                let prop = tree.bindings.get(&id)?;
                let n = prop.keys.len().min(*budget);
                *budget -= n;
                let reads = prop
                    .keys
                    .iter()
                    .take(n)
                    .map(|key| Read {
                        state: format!("{key:x}"),
                        source: self.states.get(key).cloned(),
                    })
                    .collect();
                Some(Binding {
                    id,
                    property: prop.property.to_string(),
                    source: prop.source.clone(),
                    output: prop.output.map(|id| format!("{id:x}")),
                    dependencies: prop.keys.len(),
                    reads,
                })
            })
            .collect()
    }
}
