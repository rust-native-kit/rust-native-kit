//! Platform-neutral data for a host-owned tab controller. Only identifiers,
//! strings and value types cross the guest boundary.
#[derive(Clone, Debug)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub enum Bars {
    Install {
        token: u64,
        tabs: Vec<(String, String, String)>,
        actions: Vec<(String, String)>,
        initial: usize,
        tint: [u8; 3],
        dark: Option<bool>,
        fixed_header: bool,
        haptics: bool,
    },
    Select(usize),
    Icon(usize, String),
    Transition(bool),
}
impl Bars {
    pub fn valid(&self) -> bool {
        let valid = |s: &str| s.len() <= 4096 && !s.contains('\0');
        match self {
            Self::Install {
                tabs,
                actions,
                initial,
                ..
            } => {
                *initial < tabs.len()
                    && tabs.len() <= 256
                    && actions.len() <= 256
                    && tabs
                        .iter()
                        .all(|(a, b, c)| valid(a) && valid(b) && valid(c))
                    && actions.iter().all(|(a, b)| valid(a) && valid(b))
            }
            Self::Select(index) => *index < 256,
            Self::Icon(index, s) => *index < 256 && valid(s),
            Self::Transition(_) => true,
        }
    }
}
#[cfg(rnkit_vm_guest)]
pub mod guest {
    type Action = Box<dyn Fn(usize, Option<usize>)>;
    thread_local! {
        static SYSTEM:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};
        pub static ACTIONS:crate::Registry<Action>=crate::Registry::default();
    }
    pub fn enable() {
        SYSTEM.set(true);
    }
    pub fn enabled() -> bool {
        SYSTEM.get()
    }
}
