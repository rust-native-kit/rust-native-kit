windows_core::imp::define_winrt_interface!(
    IPushNotificationChannel,
    IPushNotificationChannel_Vtbl,
    0xda28bbcb_7695_5d38_af82_f30b72fef1f6,
    b"Microsoft.Windows.PushNotifications.IPushNotificationChannel"
);
#[repr(C)]
#[doc(hidden)]
pub struct IPushNotificationChannel_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Uri: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ExpirationTime: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut windows_time::DateTime,
    ) -> windows_core::HRESULT,
    pub Close: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPushNotificationCreateChannelResult,
    IPushNotificationCreateChannelResult_Vtbl,
    0x4df3717f_5d33_56e9_b381_1b350c95722e,
    b"Microsoft.Windows.PushNotifications.IPushNotificationCreateChannelResult"
);
#[repr(C)]
#[doc(hidden)]
pub struct IPushNotificationCreateChannelResult_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Channel: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ExtendedError: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut windows_core::HRESULT,
    ) -> windows_core::HRESULT,
    pub Status: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut PushNotificationChannelStatus,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPushNotificationManager,
    IPushNotificationManager_Vtbl,
    0x902f4aba_ff63_5dfe_a88f_15cc6bed55ff,
    b"Microsoft.Windows.PushNotifications.IPushNotificationManager"
);
#[repr(C)]
#[doc(hidden)]
pub struct IPushNotificationManager_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Register: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    pub Unregister: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    pub UnregisterAll: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    pub CreateChannelAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        windows_core::GUID,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub PushReceived: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemovePushReceived:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPushNotificationManagerStatics,
    IPushNotificationManagerStatics_Vtbl,
    0x71329470_1b55_58dc_a00c_68c26f2d8bd9,
    b"Microsoft.Windows.PushNotifications.IPushNotificationManagerStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct IPushNotificationManagerStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub IsSupported:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub Default: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPushNotificationReceivedEventArgs,
    IPushNotificationReceivedEventArgs_Vtbl,
    0xfbd4ec53_bb83_5495_8777_d3cf13e4299c,
    b"Microsoft.Windows.PushNotifications.IPushNotificationReceivedEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct IPushNotificationReceivedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Payload: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut u32,
        *mut *mut u8,
    ) -> windows_core::HRESULT,
    #[cfg(feature = "ApplicationModel_Background")]
    pub GetDeferral: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "ApplicationModel_Background"))]
    GetDeferral: usize,
    #[cfg(feature = "ApplicationModel_Background")]
    pub Canceled: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "ApplicationModel_Background"))]
    Canceled: usize,
    pub RemoveCanceled:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PushNotificationChannel(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    PushNotificationChannel,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl PushNotificationChannel {
    pub fn Uri(&self) -> windows_core::Result<super::super::super::Windows::Foundation::Uri> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Uri)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn ExpirationTime(&self) -> windows_core::Result<windows_time::DateTime> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ExpirationTime)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Close(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).Close)(windows_core::Interface::as_raw(self))
                .ok()
        }
    }
}
impl windows_core::RuntimeType for PushNotificationChannel {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IPushNotificationChannel>();
}
unsafe impl windows_core::Interface for PushNotificationChannel {
    type Vtable = <IPushNotificationChannel as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IPushNotificationChannel as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for PushNotificationChannel {
    const NAME: &'static str = "Microsoft.Windows.PushNotifications.PushNotificationChannel";
}
unsafe impl Send for PushNotificationChannel {}
unsafe impl Sync for PushNotificationChannel {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct PushNotificationChannelStatus(pub i32);
impl PushNotificationChannelStatus {
    pub const InProgress: Self = Self(0);
    pub const InProgressRetry: Self = Self(1);
    pub const CompletedSuccess: Self = Self(2);
    pub const CompletedFailure: Self = Self(3);
}
impl windows_core::imp::TypeKind for PushNotificationChannelStatus {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for PushNotificationChannelStatus {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Windows.PushNotifications.PushNotificationChannelStatus;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Windows.PushNotifications.PushNotificationChannelStatus",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PushNotificationCreateChannelResult(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    PushNotificationCreateChannelResult,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl PushNotificationCreateChannelResult {
    pub fn Channel(&self) -> windows_core::Result<PushNotificationChannel> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Channel)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn ExtendedError(&self) -> windows_core::Result<windows_core::HRESULT> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ExtendedError)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Status(&self) -> windows_core::Result<PushNotificationChannelStatus> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Status)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
impl windows_core::RuntimeType for PushNotificationCreateChannelResult {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IPushNotificationCreateChannelResult>();
}
unsafe impl windows_core::Interface for PushNotificationCreateChannelResult {
    type Vtable = <IPushNotificationCreateChannelResult as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <IPushNotificationCreateChannelResult as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for PushNotificationCreateChannelResult {
    const NAME: &'static str =
        "Microsoft.Windows.PushNotifications.PushNotificationCreateChannelResult";
}
unsafe impl Send for PushNotificationCreateChannelResult {}
unsafe impl Sync for PushNotificationCreateChannelResult {}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct PushNotificationCreateChannelStatus {
    pub status: PushNotificationChannelStatus,
    pub extendedError: windows_core::HRESULT,
    pub retryCount: u32,
}
impl windows_core::imp::TypeKind for PushNotificationCreateChannelStatus {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for PushNotificationCreateChannelStatus {
    const SIGNATURE : windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice (b"struct(Microsoft.Windows.PushNotifications.PushNotificationCreateChannelStatus;enum(Microsoft.Windows.PushNotifications.PushNotificationChannelStatus;i4);struct(Windows.Foundation.HResult;i4);u4)") ;
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Windows.PushNotifications.PushNotificationCreateChannelStatus",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PushNotificationManager(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    PushNotificationManager,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl PushNotificationManager {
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
    pub fn CreateChannelAsync(
        &self,
        remoteid: windows_core::GUID,
    ) -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<
            PushNotificationCreateChannelResult,
            PushNotificationCreateChannelStatus,
        >,
    > {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateChannelAsync)(
                windows_core::Interface::as_raw(self),
                remoteid,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn PushReceived<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<PushNotificationReceivedEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            PushNotificationReceivedEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).PushReceived)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemovePushReceived,
            ))
        }
    }
    pub fn IsSupported() -> windows_core::Result<bool> {
        Self::IPushNotificationManagerStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).IsSupported)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub fn Default() -> windows_core::Result<Self> {
        Self::IPushNotificationManagerStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Default)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    fn IPushNotificationManagerStatics<
        R,
        F: FnOnce(&IPushNotificationManagerStatics) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            PushNotificationManager,
            IPushNotificationManagerStatics,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for PushNotificationManager {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IPushNotificationManager>();
}
unsafe impl windows_core::Interface for PushNotificationManager {
    type Vtable = <IPushNotificationManager as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IPushNotificationManager as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for PushNotificationManager {
    const NAME: &'static str = "Microsoft.Windows.PushNotifications.PushNotificationManager";
}
unsafe impl Send for PushNotificationManager {}
unsafe impl Sync for PushNotificationManager {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PushNotificationReceivedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    PushNotificationReceivedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl PushNotificationReceivedEventArgs {
    pub fn Payload(&self) -> windows_core::Result<windows_core::Array<u8>> {
        unsafe {
            let mut result__ = core::ptr::null_mut();
            let mut result_size__ = 0;
            (windows_core::Interface::vtable(self).Payload)(
                windows_core::Interface::as_raw(self),
                &mut result_size__,
                &mut result__,
            )
            .map(|| windows_core::Array::<u8>::from_raw_parts(result__.cast(), result_size__))
        }
    }
    #[cfg(feature = "ApplicationModel_Background")]
    pub fn GetDeferral(
        &self,
    ) -> windows_core::Result<
        super::super::super::Windows::ApplicationModel::Background::BackgroundTaskDeferral,
    > {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetDeferral)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    #[cfg(feature = "ApplicationModel_Background")]    pub fn Canceled < F , > (& self , handler : F ,) -> windows_core::Result < windows_core::EventRevoker > where F : Fn (windows_core::Ref < super::super::super::Windows::ApplicationModel::Background::IBackgroundTaskInstance > , super::super::super::Windows::ApplicationModel::Background::BackgroundTaskCancellationReason) + Send + Sync + 'static ,{
        let handler = < super::super::super::Windows::ApplicationModel::Background::BackgroundTaskCanceledEventHandler >::new (move | a0 , a1 | { handler (a0 , a1) ; Ok (()) }) ;
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).Canceled)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveCanceled,
            ))
        }
    }
}
impl windows_core::RuntimeType for PushNotificationReceivedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IPushNotificationReceivedEventArgs>();
}
unsafe impl windows_core::Interface for PushNotificationReceivedEventArgs {
    type Vtable = <IPushNotificationReceivedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <IPushNotificationReceivedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for PushNotificationReceivedEventArgs {
    const NAME: &'static str =
        "Microsoft.Windows.PushNotifications.PushNotificationReceivedEventArgs";
}
unsafe impl Send for PushNotificationReceivedEventArgs {}
unsafe impl Sync for PushNotificationReceivedEventArgs {}
