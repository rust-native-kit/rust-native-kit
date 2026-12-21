use anyhow::{Context, Result, bail, ensure};
use clap::{Args, ValueEnum};
use rnkit_build::{Project, Target};
use rnkit_dev::Inspector;
use rnkit_inspect_protocol::{Call, Location, Node, Params, Profile, Reply, Report};
use std::path::Path;

#[derive(Clone, Copy, Debug, ValueEnum, PartialEq, Eq)]
enum Query {
    /// Exchange one typed JSON-RPC inspection request per line over stdin/stdout.
    Rpc,
    Session,
    Windows,
    Tree,
    View,
    Dependencies,
    Start,
    Trace,
    /// Recent HTTP, WebSocket and gRPC metadata, without addresses, credentials or bodies.
    Network,
    Stop,
}

#[derive(Args)]
pub(crate) struct Options {
    /// Inspect the running development host for this target.
    #[arg(long)]
    target: Option<Target>,
    #[arg(value_enum, default_value = "windows")]
    query: Query,
    /// Select a particular run. Required with an existing view or pagination cursor.
    #[arg(long)]
    run: Option<String>,
    #[arg(long)]
    window: Option<u64>,
    #[arg(long)]
    view: Option<u64>,
    /// Use the same tree revision when reading a subsequent page.
    #[arg(long)]
    revision: Option<u64>,
    #[arg(long)]
    after: Option<u64>,
    /// Page size, up to 128.
    #[arg(long)]
    limit: Option<u16>,
    /// Maximum event count for start, up to 8192.
    #[arg(long)]
    capacity: Option<u16>,
    /// Recording deadline for start, up to 60000 ms.
    #[arg(long)]
    duration_ms: Option<u32>,
    /// Output the shared JSON-RPC response.
    #[arg(long)]
    json: bool,
}
pub(crate) fn perform(client: &Inspector, call: Call) -> Result<Reply> {
    if let Err(error) = call.validate() {
        bail!(
            "{} for {}. Check the flags with rnkit inspect --help.",
            error.message,
            call.method
        );
    }
    client.request(&call)
}
fn value(response: Reply) -> Result<Report> {
    if let Some(error) = response.error {
        bail!("{} ({})", error.message, error.code);
    }
    response.result.context("empty host response")
}
impl Options {
    pub fn execute(self, manifest: &Path) -> Result<()> {
        if self.query == Query::Rpc {
            let target = self
                .target
                .context("Specify --target for the IDE transport")?;
            ensure!(
                !self.json
                    && self.run.is_none()
                    && self.window.is_none()
                    && self.view.is_none()
                    && self.revision.is_none()
                    && self.after.is_none()
                    && self.limit.is_none()
                    && self.capacity.is_none()
                    && self.duration_ms.is_none(),
                "Pass parameters in each JSON-RPC request"
            );
            return super::stdio::serve(manifest, target);
        }
        let target = super::operations::select(&Project::read(manifest)?, self.target)?;
        let client = Inspector::connect(manifest, target)?;
        let method = match self.query {
            Query::Rpc => unreachable!(),
            Query::Session => "session.open",
            Query::Windows => "window.list",
            Query::Tree => "tree.snapshot",
            Query::View => "view.inspect",
            Query::Dependencies => "state.dependencies",
            Query::Start => "profile.start",
            Query::Trace => "trace.since",
            Query::Network => "network.since",
            Query::Stop => "profile.stop",
        };
        ensure!(
            self.run.is_some()
                || (self.view.is_none() && self.after.is_none() && self.revision.is_none()),
            "Specify --run from rnkit inspect session to avoid selecting a new instance"
        );
        let mut params = Params {
            run: self.run,
            window: self.window,
            view: self.view,
            revision: self.revision,
            after: self.after,
            limit: self.limit,
            capacity: self.capacity,
            duration_ms: self.duration_ms,
            ..Default::default()
        };
        if params.run.is_none() && self.query != Query::Session {
            let response = perform(&client, Call::new(1, "session.open", Params::default()))?;
            let Report::Session { run, .. } = value(response)? else {
                bail!("unexpected session reply")
            };
            params.run = Some(run);
        }
        if params.window.is_none() && self.query == Query::Tree {
            let response = perform(
                &client,
                Call::new(
                    2,
                    "window.list",
                    Params {
                        run: params.run.clone(),
                        ..Default::default()
                    },
                ),
            )?;
            let Report::Windows { windows, next, .. } = value(response)? else {
                bail!("unexpected window reply")
            };
            let mut roots = windows.iter().filter(|w| !w.embedded);
            let root = roots.next().context("No active root window")?;
            ensure!(
                roots.next().is_none() && next.is_none(),
                "Select --window from rnkit inspect windows"
            );
            params.window = Some(root.window);
        }
        let run = params.run.clone();
        let reply = perform(&client, Call::new(3, method, params))?;
        if self.json {
            println!("{}", reply.encode());
            ensure!(reply.error.is_none(), "inspector request failed");
        } else {
            if let Some(id) = run {
                println!("Run {id}");
            }
            display(value(reply)?);
        }
        Ok(())
    }
}

