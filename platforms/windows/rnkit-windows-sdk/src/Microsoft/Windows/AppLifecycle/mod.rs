pub struct ActivationRegistrationManager;
impl ActivationRegistrationManager {
    pub fn RegisterForFileTypeActivation(
        supportedfiletypes: &[windows_core::HSTRING],
        logo: &windows_core::HSTRING,
        displayname: &windows_core::HSTRING,
        supportedverbs: &[windows_core::HSTRING],
        exepath: &windows_core::HSTRING,
    ) -> windows_core::Result<()> {
        Self::IActivationRegistrationManagerStatics(|this| unsafe {
            (windows_core::Interface::vtable(this).RegisterForFileTypeActivation)(
                windows_core::Interface::as_raw(this),
                supportedfiletypes.len().try_into().unwrap(),
                supportedfiletypes.as_ptr().cast(),
                core::mem::transmute_copy(logo),
                core::mem::transmute_copy(displayname),
                supportedverbs.len().try_into().unwrap(),
                supportedverbs.as_ptr().cast(),
                core::mem::transmute_copy(exepath),
            )
            .ok()
        })
    }
    pub fn RegisterForProtocolActivation(
        scheme: &windows_core::HSTRING,
        logo: &windows_core::HSTRING,
        displayname: &windows_core::HSTRING,
        exepath: &windows_core::HSTRING,
    ) -> windows_core::Result<()> {
        Self::IActivationRegistrationManagerStatics(|this| unsafe {
            (windows_core::Interface::vtable(this).RegisterForProtocolActivation)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(scheme),
                core::mem::transmute_copy(logo),
                core::mem::transmute_copy(displayname),
                core::mem::transmute_copy(exepath),
            )
            .ok()
        })
    }
    pub fn RegisterForStartupActivation(
        taskid: &windows_core::HSTRING,
        exepath: &windows_core::HSTRING,
    ) -> windows_core::Result<()> {
        Self::IActivationRegistrationManagerStatics(|this| unsafe {
            (windows_core::Interface::vtable(this).RegisterForStartupActivation)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(taskid),
                core::mem::transmute_copy(exepath),
            )
            .ok()
        })
    }
    pub fn UnregisterForFileTypeActivation(
        filetypes: &[windows_core::HSTRING],
        exepath: &windows_core::HSTRING,
    ) -> windows_core::Result<()> {
        Self::IActivationRegistrationManagerStatics(|this| unsafe {
            (windows_core::Interface::vtable(this).UnregisterForFileTypeActivation)(
                windows_core::Interface::as_raw(this),
                filetypes.len().try_into().unwrap(),
                filetypes.as_ptr().cast(),
                core::mem::transmute_copy(exepath),
            )
            .ok()
        })
    }
    pub fn UnregisterForProtocolActivation(
        scheme: &windows_core::HSTRING,
        exepath: &windows_core::HSTRING,
    ) -> windows_core::Result<()> {
        Self::IActivationRegistrationManagerStatics(|this| unsafe {
            (windows_core::Interface::vtable(this).UnregisterForProtocolActivation)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(scheme),
                core::mem::transmute_copy(exepath),
            )
            .ok()
        })
    }
    pub fn UnregisterForStartupActivation(
        taskid: &windows_core::HSTRING,
    ) -> windows_core::Result<()> {
        Self::IActivationRegistrationManagerStatics(|this| unsafe {
            (windows_core::Interface::vtable(this).UnregisterForStartupActivation)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(taskid),
            )
            .ok()
        })
    }
    fn IActivationRegistrationManagerStatics<
        R,
        F: FnOnce(&IActivationRegistrationManagerStatics) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            ActivationRegistrationManager,
            IActivationRegistrationManagerStatics,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeName for ActivationRegistrationManager {
    const NAME: &'static str = "Microsoft.Windows.AppLifecycle.ActivationRegistrationManager";
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AppActivationArguments(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    AppActivationArguments,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl AppActivationArguments {
    pub fn Kind(&self) -> windows_core::Result<ExtendedActivationKind> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Kind)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Data(&self) -> windows_core::Result<windows_core::IInspectable> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Data)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
impl windows_core::RuntimeType for AppActivationArguments {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IAppActivationArguments>();
}
unsafe impl windows_core::Interface for AppActivationArguments {
    type Vtable = <IAppActivationArguments as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IAppActivationArguments as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for AppActivationArguments {
    const NAME: &'static str = "Microsoft.Windows.AppLifecycle.AppActivationArguments";
}
unsafe impl Send for AppActivationArguments {}
unsafe impl Sync for AppActivationArguments {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AppInstance(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    AppInstance,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl AppInstance {
    pub fn UnregisterKey(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).UnregisterKey)(windows_core::Interface::as_raw(
                self,
            ))
            .ok()
        }
    }
    pub fn RedirectActivationToAsync<P0>(
        &self,
        args: P0,
    ) -> windows_core::Result<windows_future::IAsyncAction>
    where
        P0: windows_core::Param<AppActivationArguments>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).RedirectActivationToAsync)(
                windows_core::Interface::as_raw(self),
                args.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn GetActivatedEventArgs(&self) -> windows_core::Result<AppActivationArguments> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetActivatedEventArgs)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Activated<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<windows_core::IInspectable>,
                windows_core::Ref<AppActivationArguments>,
            ) + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::Windows::Foundation::EventHandler<
            AppActivationArguments,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).Activated)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveActivated,
            ))
        }
    }
    pub fn Key(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Key)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn IsCurrent(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsCurrent)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn ProcessId(&self) -> windows_core::Result<u32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ProcessId)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn GetCurrent() -> windows_core::Result<Self> {
        Self::IAppInstanceStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetCurrent)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub fn GetInstances() -> windows_core::Result<windows_collections::IVector<Self>> {
        Self::IAppInstanceStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetInstances)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub fn FindOrRegisterForKey(key: &windows_core::HSTRING) -> windows_core::Result<Self> {
        Self::IAppInstanceStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).FindOrRegisterForKey)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(key),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    #[cfg(feature = "ApplicationModel_Core")]
    pub fn Restart(
        arguments: &windows_core::HSTRING,
    ) -> windows_core::Result<
        super::super::super::Windows::ApplicationModel::Core::AppRestartFailureReason,
    > {
        Self::IAppInstanceStatics2(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Restart)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(arguments),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    fn IAppInstanceStatics<R, F: FnOnce(&IAppInstanceStatics) -> windows_core::Result<R>>(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<AppInstance, IAppInstanceStatics> =
            windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    #[cfg(feature = "ApplicationModel_Core")]
    fn IAppInstanceStatics2<R, F: FnOnce(&IAppInstanceStatics2) -> windows_core::Result<R>>(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<AppInstance, IAppInstanceStatics2> =
            windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for AppInstance {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IAppInstance>();
}
unsafe impl windows_core::Interface for AppInstance {
    type Vtable = <IAppInstance as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IAppInstance as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for AppInstance {
    const NAME: &'static str = "Microsoft.Windows.AppLifecycle.AppInstance";
}
unsafe impl Send for AppInstance {}
unsafe impl Sync for AppInstance {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ExtendedActivationKind(pub i32);
impl ExtendedActivationKind {
    pub const Launch: Self = Self(0);
    pub const Search: Self = Self(1);
    pub const ShareTarget: Self = Self(2);
    pub const File: Self = Self(3);
    pub const Protocol: Self = Self(4);
    pub const FileOpenPicker: Self = Self(5);
    pub const FileSavePicker: Self = Self(6);
    pub const CachedFileUpdater: Self = Self(7);
    pub const ContactPicker: Self = Self(8);
    pub const Device: Self = Self(9);
    pub const PrintTaskSettings: Self = Self(10);
    pub const CameraSettings: Self = Self(11);
    pub const RestrictedLaunch: Self = Self(12);
    pub const AppointmentsProvider: Self = Self(13);
    pub const Contact: Self = Self(14);
    pub const LockScreenCall: Self = Self(15);
    pub const VoiceCommand: Self = Self(16);
    pub const LockScreen: Self = Self(17);
    pub const PickerReturned: Self = Self(1000);
    pub const WalletAction: Self = Self(1001);
    pub const PickFileContinuation: Self = Self(1002);
    pub const PickSaveFileContinuation: Self = Self(1003);
    pub const PickFolderContinuation: Self = Self(1004);
    pub const WebAuthenticationBrokerContinuation: Self = Self(1005);
    pub const WebAccountProvider: Self = Self(1006);
    pub const ComponentUI: Self = Self(1007);
    pub const ProtocolForResults: Self = Self(1009);
    pub const ToastNotification: Self = Self(1010);
    pub const Print3DWorkflow: Self = Self(1011);
    pub const DialReceiver: Self = Self(1012);
    pub const DevicePairing: Self = Self(1013);
    pub const UserDataAccountsProvider: Self = Self(1014);
    pub const FilePickerExperience: Self = Self(1015);
    pub const LockScreenComponent: Self = Self(1016);
    pub const ContactPanel: Self = Self(1017);
    pub const PrintWorkflowForegroundTask: Self = Self(1018);
    pub const GameUIProvider: Self = Self(1019);
    pub const StartupTask: Self = Self(1020);
    pub const CommandLineLaunch: Self = Self(1021);
    pub const BarcodeScannerProvider: Self = Self(1022);
    pub const PrintSupportJobUI: Self = Self(1023);
    pub const PrintSupportSettingsUI: Self = Self(1024);
    pub const PhoneCallActivation: Self = Self(1025);
    pub const VpnForeground: Self = Self(1026);
    pub const Push: Self = Self(5000);
    pub const AppNotification: Self = Self(5001);
}
impl windows_core::imp::TypeKind for ExtendedActivationKind {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for ExtendedActivationKind {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Windows.AppLifecycle.ExtendedActivationKind;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Windows.AppLifecycle.ExtendedActivationKind",
    );
}
windows_core::imp::define_winrt_interface!(
    IActivationRegistrationManagerStatics,
    IActivationRegistrationManagerStatics_Vtbl,
    0x5ac4e92e_017b_5d68_8198_f68636ab99d3,
    b"Microsoft.Windows.AppLifecycle.IActivationRegistrationManagerStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct IActivationRegistrationManagerStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub RegisterForFileTypeActivation: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        u32,
        *const windows_core::HSTRING,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        u32,
        *const windows_core::HSTRING,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub RegisterForProtocolActivation: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub RegisterForStartupActivation: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub UnregisterForFileTypeActivation: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        u32,
        *const windows_core::HSTRING,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub UnregisterForProtocolActivation: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub UnregisterForStartupActivation: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IAppActivationArguments,
    IAppActivationArguments_Vtbl,
    0x14f99eaf_1580_5062_bdc8_d5d1c31138fb,
    b"Microsoft.Windows.AppLifecycle.IAppActivationArguments"
);
#[repr(C)]
#[doc(hidden)]
pub struct IAppActivationArguments_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Kind: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut ExtendedActivationKind,
    ) -> windows_core::HRESULT,
    pub Data: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IAppInstance,
    IAppInstance_Vtbl,
    0x75766ae4_0239_5a26_b9da_d5bfc75a4866,
    b"Microsoft.Windows.AppLifecycle.IAppInstance"
);
#[repr(C)]
#[doc(hidden)]
pub struct IAppInstance_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub UnregisterKey: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    pub RedirectActivationToAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetActivatedEventArgs: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Activated: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveActivated:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub Key: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub IsCurrent:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub ProcessId:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IAppInstanceStatics,
    IAppInstanceStatics_Vtbl,
    0x4f414b25_8330_5a9b_bbc1_8229d479649d,
    b"Microsoft.Windows.AppLifecycle.IAppInstanceStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct IAppInstanceStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub GetCurrent: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetInstances: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub FindOrRegisterForKey: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IAppInstanceStatics2,
    IAppInstanceStatics2_Vtbl,
    0xfe9f1885_7160_5397_ba9b_5890b24fdc04,
    b"Microsoft.Windows.AppLifecycle.IAppInstanceStatics2"
);
#[repr(C)]
#[doc(hidden)]
pub struct IAppInstanceStatics2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    #[cfg(feature = "ApplicationModel_Core")]
    pub Restart: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut super::super::super::Windows::ApplicationModel::Core::AppRestartFailureReason,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "ApplicationModel_Core"))]
    Restart: usize,
}
