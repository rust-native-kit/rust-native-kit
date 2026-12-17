#[cfg(feature = "Windows_AppNotifications_Builder")]
pub mod Builder;
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AppNotification(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    AppNotification,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl AppNotification {
    pub fn Tag(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Tag)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SetTag(&self, value: &windows_core::HSTRING) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetTag)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(value),
            )
            .ok()
        }
    }
    pub fn Group(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Group)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SetGroup(&self, value: &windows_core::HSTRING) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetGroup)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(value),
            )
            .ok()
        }
    }
    pub fn Id(&self) -> windows_core::Result<u32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Id)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Payload(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Payload)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Progress(&self) -> windows_core::Result<AppNotificationProgressData> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Progress)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn SetProgress<P0>(&self, value: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<AppNotificationProgressData>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetProgress)(
                windows_core::Interface::as_raw(self),
                value.param().abi(),
            )
            .ok()
        }
    }
    pub fn Expiration(&self) -> windows_core::Result<windows_time::DateTime> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Expiration)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetExpiration(&self, value: windows_time::DateTime) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetExpiration)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn ExpiresOnReboot(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ExpiresOnReboot)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetExpiresOnReboot(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetExpiresOnReboot)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn Priority(&self) -> windows_core::Result<AppNotificationPriority> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Priority)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetPriority(&self, value: AppNotificationPriority) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetPriority)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn SuppressDisplay(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).SuppressDisplay)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetSuppressDisplay(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetSuppressDisplay)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn CreateInstance(payload: &windows_core::HSTRING) -> windows_core::Result<Self> {
        Self::IAppNotificationFactory(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateInstance)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(payload),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    fn IAppNotificationFactory<
        R,
        F: FnOnce(&IAppNotificationFactory) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<AppNotification, IAppNotificationFactory> =
            windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for AppNotification {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IAppNotification>();
}
unsafe impl windows_core::Interface for AppNotification {
    type Vtable = <IAppNotification as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IAppNotification as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for AppNotification {
    const NAME: &'static str = "Microsoft.Windows.AppNotifications.AppNotification";
}
unsafe impl Send for AppNotification {}
unsafe impl Sync for AppNotification {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AppNotificationActivatedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    AppNotificationActivatedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl AppNotificationActivatedEventArgs {
    pub fn Argument(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Argument)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn UserInput(
        &self,
    ) -> windows_core::Result<windows_collections::IMap<windows_core::HSTRING, windows_core::HSTRING>>
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).UserInput)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Arguments(
        &self,
    ) -> windows_core::Result<windows_collections::IMap<windows_core::HSTRING, windows_core::HSTRING>>
    {
        let this = &windows_core::Interface::cast::<IAppNotificationActivatedEventArgs2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Arguments)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
impl windows_core::RuntimeType for AppNotificationActivatedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IAppNotificationActivatedEventArgs>();
}
unsafe impl windows_core::Interface for AppNotificationActivatedEventArgs {
    type Vtable = <IAppNotificationActivatedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <IAppNotificationActivatedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for AppNotificationActivatedEventArgs {
    const NAME: &'static str =
        "Microsoft.Windows.AppNotifications.AppNotificationActivatedEventArgs";
}
unsafe impl Send for AppNotificationActivatedEventArgs {}
unsafe impl Sync for AppNotificationActivatedEventArgs {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AppNotificationManager(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    AppNotificationManager,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl AppNotificationManager {
    pub fn Register(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).Register)(windows_core::Interface::as_raw(self))
                .ok()
        }
    }
    pub fn Unregister(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).Unregister)(windows_core::Interface::as_raw(
                self,
            ))
            .ok()
        }
    }
    pub fn UnregisterAll(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).UnregisterAll)(windows_core::Interface::as_raw(
                self,
            ))
            .ok()
        }
    }
    pub fn NotificationInvoked<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<AppNotificationActivatedEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            AppNotificationActivatedEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).NotificationInvoked)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveNotificationInvoked,
            ))
        }
    }
    pub fn Show<P0>(&self, notification: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<AppNotification>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).Show)(
                windows_core::Interface::as_raw(self),
                notification.param().abi(),
            )
            .ok()
        }
    }
    pub fn UpdateAsync<P0>(
        &self,
        data: P0,
        tag: &windows_core::HSTRING,
        group: &windows_core::HSTRING,
    ) -> windows_core::Result<windows_future::IAsyncOperation<AppNotificationProgressResult>>
    where
        P0: windows_core::Param<AppNotificationProgressData>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).UpdateAsync)(
                windows_core::Interface::as_raw(self),
                data.param().abi(),
                core::mem::transmute_copy(tag),
                core::mem::transmute_copy(group),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn UpdateAsync2<P0>(
        &self,
        data: P0,
        tag: &windows_core::HSTRING,
    ) -> windows_core::Result<windows_future::IAsyncOperation<AppNotificationProgressResult>>
    where
        P0: windows_core::Param<AppNotificationProgressData>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).UpdateAsync2)(
                windows_core::Interface::as_raw(self),
                data.param().abi(),
                core::mem::transmute_copy(tag),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Setting(&self) -> windows_core::Result<AppNotificationSetting> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Setting)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn RemoveByIdAsync(
        &self,
        notificationid: u32,
    ) -> windows_core::Result<windows_future::IAsyncAction> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).RemoveByIdAsync)(
                windows_core::Interface::as_raw(self),
                notificationid,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn RemoveByTagAsync(
        &self,
        tag: &windows_core::HSTRING,
    ) -> windows_core::Result<windows_future::IAsyncAction> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).RemoveByTagAsync)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(tag),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn RemoveByTagAndGroupAsync(
        &self,
        tag: &windows_core::HSTRING,
        group: &windows_core::HSTRING,
    ) -> windows_core::Result<windows_future::IAsyncAction> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).RemoveByTagAndGroupAsync)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(tag),
                core::mem::transmute_copy(group),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn RemoveByGroupAsync(
        &self,
        group: &windows_core::HSTRING,
    ) -> windows_core::Result<windows_future::IAsyncAction> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).RemoveByGroupAsync)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(group),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn RemoveAllAsync(&self) -> windows_core::Result<windows_future::IAsyncAction> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).RemoveAllAsync)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn GetAllAsync(
        &self,
    ) -> windows_core::Result<
        windows_future::IAsyncOperation<windows_collections::IVector<AppNotification>>,
    > {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetAllAsync)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Register2<P1>(
        &self,
        displayname: &windows_core::HSTRING,
        iconuri: P1,
    ) -> windows_core::Result<()>
    where
        P1: windows_core::Param<super::super::super::Windows::Foundation::Uri>,
    {
        let this = &windows_core::Interface::cast::<IAppNotificationManager2>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).Register)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(displayname),
                iconuri.param().abi(),
            )
            .ok()
        }
    }
    pub fn Default() -> windows_core::Result<Self> {
        Self::IAppNotificationManagerStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Default)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub fn IsSupported() -> windows_core::Result<bool> {
        Self::IAppNotificationManagerStatics2(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).IsSupported)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    fn IAppNotificationManagerStatics<
        R,
        F: FnOnce(&IAppNotificationManagerStatics) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            AppNotificationManager,
            IAppNotificationManagerStatics,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    fn IAppNotificationManagerStatics2<
        R,
        F: FnOnce(&IAppNotificationManagerStatics2) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            AppNotificationManager,
            IAppNotificationManagerStatics2,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for AppNotificationManager {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IAppNotificationManager>();
}
unsafe impl windows_core::Interface for AppNotificationManager {
    type Vtable = <IAppNotificationManager as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IAppNotificationManager as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for AppNotificationManager {
    const NAME: &'static str = "Microsoft.Windows.AppNotifications.AppNotificationManager";
}
unsafe impl Send for AppNotificationManager {}
unsafe impl Sync for AppNotificationManager {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct AppNotificationPriority(pub i32);
impl AppNotificationPriority {
    pub const Default: Self = Self(0);
    pub const High: Self = Self(1);
}
impl windows_core::imp::TypeKind for AppNotificationPriority {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for AppNotificationPriority {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Windows.AppNotifications.AppNotificationPriority;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Windows.AppNotifications.AppNotificationPriority",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AppNotificationProgressData(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    AppNotificationProgressData,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl AppNotificationProgressData {
    pub fn SequenceNumber(&self) -> windows_core::Result<u32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).SequenceNumber)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetSequenceNumber(&self, value: u32) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetSequenceNumber)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn Title(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Title)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SetTitle(&self, value: &windows_core::HSTRING) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetTitle)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(value),
            )
            .ok()
        }
    }
    pub fn Value(&self) -> windows_core::Result<f64> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Value)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetValue(&self, value: f64) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetValue)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn ValueStringOverride(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ValueStringOverride)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SetValueStringOverride(
        &self,
        value: &windows_core::HSTRING,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetValueStringOverride)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(value),
            )
            .ok()
        }
    }
    pub fn Status(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Status)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SetStatus(&self, value: &windows_core::HSTRING) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetStatus)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(value),
            )
            .ok()
        }
    }
    pub fn CreateInstance(sequencenumber: u32) -> windows_core::Result<Self> {
        Self::IAppNotificationProgressDataFactory(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateInstance)(
                windows_core::Interface::as_raw(this),
                sequencenumber,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    fn IAppNotificationProgressDataFactory<
        R,
        F: FnOnce(&IAppNotificationProgressDataFactory) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            AppNotificationProgressData,
            IAppNotificationProgressDataFactory,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for AppNotificationProgressData {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IAppNotificationProgressData>();
}
unsafe impl windows_core::Interface for AppNotificationProgressData {
    type Vtable = <IAppNotificationProgressData as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IAppNotificationProgressData as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for AppNotificationProgressData {
    const NAME: &'static str = "Microsoft.Windows.AppNotifications.AppNotificationProgressData";
}
unsafe impl Send for AppNotificationProgressData {}
unsafe impl Sync for AppNotificationProgressData {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct AppNotificationProgressResult(pub i32);
impl AppNotificationProgressResult {
    pub const Succeeded: Self = Self(0);
    pub const AppNotificationNotFound: Self = Self(1);
    pub const Unsupported: Self = Self(2);
}
impl windows_core::imp::TypeKind for AppNotificationProgressResult {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for AppNotificationProgressResult {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Windows.AppNotifications.AppNotificationProgressResult;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Windows.AppNotifications.AppNotificationProgressResult",
    );
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct AppNotificationSetting(pub i32);
impl AppNotificationSetting {
    pub const Enabled: Self = Self(0);
    pub const DisabledForApplication: Self = Self(1);
    pub const DisabledForUser: Self = Self(2);
    pub const DisabledByGroupPolicy: Self = Self(3);
    pub const DisabledByManifest: Self = Self(4);
    pub const Unsupported: Self = Self(5);
}
impl windows_core::imp::TypeKind for AppNotificationSetting {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for AppNotificationSetting {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Windows.AppNotifications.AppNotificationSetting;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Windows.AppNotifications.AppNotificationSetting",
    );
}
windows_core::imp::define_winrt_interface!(
    IAppNotification,
    IAppNotification_Vtbl,
    0x373a6917_4116_5657_936a_15f99afdd667,
    b"Microsoft.Windows.AppNotifications.IAppNotification"
);
#[repr(C)]
#[doc(hidden)]
pub struct IAppNotification_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Tag: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetTag: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Group: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetGroup: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Id: unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
    pub Payload: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Progress: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetProgress: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Expiration: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut windows_time::DateTime,
    ) -> windows_core::HRESULT,
    pub SetExpiration: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        windows_time::DateTime,
    ) -> windows_core::HRESULT,
    pub ExpiresOnReboot:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetExpiresOnReboot:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub Priority: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut AppNotificationPriority,
    ) -> windows_core::HRESULT,
    pub SetPriority: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        AppNotificationPriority,
    ) -> windows_core::HRESULT,
    pub SuppressDisplay:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetSuppressDisplay:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IAppNotificationActivatedEventArgs,
    IAppNotificationActivatedEventArgs_Vtbl,
    0x7a8afaf9_31cb_51d5_82be_db6bd5878b77,
    b"Microsoft.Windows.AppNotifications.IAppNotificationActivatedEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct IAppNotificationActivatedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Argument: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub UserInput: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IAppNotificationActivatedEventArgs2,
    IAppNotificationActivatedEventArgs2_Vtbl,
    0x52c06b9b_2c50_5037_9416_a3be47b9d5bd,
    b"Microsoft.Windows.AppNotifications.IAppNotificationActivatedEventArgs2"
);
#[repr(C)]
#[doc(hidden)]
pub struct IAppNotificationActivatedEventArgs2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Arguments: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IAppNotificationFactory,
    IAppNotificationFactory_Vtbl,
    0x9ffee485_184a_5c65_87a9_c1d94469dbe7,
    b"Microsoft.Windows.AppNotifications.IAppNotificationFactory"
);
#[repr(C)]
#[doc(hidden)]
pub struct IAppNotificationFactory_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CreateInstance: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IAppNotificationManager,
    IAppNotificationManager_Vtbl,
    0x55129688_b4bd_550b_ae6b_c24061954d91,
    b"Microsoft.Windows.AppNotifications.IAppNotificationManager"
);
#[repr(C)]
#[doc(hidden)]
pub struct IAppNotificationManager_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Register: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    pub Unregister: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    pub UnregisterAll: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    pub NotificationInvoked: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveNotificationInvoked:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub Show: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub UpdateAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub UpdateAsync2: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Setting: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut AppNotificationSetting,
    ) -> windows_core::HRESULT,
    pub RemoveByIdAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        u32,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub RemoveByTagAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub RemoveByTagAndGroupAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub RemoveByGroupAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub RemoveAllAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetAllAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IAppNotificationManager2,
    IAppNotificationManager2_Vtbl,
    0x38ba268d_e0c7_522e_a79d_8a29dcdd7135,
    b"Microsoft.Windows.AppNotifications.IAppNotificationManager2"
);
#[repr(C)]
#[doc(hidden)]
pub struct IAppNotificationManager2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Register: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IAppNotificationManagerStatics,
    IAppNotificationManagerStatics_Vtbl,
    0x6cfc0d8d_84a3_5592_b4c6_e3e7e7c680e4,
    b"Microsoft.Windows.AppNotifications.IAppNotificationManagerStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct IAppNotificationManagerStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Default: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IAppNotificationManagerStatics2,
    IAppNotificationManagerStatics2_Vtbl,
    0x6eb42a35_e82f_5732_98f1_129705602f2e,
    b"Microsoft.Windows.AppNotifications.IAppNotificationManagerStatics2"
);
#[repr(C)]
#[doc(hidden)]
pub struct IAppNotificationManagerStatics2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub IsSupported:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IAppNotificationProgressData,
    IAppNotificationProgressData_Vtbl,
    0x4debfac0_809d_55cb_b879_924821876b97,
    b"Microsoft.Windows.AppNotifications.IAppNotificationProgressData"
);
#[repr(C)]
#[doc(hidden)]
pub struct IAppNotificationProgressData_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub SequenceNumber:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
    pub SetSequenceNumber:
        unsafe extern "system" fn(*mut core::ffi::c_void, u32) -> windows_core::HRESULT,
    pub Title: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetTitle: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Value: unsafe extern "system" fn(*mut core::ffi::c_void, *mut f64) -> windows_core::HRESULT,
    pub SetValue: unsafe extern "system" fn(*mut core::ffi::c_void, f64) -> windows_core::HRESULT,
    pub ValueStringOverride: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetValueStringOverride: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Status: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetStatus: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IAppNotificationProgressDataFactory,
    IAppNotificationProgressDataFactory_Vtbl,
    0xc08e4a0f_3a75_55d6_8c3e_14f03ae46046,
    b"Microsoft.Windows.AppNotifications.IAppNotificationProgressDataFactory"
);
#[repr(C)]
#[doc(hidden)]
pub struct IAppNotificationProgressDataFactory_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CreateInstance: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        u32,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