fn loc(at: &Option<Location>) -> String {
    at.as_ref().map_or_else(String::new, |p| {
        format!("  {}:{}:{}", p.file, p.line, p.column)
    })
}
fn node(n: &Node) {
    let parent = n.parent.map_or("-".to_owned(), |id| id.to_string());
    println!(
        "#{}  {:<12} parent {}  scope {}  {}{}",
        n.id,
        n.kind,
        parent,
        n.scope,
        n.component
            .as_ref()
            .or(n.native.as_ref())
            .map_or("", String::as_str),
        loc(&n.source)
    );
    if n.callsite.is_some() {
        println!("  called from{}", loc(&n.callsite));
    }
}
fn profile(p: &Profile) {
    let c = &p.counts;
    let status = if p.active { "recording" } else { "stopped" };
    println!(
        "{status}  events {}..{}  dropped {}  buffer {}  deadline {}ms",
        p.since, p.last, p.dropped, p.capacity, p.duration_ms
    );
    println!(
        "inputs {}  writes {}  queued {}  coalesced {}  calculations {}  applied {}  unchanged {}",
        c.inputs, c.writes, c.scheduled, c.coalesced, c.calculations, c.applied, c.unchanged
    );
    println!(
        "builds {}  created {}  removed {}  disposed {}  commands {}",
        c.builds, c.created, c.removed, c.disposed, c.commands
    );
}
fn more(next: Option<u64>) {
    if let Some(n) = next {
        println!("More available with --after {n}");
    }
}
fn display(report: Report) {
    match report {
        Report::Session {
            run,
            build,
            platform,
            version,
            methods,
        } => {
            println!("Run {run}   {platform}   build {build}   protocol {version}");
            println!("{}", methods.join("  "));
        }
        Report::Windows { windows, next } => {
            for w in windows {
                println!(
                    "Window {}  {}  revision {}  components {}  controls {}  bindings {}  subscriptions {}",
                    w.window,
                    if w.embedded { "embedded" } else { "root" },
                    w.revision,
                    w.components,
                    w.controls,
                    w.bindings,
                    w.subscriptions
                );
            }
            more(next);
        }
        Report::Tree {
            window,
            revision,
            nodes,
            next,
        } => {
            println!("Window {window}  revision {revision}");
            for item in nodes {
                node(&item);
            }
            more(next);
        }
        Report::View {
            node: item, owner, ..
        } => {
            if let Some(owner) = owner {
                node(&owner);
            }
            node(&item);
        }
        Report::Dependencies {
            properties,
            bindings,
            ..
        } => {
            println!("{properties} bound properties");
            for b in bindings {
                println!("#{} {}  {} dependencies", b.id, b.property, b.dependencies);
                for read in b.reads {
                    println!("  state {}{}", read.state, loc(&read.source));
                }
            }
        }
        Report::Started { profile: p } | Report::Stopped { profile: p } => profile(&p),
        Report::Network { page } => {
            println!(
                "Network recording {}   cursor {}   evicted {}",
                if page.enabled { "on" } else { "off" },
                page.cursor,
                page.dropped
            );
            for event in page.events {
                println!(
                    "#{}  {:?} {:?} {}  {:?} {}  {}ms  sent {}B  received {}B  call {}",
                    event.sequence,
                    event.protocol,
                    event.operation,
                    event.label.as_deref().unwrap_or(""),
                    event.outcome,
                    event.status.map(|n| n.to_string()).unwrap_or_default(),
                    event.elapsed_ms,
                    event.sent,
                    event.received,
                    event.id
                );
            }
            more(page.next);
        }
        Report::Trace {
            profile: p,
            events,
            next,
            gap,
        } => {
            profile(&p);
            if let Some(count) = gap {
                println!("TRACE_GAP  {count} unavailable events");
            }
            for event in events {
                let mut detail = String::new();
                for (field, value) in [
                    ("window", event.window),
                    ("view", event.view),
                    ("binding", event.binding),
                    ("duration_us", event.duration_us),
                ] {
                    if let Some(v) = value {
                        detail += &format!("  {field} {v}");
                    }
                }
                if let Some(s) = event.state {
                    detail += &format!("  state {s:x}");
                }
                if let Some(input) = event.input {
                    detail += &format!("  {input:?}");
                }
                println!(
                    "#{}  +{}us  action {}  {:?}{detail}",
                    event.seq, event.at_us, event.action, event.stage
                );
            }
            more(next);
        }
        // `rnkit look` and DevTools read these.
        Report::Screen { .. }
        | Report::Image { .. }
        | Report::Pressed {}
        | Report::Edited {}
        | Report::Adjusted {} => {}
    }
}
