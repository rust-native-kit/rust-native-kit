//! Single-threaded owner of one window's scopes, input handlers and bindings.
#[doc(hidden)]
pub use rnkit_dispatch as dispatch;
mod binding;
mod effects;
mod host;
#[cfg(all(feature = "live", debug_assertions))]
mod inspect;
#[cfg(all(feature = "live", debug_assertions))]
mod look;
#[cfg(any(feature = "embedded", all(feature = "live", debug_assertions)))]
#[doc(hidden)]
pub mod preview;

mod motion;
mod pages;
mod region;
mod routes;
pub use host::Host;
pub use rnkit_navigation::{WindowError, WindowHandle, WindowLease, WindowRequest};
pub use rnkit_platform::{Edit, EventSink, PressChange};
use rnkit_view::PressState;

use binding::{Binding, Computed, Property};
use rnkit_core::{BindingId, Ids, ScopeId, ViewId, WindowId};
use rnkit_lifecycle::{Dismissals, Scope, Updater};
use rnkit_reactive::{ModelScope, StateScope, Tracker};
use rnkit_renderer::{Kind, Renderer};
use rnkit_scheduler::Queue;
use rnkit_view::{Alignment, Boundary, Insets, NativeHook, Node, Point, Prop, View};
use std::{
    collections::HashMap,
    panic::{AssertUnwindSafe, catch_unwind, resume_unwind},
    rc::Rc,
};

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stats {
    pub screen_builds: usize,
    pub component_builds: usize,
    pub created: usize,
    pub removed: usize,
    pub calculations: usize,
    pub writes: usize,
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct LiveCounts {
    pub scopes: usize,
    pub states: usize,
    pub views: usize,
    pub bindings: usize,
    pub subscriptions: usize,
    pub pending: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScopeInfo {
    pub id: ScopeId,
    pub parent: Option<ScopeId>,
    pub kind: Boundary,
    pub name: &'static str,
}

enum Item {
    View(ViewId),
    Child(ScopeId),
    // A stable place in disposal order, independent of how often its child changes.
    Region(BindingId),
    Effect(BindingId),
}
enum Owner {
    Root,
    Scope(ScopeId),
    Region(ScopeId, BindingId),
}

// Only page containers fill by default. Follow deferred components without
// evaluating their builders before the owning state and lifetime scope exists.
fn viewport(mut node: Node) -> Node {
    if let Node::Scope { kind, name, build } = node {
        return Node::Scope {
            kind,
            name,
            build: Box::new(move |dismiss| viewport(build(dismiss))),
        };
    }
    if let Node::Stack { attributes, .. }
    | Node::Overlay { attributes, .. }
    | Node::Scroll { attributes, .. } = &mut node
    {
        if attributes.intrinsic {
            return node;
        }
        let layout = &mut attributes.layout;
        layout.fill_width |= !layout.fixed_width && !attributes.allocated[0];
        layout.fill_height |= !layout.fixed_height && !attributes.allocated[1];
    }
    node
}

struct Instance {
    info: ScopeInfo,
    // Dispose hooks may still read this instance's state.
    lifecycle: Scope,
    states: StateScope,
    items: Vec<Item>,
    bindings: Vec<BindingId>,
}

struct Interaction {
    state: PressState,
    notify: InteractionListener,
}
enum InteractionListener {
    Action(Box<dyn Fn(PressState)>),
    Paint {
        binding: BindingId,
        notify: Rc<dyn Fn(BindingId)>,
        motions: Vec<StyleListener>,
    },
}
type StyleListener = (BindingId, Rc<dyn Fn(BindingId)>);
impl Interaction {
    fn update_style(&self) {
        if let InteractionListener::Paint {
            binding,
            notify,
            motions,
        } = &self.notify
        {
            notify(*binding);
            for (id, notify) in motions {
                notify(*id)
            }
        }
    }
    fn set(&mut self, state: PressState) -> bool {
        if self.state == state {
            return false;
        }
        self.state = state;
        match &self.notify {
            InteractionListener::Action(handler) => handler(state),
            InteractionListener::Paint { .. } => self.update_style(),
        }
        true
    }
}

struct LevelTarget {
    spec: rnkit_renderer::LevelSpec,
    binding: Option<BindingId>,
    displayed: u16,
    change: Option<Box<dyn Fn(u16)>>,
}

struct ButtonTarget {
    drawer_close: bool,
    owner: Updater,
    level: Option<Box<LevelTarget>>,
    interaction: Option<Box<Interaction>>,
    enabled: bool,
    press: Option<Box<dyn Fn()>>,
}

impl ButtonTarget {
    fn enable(&mut self, enabled: bool) {
        if self.enabled == enabled {
            return;
        }
        self.enabled = enabled;
        if let Some(interaction) = &mut self.interaction {
            if !enabled && interaction.set(PressState::default()) {
                return;
            }
            interaction.update_style();
        }
    }
}

/// Mount one root per window. Events are batched by default. A host can group
/// several events in `batch` or call `flush` after external state writes.
pub struct Runtime<R: Renderer> {
    ids: Rc<Ids>,
    renderer: R,
    root: Option<ScopeId>,
    models: ModelScope,
    scopes: HashMap<ScopeId, Instance>,
    buttons: HashMap<ViewId, ButtonTarget>,
    fields: HashMap<ViewId, (Updater, BindingId)>,
    scrolls: HashMap<ViewId, (Updater, rnkit_view::ScrollEvents)>,
    pointers: HashMap<ViewId, (Updater, rnkit_platform::PointerListener)>,
    bindings: HashMap<BindingId, Binding>,
    queue: Queue,
    effects: Option<Box<effects::Effects>>,
    notify: Rc<dyn Fn(BindingId)>,
    request_notify: Option<Rc<dyn Fn(BindingId)>>,
    wake: Rc<dyn Fn()>,
    #[cfg(all(feature = "live", debug_assertions))]
    live: Option<rnkit_live::Root>,
    #[cfg(any(feature = "embedded", all(feature = "live", debug_assertions)))]
    preview: Option<preview::Preview>,
    #[cfg(feature = "embedded")]
    startup: Option<Rc<dyn preview::Startup>>,
    dismissals: Dismissals,
    routes: routes::Routes,
    batching: bool,
    stats: Stats,
}

impl<R: Renderer> Runtime<R> {
    pub fn new(renderer: R) -> Self {
        let queue = Queue::default();
        Self {
            ids: Rc::default(),
            renderer,
            root: None,
            models: ModelScope::default(),
            scopes: HashMap::new(),
            buttons: HashMap::new(),
            fields: HashMap::new(),
            scrolls: HashMap::new(),
            pointers: HashMap::new(),
            bindings: HashMap::new(),
            notify: queue.notifier(),
            request_notify: None,
            effects: None,
            queue,
            wake: Rc::new(|| {}),
            #[cfg(all(feature = "live", debug_assertions))]
            live: None,
            #[cfg(any(feature = "embedded", all(feature = "live", debug_assertions)))]
            preview: None,
            #[cfg(feature = "embedded")]
            startup: None,
            dismissals: Dismissals::default(),
            routes: Default::default(),
            batching: false,
            stats: Stats::default(),
        }
    }
    pub fn window(&self) -> WindowId {
        self.ids.window()
    }
    /// What an `Updater` of this window calls after a change from outside:
    /// the owner flushes then, unless it is in the middle of an event that
    /// ends with a flush. Set before mounting.
    pub fn set_wake(&mut self, wake: impl Fn() + 'static) {
        self.wake = Rc::new(wake);
    }
    pub fn renderer(&self) -> &R {
        &self.renderer
    }
    pub fn renderer_mut(&mut self) -> &mut R {
        &mut self.renderer
    }
    pub fn take_stats(&mut self) -> Stats {
        std::mem::take(&mut self.stats)
    }
    pub fn scopes(&self) -> impl Iterator<Item = ScopeInfo> + '_ {
        self.scopes.values().map(|s| s.info)
    }
    pub fn live_counts(&self) -> LiveCounts {
        let mut counts = LiveCounts {
            scopes: self.scopes.len(),
            states: self.models.state_count(),
            bindings: self.bindings.len(),
            pending: self.queue.pending(),
            ..Default::default()
        };
        for scope in self.scopes.values() {
            counts.states += scope.states.state_count();
            counts.views += scope
                .items
                .iter()
                .filter(|v| matches!(v, Item::View(_)))
                .count();
        }
        counts.subscriptions = self
            .bindings
            .values()
            .map(|b| b.tracker.dependency_count())
            .sum();
        let (n, subscriptions, pending) = self.models.computation_counts();
        counts.bindings += n;
        counts.subscriptions += subscriptions;
        counts.pending += pending;
        if let Some(effects) = &self.effects {
            let (n, subs) = effects.counts();
            counts.bindings += n;
            counts.subscriptions += subs;
        }
        counts
    }

    /// Install a host-specific window factory once before the first mount.
    /// It must create a separate runtime and release the returned handle's
    /// lease on native close. A host without a factory rejects new windows.
    pub fn set_window_opener(
        &mut self,
        open: impl Fn(WindowRequest) -> Result<WindowHandle, WindowError> + 'static,
    ) {
        assert!(
            self.root.is_none(),
            "install the window opener before mounting"
        );
        self.routes.router.set_window_opener(Box::new(open));
    }

    /// Replacing a screen invalidates all previous view identifiers.
    pub fn mount(&mut self, view: impl View) -> ScopeId {
        self.mount_in(view, self.renderer.window_source())
    }

    /// Supply an environment source when the platform is a command host.
    pub fn mount_in(
        &mut self,
        view: impl View,
        source: Option<rnkit_renderer::WindowSource>,
    ) -> ScopeId {
        self.unmount();
        self.routes.router.set_window_parent(view.parent_updater());
        let models = view.model_scope();
        let top_level = models.is_none();
        #[cfg(all(feature = "live", debug_assertions))]
        rnkit_inspect::opened(self.window(), models.is_some());
        if let Some(models) = models {
            self.models = models;
        } else {
            // A command host can attach its first physical window after mount.
            // Embedded roots keep the parent observer and its wake callback.
            #[cfg(all(feature = "live", debug_assertions))]
            {
                self.live = Some(rnkit_live::register(
                    self.renderer.animation_clock(),
                    Rc::downgrade(&self.wake),
                ));
                self.preview = preview::Preview::new(self.live.as_ref().unwrap(), self.ids.clone());
            }
            let motion = rnkit_animation::AnimationContext::new(self.renderer.animation_clock());
            self.models.provide(motion.clone());
            self.models.provide(rnkit_view::WindowContext::with_motion(
                source, &self.wake, motion,
            ));
        }
        self.request_notify = None;
        self.notify = self
            .queue
            .notifier_with(self.models.on_pending(self.window(), &self.wake));
        let node = match view.into_node() {
            root @ Node::Scope { .. } => root,
            other => Node::Scope {
                kind: Boundary::Component,
                name: "<root>",
                build: Box::new(|_| other),
            },
        };
        // A list row shares the parent's models and has its own intrinsic size.
        let node = if top_level {
            rnkit_view::inside_safe_area(viewport(node))
        } else {
            node
        };
        #[cfg(all(feature = "live", debug_assertions, not(rnkit_vm_guest)))]
        let node = if top_level
            && self
                .live
                .as_ref()
                .is_some_and(rnkit_live::Root::expects_initial_module)
            && let Some(slot) = self.preview.as_mut()
            && let Some(clock) = self.renderer.animation_clock()
        {
            let Some(node) = slot.await_module(node, clock, Rc::downgrade(&self.wake)) else {
                return self.ids.scope();
            };
            node
        } else {
            node
        };
        #[cfg(feature = "embedded")]
        if top_level && self.preview.is_none() {
            let clock = self.renderer.animation_clock();
            if clock.is_some() {
                self.startup = preview::prepare();
            }
            let root = if let Some(mut slot) = preview::take_launch(self.ids.clone()) {
                slot.fallback = Some(node);
                self.preview = Some(slot);
                self.flush();
                self.root.unwrap_or_else(|| self.ids.scope())
            } else {
                self.mount_node(node)
            };
            if let (Some(owner), Some(clock)) = (&self.startup, clock) {
                owner.clone().mounted(clock);
            }
            return root;
        }
        self.mount_node(node)
    }

    fn mount_node(&mut self, node: Node) -> ScopeId {
        let mut appeared = Vec::new();
        let result = catch_unwind(AssertUnwindSafe(|| {
            self.models.clone().build(|| {
                rnkit_view::open_screen(Default::default(), || {
                    self.attach(node, Owner::Root, None, None, false, &mut appeared)
                })
            });
            for id in appeared {
                self.scopes[&id].lifecycle.appear();
            }
            let root = self.root.expect("missing mounted root");
            self.flush();
            root
        }));
        result.unwrap_or_else(|payload| {
            self.unmount();
            resume_unwind(payload);
        })
    }

    fn attach(
        &mut self,
        node: Node,
        owner: Owner,
        parent: Option<ViewId>,
        placement: Option<(Alignment, Insets, Option<Prop<Point>>)>,
        in_action: bool,
        appeared: &mut Vec<ScopeId>,
    ) {
        if let Node::Scope { kind, name, build } = node {
            let id = self.ids.scope();
            let owner = match owner {
                Owner::Root => {
                    self.root = Some(id);
                    None
                }
                Owner::Scope(parent) => {
                    self.instance(parent).items.push(Item::Child(id));
                    Some(parent)
                }
                Owner::Region(parent, binding) => {
                    self.region_child(binding).replace(id);
                    Some(parent)
                }
            };
            let instance = Instance {
                info: ScopeInfo {
                    id,
                    parent: owner,
                    kind,
                    name,
                },
                lifecycle: Scope::new(id),
                states: StateScope::default(),
                items: Vec::new(),
                bindings: Vec::new(),
            };
            if owner.is_none()
                && self
                    .models
                    .get_provider::<Updater>()
                    .is_none_or(|updater| !updater.is_alive())
            {
                // Embedded rows keep the parent window as the model owner.
                self.models.provide(instance.lifecycle.updater());
            }
            self.scopes.insert(id, instance);
            #[cfg(all(feature = "live", debug_assertions))]
            let _building = rnkit_inspect::scope(
                id,
                owner,
                parent,
                match kind {
                    Boundary::Screen => "screen",
                    Boundary::Component => "component",
                },
            );
            // A page has one independently sized screen. Pass its placement
            // through nested components to the first native control.
            let (parent, placement) = if let Some(root) = self.presentation_root(id) {
                (Some(root), placement)
            } else if let Some(root) = self.page_root(id, appeared) {
                (
                    Some(root),
                    Some((Alignment::Center, Insets::default(), None)),
                )
            } else {
                (parent, placement)
            };
            let page = self.routes.pages.as_ref().and_then(|p| p.parent(parent));
            let layer = self.routes.containing_layer(parent);
            let context = self.routes.router.window_context(page.as_ref(), layer);
            let scope = &self.scopes[&id];
            match kind {
                Boundary::Screen => self.stats.screen_builds += 1,
                Boundary::Component => self.stats.component_builds += 1,
            }
            let child = rnkit_lifecycle::with_wake(&self.wake, || {
                self.models.build_at(&self.ids, id, || {
                    self.routes.router.build_in(id, page, layer, || {
                        scope.states.build(|| {
                            scope
                                .lifecycle
                                .build_with(context, || build(self.dismissals.handle(id)))
                        })
                    })
                })
            });
            self.register_effects(id);
            self.attach(
                child,
                Owner::Scope(id),
                parent,
                placement,
                in_action,
                appeared,
            );
            appeared.push(id);
            return;
        }

        // A platform button exposes its subtree as one accessible action. Reject
        // nested controls before they can steal focus or dispatch a second click.
        assert!(
            !in_action
                || !matches!(
                    node,
                    Node::Button { .. }
                        | Node::Level { .. }
                        | Node::TextField { .. }
                        | Node::Scroll { .. }
                ),
            "a button cannot hold another control. Place the other control beside it in a row or stack"
        );
        let Owner::Scope(owner) = owner else {
            unreachable!("a control must have an owner")
        };
        let id = self.ids.view();
        let (kind, attributes) = match &node {
            Node::Scroll {
                spec, attributes, ..
            } => (Kind::Scroll(*spec), attributes),
            Node::Overlay { attributes, .. } => (Kind::Overlay, attributes),
            Node::Stack {
                axis, attributes, ..
            } => (Kind::Stack(*axis), attributes),
            Node::Level {
                spec, attributes, ..
            } => (Kind::Level(*spec), attributes),
            Node::Text { attributes, .. } => (Kind::Text, attributes),
            Node::TextField {
                placeholder,
                multiline,
                secret,
                attributes,
                ..
            } => (
                if *secret {
                    Kind::SecretField(placeholder.clone())
                } else if *multiline {
                    Kind::TextArea(placeholder.clone())
                } else {
                    Kind::TextField(placeholder.clone())
                },
                attributes,
            ),
            Node::Button {
                custom, attributes, ..
            } => (
                if let Some(content) = custom {
                    Kind::Pressable {
                        observe: content.change.is_some(),
                    }
                } else if let Some(observe) = attributes.button_observation() {
                    Kind::StyledButton { observe }
                } else {
                    Kind::Button
                },
                attributes,
            ),
            Node::Native {
                create, attributes, ..
            } => (Kind::Native(create.clone()), attributes),
            Node::Scope { .. } => unreachable!(),
        };
        let mut layout = attributes.layout.resolved();
        // Choose fallback bounds after page and component modifiers. A
        // scroll view with a stretched axis needs no default minimum there.
        let [bounded_width, bounded_height] = attributes.bounded_axes();
        if matches!(kind, Kind::Scroll(_)) {
            if layout.min_width == 0 {
                layout.min_width = if bounded_width { 1 } else { 300 };
            }
            if layout.min_height == 0 {
                layout.min_height = if bounded_height { 1 } else { 192 };
            }
        }
        // A bounded region owns one viewport, even when an axis comes from
        // a fixed or bound size. A fitting vertical stack would measure its
        // branch at infinite height and expand a nested list to its extent.
        let slot = bounded_width
            && bounded_height
            && attributes
                .native
                .iter()
                .any(|h| matches!(h, NativeHook::Region(_)));
        let animated = attributes
            .native
            .iter()
            .any(|h| matches!(h,NativeHook::Region(s) if s.1.is_some()));
        let kind = if slot || animated {
            Kind::Overlay
        } else {
            kind
        };
        if let Some((alignment, insets, _)) = &placement {
            layout.placement = Some(*alignment);
            layout.insets = *insets;
        }
        if let Some(p) = &mut self.routes.pages {
            p.inherit(id, parent)
        }
        self.routes.inherit_layer(id, parent);
        #[cfg(all(feature = "live", debug_assertions))]
        let inspection = inspect::control(&kind);
        if attributes.has_motion() {
            self.renderer.create_motion(id, parent, kind, layout);
        } else {
            self.renderer.create(id, parent, kind, layout);
        }
        #[cfg(all(feature = "live", debug_assertions))]
        rnkit_inspect::view(
            id,
            parent,
            owner,
            inspection,
            attributes.caller,
            self.renderer.native_class(id),
        );
        #[cfg(all(feature = "live", debug_assertions))]
        look::created(id, layout);
        self.stats.created += 1;
        self.instance(owner).items.push(Item::View(id));
        if let Some((_, _, Some(translation))) = placement {
            match translation {
                Prop::Fixed(point) => {
                    self.renderer.set_translation(id, point);
                    self.stats.writes += 1;
                }
                Prop::Dynamic(read) => {
                    self.bind(owner, id, Property::Translation(Computed::new(read)))
                }
            }
        }
        match node {
            Node::Scroll {
                content,
                request,
                events,
                attributes,
                ..
            } => {
                if events.observed() {
                    self.scrolls
                        .insert(id, (self.scopes[&owner].lifecycle.updater(), events));
                }
                self.attributes(owner, id, attributes);
                self.attach(
                    *content,
                    Owner::Scope(owner),
                    Some(id),
                    None,
                    false,
                    appeared,
                );
                if let Some(request) = request {
                    self.bind(owner, id, Property::Scroll(request));
                }
            }
            Node::Overlay {
                children,
                alignment,
                attributes,
            } => {
                Self::check_content(in_action, &attributes);
                self.attributes(owner, id, attributes);
                for layer in children {
                    self.attach(
                        layer.node,
                        Owner::Scope(owner),
                        Some(id),
                        Some((
                            layer.placement.unwrap_or(alignment),
                            layer.insets,
                            layer.translation,
                        )),
                        in_action,
                        appeared,
                    );
                }
            }
            Node::Stack {
                children,
                mut attributes,
                ..
            } => {
                Self::check_content(in_action, &attributes);
                // Regions carry their selector in the existing optional hooks.
                let selector = attributes
                    .native
                    .iter()
                    .position(|h| matches!(h, NativeHook::Region(_)))
                    .map(|i| attributes.native.remove(i));
                self.attributes(owner, id, attributes);
                if let Some(NativeHook::Region(selector)) = selector {
                    self.mount_region(owner, id, selector, in_action, slot, appeared);
                }
                for child in children {
                    self.attach(
                        child,
                        Owner::Scope(owner),
                        Some(id),
                        None,
                        in_action,
                        appeared,
                    );
                }
            }
            Node::Level {
                spec,
                config,
                mut attributes,
            } => {
                let rnkit_view::Level {
                    label,
                    value,
                    enabled,
                    change,
                } = *config;
                let label = attributes.accessible_title(label);
                let hooks = self.paint(owner, id, attributes);
                self.text(owner, id, label);
                if spec.interactive() {
                    self.buttons.insert(
                        id,
                        ButtonTarget {
                            drawer_close: false,
                            owner: self.scopes[&owner].lifecycle.updater(),
                            interaction: None,
                            press: None,
                            enabled: true,
                            level: Some(Box::new(LevelTarget {
                                spec,
                                binding: None,
                                displayed: 0,
                                change,
                            })),
                        },
                    );
                    self.enable(owner, id, enabled);
                }
                match value {
                    Prop::Fixed(n) => {
                        if let Some(level) =
                            self.buttons.get_mut(&id).and_then(|t| t.level.as_mut())
                        {
                            level.displayed = n;
                        }
                        self.renderer.set_level(id, n);
                        #[cfg(all(feature = "live", debug_assertions))]
                        look::level(id, n);
                        self.stats.writes += 1;
                    }
                    Prop::Dynamic(read) => {
                        self.bind(owner, id, Property::Level(Computed::new(read)))
                    }
                }
                self.configure(owner, id, hooks);
            }
            Node::Text { value, attributes } => {
                let hooks = self.paint(owner, id, attributes);
                self.text(owner, id, value);
                self.configure(owner, id, hooks);
            }
            Node::Native { attributes, .. } => {
                Self::check_content(in_action, &attributes);
                self.attributes(owner, id, attributes);
            }
            Node::TextField {
                value,
                change,
                submit,
                attributes,
                ..
            } => {
                let hooks = self.paint(owner, id, attributes);
                self.bind(
                    owner,
                    id,
                    Property::Field(rnkit_input::Editor::new(value, change).with_submit(submit)),
                );
                self.configure(owner, id, hooks);
            }
            Node::Button {
                title,
                custom,
                enabled,
                press,
                mut attributes,
            } => {
                let title = if custom.is_some() {
                    attributes.accessible_title(title)
                } else {
                    title
                };
                let states = attributes.take_button_rules();
                let hooks = self.paint(owner, id, attributes);
                let (content, interaction) = match custom {
                    Some(content) => (
                        Some(content.child),
                        content.change.map(|notify| {
                            Box::new(Interaction {
                                state: PressState::default(),
                                notify: InteractionListener::Action(notify),
                            })
                        }),
                    ),
                    None => (None, None),
                };
                self.buttons.insert(
                    id,
                    ButtonTarget {
                        drawer_close: false,
                        owner: self.scopes[&owner].lifecycle.updater(),
                        level: None,
                        enabled: true,
                        interaction,
                        press,
                    },
                );
                self.text(owner, id, title);
                self.enable(owner, id, enabled);
                if let Some(rules) = states {
                    self.bind(owner, id, Property::ButtonPaint(rules, None));
                }
                self.configure(owner, id, hooks);
                if let Some(child) = content {
                    self.attach(child, Owner::Scope(owner), Some(id), None, true, appeared);
                }
            }
            Node::Scope { .. } => unreachable!(),
        }
    }

    fn enable(&mut self, owner: ScopeId, id: ViewId, enabled: Prop<bool>) {
        match enabled {
            Prop::Fixed(flag) => {
                self.buttons.get_mut(&id).unwrap().enabled = flag;
                self.renderer.set_enabled(id, flag);
                #[cfg(all(feature = "live", debug_assertions))]
                look::enabled(id, flag);
                self.stats.writes += 1;
            }
            Prop::Dynamic(read) => self.bind(owner, id, Property::Enabled(Computed::new(read))),
        }
    }
    fn instance(&mut self, id: ScopeId) -> &mut Instance {
        self.scopes.get_mut(&id).expect("missing scope")
    }

    fn check_content(in_action: bool, attributes: &rnkit_view::Attributes) {
        assert!(
            !in_action
                || !attributes
                    .native
                    .iter()
                    .any(|hook| matches!(hook, NativeHook::Pointer(_) | NativeHook::Pages(_))),
            "a button cannot hold another control"
        );
    }
    /// For a view whose only first properties are its attributes.
    fn attributes(&mut self, owner: ScopeId, view: ViewId, attributes: rnkit_view::Attributes) {
        let inset_pages = attributes.inset_pages;
        let hooks = self.paint(owner, view, attributes);
        if inset_pages {
            self.pages_mut().inset = Some(view);
        }
        self.configure(owner, view, hooks);
    }

    /// The closures of `with_native` see a view that already has what was declared for it.
    fn configure(&mut self, owner: ScopeId, view: ViewId, hooks: Vec<NativeHook>) {
        let mut slot = 0;
        for hook in hooks {
            let hook = match hook {
                NativeHook::Accessibility(props) => {
                    let Some(value) = props.finish() else {
                        continue;
                    };
                    value
                }
                other => other,
            };
            match hook {
                NativeHook::Accessibility(_) => unreachable!("resolved above"),
                NativeHook::Commands(receiver) => {
                    self.bind(owner, view, Property::Commands(receiver));
                    continue;
                }
                NativeHook::Motion(tracks) => {
                    slot = self.motion(owner, view, slot, *tracks);
                    continue;
                }
                NativeHook::Region(_) => unreachable!("region outside a stack"),
                NativeHook::ButtonRules(_) => {
                    unreachable!("button rules consumed before native hooks")
                }
                NativeHook::Slot(slot) => {
                    slot.set(Some(view));
                    continue;
                }
                NativeHook::Pages(content) => {
                    self.make_deck(owner, view, *content);
                    continue;
                }
                NativeHook::Pointer(input) => {
                    if let Some(spec) = input.target() {
                        self.renderer
                            .configure(view, slot, &rnkit_core::Hook::new(spec));
                        self.stats.writes += 1;
                        slot += 1;
                    }
                    self.pointers.insert(
                        view,
                        (
                            self.scopes[&owner].lifecycle.updater(),
                            rnkit_platform::PointerListener::subscribed(*input),
                        ),
                    );
                    continue;
                }
                NativeHook::Once(hook) => {
                    if let Some(action) = hook.get::<rnkit_platform::DrawerAction>() {
                        let toggle = action.0.clone();
                        self.buttons.insert(
                            view,
                            ButtonTarget {
                                drawer_close: false,
                                owner: self.scopes[&owner].lifecycle.updater(),
                                level: None,
                                enabled: true,
                                interaction: None,
                                press: Some(Box::new(move || toggle())),
                            },
                        );
                        continue;
                    }
                    if matches!(
                        hook.get::<rnkit_platform::DrawerInput>(),
                        Some(rnkit_platform::DrawerInput::Dismiss)
                    ) {
                        self.buttons
                            .get_mut(&view)
                            .expect("drawer close button")
                            .drawer_close = true;
                        if !cfg!(any(target_os = "android", rnkit_vm_guest)) {
                            continue;
                        }
                    }
                    self.renderer.configure(view, slot, &hook);
                    #[cfg(all(feature = "live", debug_assertions))]
                    look::configure(view, &hook);
                    self.stats.writes += 1;
                }
                NativeHook::Bound(read) => {
                    self.bind(owner, view, Property::Native(slot, Computed::new(read)));
                }
            }
            slot += 1;
        }
    }

    /// Returns the closures of `with_native`, which run after every other first property.
    fn paint(
        &mut self,
        owner: ScopeId,
        view: ViewId,
        mut attributes: rnkit_view::Attributes,
    ) -> Vec<NativeHook> {
        let hooks = std::mem::take(&mut attributes.native);
        match attributes.into_paint() {
            Some(Prop::Fixed(value)) => {
                self.renderer.set_paint(view, value);
                #[cfg(all(feature = "live", debug_assertions))]
                look::paint(view, value);
                self.stats.writes += 1;
            }
            Some(Prop::Dynamic(read)) => {
                self.bind(owner, view, Property::Paint(Computed::new(read)))
            }
            None => {}
        }
        hooks
    }

    fn text(&mut self, owner: ScopeId, view: ViewId, value: Prop<String>) {
        match value {
            Prop::Fixed(value) => {
                self.renderer.set_text(view, &value);
                #[cfg(all(feature = "live", debug_assertions))]
                look::text(view, &value);
                self.stats.writes += 1;
            }
            Prop::Dynamic(read) => self.bind(owner, view, Property::Text(Computed::new(read))),
        }
    }

    fn bind(&mut self, owner: ScopeId, view: ViewId, property: Property) {
        let id = self.ids.binding();
        if matches!(property, Property::Level(_))
            && let Some(level) = self.buttons.get_mut(&view).and_then(|b| b.level.as_mut())
        {
            level.binding = Some(id);
        }
        if matches!(property, Property::ButtonPaint(..)) {
            self.buttons.get_mut(&view).unwrap().interaction = Some(Box::new(Interaction {
                state: PressState::default(),
                notify: InteractionListener::Paint {
                    binding: id,
                    notify: self.notify.clone(),
                    motions: Vec::new(),
                },
            }));
        }
        if matches!(property, Property::Field(_)) {
            self.fields
                .insert(view, (self.scopes[&owner].lifecycle.updater(), id));
        }
        let notify = if matches!(property, Property::Commands(_) | Property::Scroll(_)) {
            // Share one callback across all request handles in this root.
            // Ordinary roots don't pay for a second notifier.
            let window = self.window();
            self.request_notify
                .get_or_insert_with(|| {
                    self.queue
                        .request_notifier_with(self.models.on_pending(window, &self.wake))
                })
                .clone()
        } else {
            self.notify.clone()
        };
        #[cfg(all(feature = "live", debug_assertions))]
        rnkit_inspect::binding(id, view, inspect::property(&property));
        let tracker = Tracker::new(id, notify);
        self.instance(owner).bindings.push(id);
        self.bindings.insert(
            id,
            Binding {
                view,
                tracker,
                property,
            },
        );
        self.refresh(id);
    }

    fn refresh(&mut self, id: BindingId) {
        if let Some(binding) = self.bindings.get_mut(&id) {
            if matches!(binding.property, Property::Region(_)) {
                self.update_region(id);
                return;
            }
            if let Property::Commands(receiver) = &binding.property {
                // Initial attachment subscribes without creating a native write.
                let pending = receiver.drain(&mut binding.tracker);
                debug_assert!(pending.is_empty());
                return;
            }
            self.stats.calculations += 1;
            let written = binding.refresh(&mut self.renderer, &mut self.buttons);
            #[cfg(all(feature = "live", debug_assertions))]
            rnkit_inspect::applied(id, written);
            if written {
                self.stats.writes += 1;
            }
        }
    }

    /// Deliver a user edit to the original control. A late event from a
    /// dismissed screen or a different window cannot update the replacement.
    pub fn edit(&mut self, view: ViewId, edit: Edit) -> bool {
        #[cfg(any(feature = "embedded", all(feature = "live", debug_assertions)))]
        if self.preview.as_ref().is_some_and(|vm| vm.active) {
            return self.preview_event(rnkit_platform::Event::Edit(view, edit));
        }

        if !self.routes.accepts(view) {
            return false;
        }
        let Some(&(ref scope, id)) = self.fields.get(&view) else {
            return false;
        };
        let Property::Field(editor) = &mut self.bindings.get_mut(&id).unwrap().property else {
            unreachable!()
        };
        #[cfg(all(feature = "live", debug_assertions))]
        let _input = rnkit_inspect::input(view, rnkit_inspect::Input::Edit);
        if scope.enter(|| {
            editor.receive(edit, |value| {
                #[cfg(all(feature = "live", debug_assertions))]
                look::text(view, value);
                self.renderer.received_text(view, value)
            })
        }) == Some(true)
        {
            (self.notify)(id);
        }
        self.flush();
        true
    }

    fn end_compositions(&mut self) {
        for (_, id) in self.fields.values() {
            if let Property::Field(editor) = &mut self.bindings.get_mut(id).unwrap().property
                && editor.cancel_composition()
            {
                (self.notify)(*id);
            }
        }
        self.flush();
    }

    /// Record a user-originated value before touching state. If the binding
    /// accepts it, reconciliation sends no write back to the originating control.
    pub fn adjust(&mut self, view: ViewId, value: u16) -> bool {
        #[cfg(any(feature = "embedded", all(feature = "live", debug_assertions)))]
        if self.preview.as_ref().is_some_and(|vm| vm.active) {
            return self.preview_event(rnkit_platform::Event::Adjust(view, value));
        }

        if !self.routes.accepts(view) {
            return false;
        }
        let Some((owner, target)) = self
            .buttons
            .get_mut(&view)
            .filter(|b| b.enabled)
            .and_then(|b| b.level.as_mut().map(|t| (&b.owner, t)))
        else {
            return false;
        };
        if target.spec.clamp(value) != value {
            return false;
        }
        if target.displayed == value {
            return true;
        }
        #[cfg(all(feature = "live", debug_assertions))]
        let _input = rnkit_inspect::input(view, rnkit_inspect::Input::Adjust);
        target.displayed = value;
        self.renderer.received_level(view, value);
        #[cfg(all(feature = "live", debug_assertions))]
        look::level(view, value);
        if let Some(id) = target.binding {
            let Property::Level(c) = &mut self.bindings.get_mut(&id).unwrap().property else {
                unreachable!()
            };
            c.remember(value);
            (self.notify)(id);
        }
        if let Some(f) = &target.change {
            owner.enter(|| f(value));
        }
        self.flush();
        true
    }

    pub fn scrolled(&mut self, view: ViewId, offset: u32, maximum: u32) -> bool {
        #[cfg(any(feature = "embedded", all(feature = "live", debug_assertions)))]
        if self.preview.as_ref().is_some_and(|vm| vm.active) {
            return self.preview_event(rnkit_platform::Event::Scroll(view, offset, maximum));
        }

        if !self.routes.accepts(view) {
            return false;
        }
        let Some((owner, events)) = self.scrolls.get_mut(&view) else {
            return false;
        };
        #[cfg(all(feature = "live", debug_assertions))]
        let _input = rnkit_inspect::input(view, rnkit_inspect::Input::Scroll);
        owner.enter(|| events.receive(offset, maximum));
        self.flush();
        true
    }

    /// A single native delivery. All historical positions are observed before
    /// the first render, including on high-frequency stylus input.
    pub fn pointer(
        &mut self,
        id: ViewId,
        samples: impl Into<rnkit_platform::PointerBatch>,
    ) -> bool {
        #[cfg(any(feature = "embedded", all(feature = "live", debug_assertions)))]
        if self.preview.as_ref().is_some_and(|vm| vm.active) {
            return self.preview_event(rnkit_platform::Event::Pointer(id, samples.into()));
        }

        if !self.routes.accepts(id) {
            return false;
        }
        let Some((owner, handler)) = self.pointers.get_mut(&id) else {
            return false;
        };
        #[cfg(all(feature = "live", debug_assertions))]
        let _input = rnkit_inspect::input(id, rnkit_inspect::Input::Pointer);
        if owner.enter(|| handler.receive(samples.into())) != Some(true) {
            return false;
        }
        if let Some(timer) = handler.next_timer() {
            self.renderer.perform(id, &rnkit_core::Hook::new(timer));
            self.stats.writes += 1;
        }
        self.flush();
        true
    }

    fn cancel_contacts(&mut self) {
        for (owner, handler) in self.pointers.values_mut() {
            owner.enter(|| handler.cancel());
        }
    }

    fn reset_interactions(&mut self) {
        self.cancel_contacts();
        for target in self.buttons.values_mut() {
            if let Some(i) = &mut target.interaction {
                target.owner.enter(|| i.set(PressState::default()));
            }
        }
        self.flush();
    }

    /// Native activation is independent of transient pointer and focus reports.
    pub fn interaction(&mut self, id: ViewId, change: PressChange) -> bool {
        #[cfg(any(feature = "embedded", all(feature = "live", debug_assertions)))]
        if self.preview.as_ref().is_some_and(|vm| vm.active) {
            return self.preview_event(rnkit_platform::Event::Interaction(id, change));
        }

        // The press comes before the finger leaves. A sheet that opens on it
        // covers the button, which would otherwise look held for good.
        let ends = matches!(
            change,
            PressChange::Up | PressChange::Leave | PressChange::Blur
        );
        if !ends && !self.routes.accepts(id) {
            return false;
        }
        let Some((owner, i)) = self
            .buttons
            .get_mut(&id)
            .filter(|b| b.enabled)
            .and_then(|b| b.interaction.as_mut().map(|i| (&b.owner, i)))
        else {
            return false;
        };
        #[cfg(all(feature = "live", debug_assertions))]
        let _input = rnkit_inspect::input(id, rnkit_inspect::Input::Interaction);
        let mut state = i.state;
        match change {
            PressChange::Down => state.pressed = true,
            PressChange::Up => state.pressed = false,
            PressChange::Enter => state.hovered = true,
            PressChange::Leave => state.hovered = false,
            PressChange::Focus => state.focused = true,
            PressChange::Blur => {
                state.focused = false;
                state.pressed = false;
            }
        }
        if owner.enter(|| i.set(state)) == Some(true) {
            self.flush();
        }
        true
    }

    /// Dispatch to the active control. Native single-line editors use
    /// the same action channel as buttons and navigation commands.
    pub fn press(&mut self, id: ViewId) -> bool {
        #[cfg(any(feature = "embedded", all(feature = "live", debug_assertions)))]
        if self.preview.as_ref().is_some_and(|vm| vm.active) {
            return self.preview_event(rnkit_platform::Event::Press(id));
        }

        // The packed and direct hosts use the presentation's unique id to
        // report a completed system dismissal on the existing action channel.
        if !self.routes.accepts(id) {
            return self.dismiss(id);
        }
        if self
            .routes
            .pages
            .as_ref()
            .is_some_and(|p| p.allows_back(id))
        {
            let popped = self.pop_page(id);
            if popped {
                self.flush()
            }
            return popped;
        }
        let Some(target) = self.buttons.get(&id) else {
            let Some((scope, binding)) = self.fields.get(&id) else {
                return false;
            };
            let Property::Field(editor) = &self.bindings[binding].property else {
                unreachable!()
            };
            #[cfg(all(feature = "live", debug_assertions))]
            let _input = rnkit_inspect::input(id, rnkit_inspect::Input::Press);
            if scope.enter(|| editor.submit()) != Some(true) {
                return false;
            }
            self.flush();
            return true;
        };
        if !target.enabled {
            return false;
        }
        let Some(action) = &target.press else {
            return false;
        };
        #[cfg(all(feature = "live", debug_assertions))]
        let _input = rnkit_inspect::input(id, rnkit_inspect::Input::Press);
        target.owner.enter(action);
        self.flush();
        true
    }

    /// Nested batches commit only at the outer boundary.
    pub fn batch<T>(&mut self, run: impl FnOnce(&mut Self) -> T) -> T {
        if self.batching {
            return run(self);
        }
        self.batching = true;
        let result = catch_unwind(AssertUnwindSafe(|| run(self)));
        self.batching = false;
        match result {
            Ok(value) => {
                self.flush();
                value
            }
            Err(payload) => resume_unwind(payload),
        }
    }

    pub fn flush(&mut self) {
        #[cfg(any(feature = "embedded", all(feature = "live", debug_assertions)))]
        if !self.batching && self.flush_preview() {
            return;
        }
        if self.batching {
            return;
        }
        self.models.clone().build(|| self.flush_window());
    }

    fn flush_window(&mut self) {
        if let Some(effects) = &mut self.effects {
            effects.start(self.models.reaction_batch());
        }
        loop {
            self.commit();
            if self.effects.is_none() {
                break;
            }
            let Some(id) = self.queue.pop_effect() else {
                break;
            };
            self.run_effect(id);
        }
        self.renderer.finish_updates();
    }

    #[inline]
    fn commit(&mut self) {
        loop {
            while let Some(id) = self.dismissals.pop() {
                self.detach(id);
            }
            // A departing subtree must not run pending property writes or
            // present a destination on the replacement's behalf.
            if let Some(id) = self.queue.pop_selector() {
                self.update_region(id);
                continue;
            }
            if let Some(action) = self.routes.router.take() {
                self.transition(action);
                continue;
            }
            if let Some(runs) = self.models.settle() {
                self.stats.calculations += runs;
                if let Some(id) = self.queue.pop_selector() {
                    self.update_region(id);
                    continue;
                }
            }
            while let Some(id) = self.queue.pop() {
                self.refresh(id);
            }
            self.models.flush_peers(self.window());
            // A peer can synchronously trigger a change back in this host.
            if !self.queue.has_updates() {
                break;
            }
        }
        let mut actions = Vec::new();
        // Only requests remain. Preserve the batch boundary if the host
        // synchronously queues more work while receiving a scroll.
        for _ in 0..self.queue.request_count() {
            let Some(id) = self.queue.pop_request() else {
                break;
            };
            let Some(binding) = self.bindings.get_mut(&id) else {
                continue;
            };
            if let Property::Commands(receiver) = &binding.property {
                let pending = receiver.drain(&mut binding.tracker);
                if self.routes.accepts(binding.view) {
                    actions.extend(
                        pending
                            .into_iter()
                            .map(|(order, command)| (order, binding.view, command)),
                    );
                }
            } else {
                self.refresh(id);
            }
        }
        // Interleaved calls on several inputs must keep their original order.
        actions.sort_unstable_by_key(|(order, ..)| *order);
        for (_, view, command) in actions {
            let field = self.fields.get(&view).map(|(_, id)| *id);
            let command = if let Some(id) = field
                && let Property::Field(editor) = &mut self.bindings.get_mut(&id).unwrap().property
            {
                match editor.command(command) {
                    Some(command) => command,
                    None => continue,
                }
            } else {
                command
            };
            #[cfg(all(feature = "live", debug_assertions))]
            rnkit_inspect::command(view);
            self.renderer.perform(view, &command);
            self.stats.writes += 1;
        }
    }

    /// Replace a native observer without rebuilding any surviving screens.
    pub fn replace_window_source(&mut self, source: Option<rnkit_renderer::WindowSource>) {
        #[cfg(any(feature = "embedded", all(feature = "live", debug_assertions)))]
        if self.preview.as_ref().is_some_and(|vm| vm.active) {
            self.replace_preview(source);
            return;
        }
        if let Some(context) = self.models.get_provider::<rnkit_view::WindowContext>() {
            context.replace(source);
            self.flush();
        }
    }
    pub fn unmount(&mut self) {
        #[cfg(feature = "embedded")]
        self.startup.take();
        #[cfg(any(feature = "embedded", all(feature = "live", debug_assertions)))]
        if let Some(vm) = self.preview.take()
            && vm.active
        {
            vm.session.borrow_mut().close(&mut self.renderer);
        }
        // The initial guest may still be in transit. There is no native
        // scope to close in that case.
        #[cfg(all(feature = "live", debug_assertions))]
        if self.root.is_none() && self.live.take().is_some() {
            rnkit_inspect::closed(self.window());
        }
        if let Some(root) = self.root {
            self.unmount_scope(root);
        }
    }

    pub fn unmount_scope(&mut self, id: ScopeId) -> bool {
        // A tab root or an inactive page must never be removed from underneath
        // its retained history. Normal parent teardown drops the entire tree.
        if let Some(page) = self.routes.pages.as_ref().and_then(|p| p.root_for(id)) {
            let popped = self.pop_page(page);
            if popped {
                self.flush();
            }
            return popped;
        }
        let removed = self.detach(id);
        if removed {
            self.flush();
        }
        removed
    }

    fn detach(&mut self, id: ScopeId) -> bool {
        self.leaving_page(id);
        let Some(scope) = self.scopes.get(&id) else {
            return false;
        };
        if let Some(parent) = scope.info.parent {
            self.instance(parent)
                .items
                .retain(|item| !matches!(item,Item::Child(child) if *child==id));
        } else {
            self.root = None;
        }
        self.remove_tree(id);
        self.refresh_back();
        if self.root.is_none() {
            #[cfg(all(feature = "live", debug_assertions))]
            {
                self.live = None;
                rnkit_inspect::closed(self.window());
            }
            // Dispose hooks in a row may have changed the parent.
            let previous = std::mem::take(&mut self.models);
            self.effects = None;
            previous.flush_peers(self.window());
        }
        self.queue.retain(|id| {
            self.bindings.contains_key(&id)
                || self.effects.as_ref().is_some_and(|list| list.contains(id))
        });
        true
    }

    fn remove_tree(&mut self, id: ScopeId) {
        let scope = self.scopes.remove(&id).expect("missing scope");
        for binding in scope.bindings {
            self.bindings.remove(&binding);
        }
        for item in scope.items.into_iter().rev() {
            match item {
                Item::Child(child) => self.remove_tree(child),
                Item::Region(binding) => self.remove_region(binding),
                Item::Effect(binding) => self
                    .effects
                    .as_mut()
                    .expect("effect registry")
                    .remove(binding),
                Item::View(view) => {
                    self.buttons.remove(&view);
                    self.fields.remove(&view);
                    self.scrolls.remove(&view);
                    if let Some((owner, mut listener)) = self.pointers.remove(&view) {
                        // A native subtree can disappear before the OS sends Up.
                        // Notify while the owning scope and its state still exist.
                        owner.enter(|| listener.cancel());
                    }
                    self.routes.removed(view);
                    self.renderer.remove(view);
                    #[cfg(all(feature = "live", debug_assertions))]
                    rnkit_inspect::removed(view);

                    self.stats.removed += 1;
                }
            }
        }
        #[cfg(all(feature = "live", debug_assertions))]
        rnkit_inspect::disposed(id);
        // Fields drop in declaration order, after all children are gone.
    }
}

impl<R: Renderer> Drop for Runtime<R> {
    fn drop(&mut self) {
        self.unmount();
    }
}

mod controls;
pub use controls::ControlHosts;
mod connection;
pub use connection::Connections;

#[cfg(all(feature = "live", debug_assertions, target_os = "android"))]
pub use rnkit_live::set_cache as set_live_cache;
