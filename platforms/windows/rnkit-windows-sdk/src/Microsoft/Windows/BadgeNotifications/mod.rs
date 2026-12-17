#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct BadgeNotificationGlyph(pub i32);
impl BadgeNotificationGlyph {
    pub const None: Self = Self(0);
    pub const Activity: Self = Self(1);
    pub const Alarm: Self = Self(2);
    pub const Alert: Self = Self(3);
    pub const Attention: Self = Self(4);
    pub const Available: Self = Self(5);
    pub const Away: Self = Self(6);
    pub const Busy: Self = Self(7);
    pub const Error: Self = Self(8);
    pub const NewMessage: Self = Self(9);
    pub const Paused: Self = Self(10);
    pub const Playing: Self = Self(11);
    pub const Unavailable: Self = Self(12);
}
impl windows_core::imp::TypeKind for BadgeNotificationGlyph {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for BadgeNotificationGlyph {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Windows.BadgeNotifications.BadgeNotificationGlyph;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Windows.BadgeNotifications.BadgeNotificationGlyph",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BadgeNotificationManager(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    BadgeNotificationManager,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl BadgeNotificationManager {
    pub fn SetBadgeAsCount(&self, notificationcount: u32) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetBadgeAsCount)(
                windows_core::Interface::as_raw(self),
                notificationcount,
            )
            .ok()
        }
    }
    pub fn SetBadgeAsGlyph(&self, glyphvalue: BadgeNotificationGlyph) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetBadgeAsGlyph)(
                windows_core::Interface::as_raw(self),
                glyphvalue,
            )
            .ok()
        }
    }
    pub fn ClearBadge(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).ClearBadge)(windows_core::Interface::as_raw(
                self,
            ))
            .ok()
        }
    }
    pub fn Current() -> windows_core::Result<Self> {
        Self::IBadgeNotificationManagerStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Current)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    fn IBadgeNotificationManagerStatics<
        R,
        F: FnOnce(&IBadgeNotificationManagerStatics) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            BadgeNotificationManager,
            IBadgeNotificationManagerStatics,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for BadgeNotificationManager {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IBadgeNotificationManager>();
}
unsafe impl windows_core::Interface for BadgeNotificationManager {
    type Vtable = <IBadgeNotificationManager as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IBadgeNotificationManager as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for BadgeNotificationManager {
    const NAME: &'static str = "Microsoft.Windows.BadgeNotifications.BadgeNotificationManager";
}
unsafe impl Send for BadgeNotificationManager {}
unsafe impl Sync for BadgeNotificationManager {}
windows_core::imp::define_winrt_interface!(
    IBadgeNotificationManager,
    IBadgeNotificationManager_Vtbl,
    0x11cb6e8f_11ca_53f8_80f6_5330d44ba908,
    b"Microsoft.Windows.BadgeNotifications.IBadgeNotificationManager"
);
#[repr(C)]
#[doc(hidden)]
pub struct IBadgeNotificationManager_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub SetBadgeAsCount:
        unsafe extern "system" fn(*mut core::ffi::c_void, u32) -> windows_core::HRESULT,
    pub SetBadgeAsGlyph: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        BadgeNotificationGlyph,
    ) -> windows_core::HRESULT,
    pub ClearBadge: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IBadgeNotificationManagerStatics,
    IBadgeNotificationManagerStatics_Vtbl,
    0xa6e71616_7c9f_5d22_ad1c_f4ab874087b5,
    b"Microsoft.Windows.BadgeNotifications.IBadgeNotificationManagerStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct IBadgeNotificationManagerStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Current: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
