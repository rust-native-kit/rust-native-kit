#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DeploymentInitializeOptions(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    DeploymentInitializeOptions,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl DeploymentInitializeOptions {
    pub fn new() -> windows_core::Result<Self> {
        Self::IActivationFactory(|f| f.ActivateInstance::<Self>())
    }
    fn IActivationFactory<
        R,
        F: FnOnce(&windows_core::imp::IGenericFactory) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            DeploymentInitializeOptions,
            windows_core::imp::IGenericFactory,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    pub fn ForceDeployment(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ForceDeployment)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetForceDeployment(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetForceDeployment)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn OnErrorShowUI(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<IDeploymentInitializeOptions2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).OnErrorShowUI)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetOnErrorShowUI(&self, value: bool) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<IDeploymentInitializeOptions2>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetOnErrorShowUI)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
}
impl windows_core::RuntimeType for DeploymentInitializeOptions {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IDeploymentInitializeOptions>();
}
unsafe impl windows_core::Interface for DeploymentInitializeOptions {
    type Vtable = <IDeploymentInitializeOptions as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IDeploymentInitializeOptions as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for DeploymentInitializeOptions {
    const NAME: &'static str =
        "Microsoft.Windows.ApplicationModel.WindowsAppRuntime.DeploymentInitializeOptions";
}
unsafe impl Send for DeploymentInitializeOptions {}
unsafe impl Sync for DeploymentInitializeOptions {}
pub struct DeploymentManager;
impl DeploymentManager {
    pub fn GetStatus() -> windows_core::Result<DeploymentResult> {
        Self::IDeploymentManagerStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetStatus)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub fn Initialize() -> windows_core::Result<DeploymentResult> {
        Self::IDeploymentManagerStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Initialize)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub fn Initialize2<P0>(
        deploymentinitializeoptions: P0,
    ) -> windows_core::Result<DeploymentResult>
    where
        P0: windows_core::Param<DeploymentInitializeOptions>,
    {
        Self::IDeploymentManagerStatics2(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Initialize)(
                windows_core::Interface::as_raw(this),
                deploymentinitializeoptions.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    fn IDeploymentManagerStatics<
        R,
        F: FnOnce(&IDeploymentManagerStatics) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            DeploymentManager,
            IDeploymentManagerStatics,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    fn IDeploymentManagerStatics2<
        R,
        F: FnOnce(&IDeploymentManagerStatics2) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            DeploymentManager,
            IDeploymentManagerStatics2,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeName for DeploymentManager {
    const NAME: &'static str =
        "Microsoft.Windows.ApplicationModel.WindowsAppRuntime.DeploymentManager";
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DeploymentResult(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    DeploymentResult,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl DeploymentResult {
    pub fn Status(&self) -> windows_core::Result<DeploymentStatus> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Status)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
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
    pub fn CreateInstance(
        status: DeploymentStatus,
        extendederror: windows_core::HRESULT,
    ) -> windows_core::Result<Self> {
        Self::IDeploymentResultFactory(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateInstance)(
                windows_core::Interface::as_raw(this),
                status,
                extendederror,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    fn IDeploymentResultFactory<
        R,
        F: FnOnce(&IDeploymentResultFactory) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<DeploymentResult, IDeploymentResultFactory> =
            windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for DeploymentResult {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IDeploymentResult>();
}
unsafe impl windows_core::Interface for DeploymentResult {
    type Vtable = <IDeploymentResult as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IDeploymentResult as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for DeploymentResult {
    const NAME: &'static str =
        "Microsoft.Windows.ApplicationModel.WindowsAppRuntime.DeploymentResult";
}
unsafe impl Send for DeploymentResult {}
unsafe impl Sync for DeploymentResult {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct DeploymentStatus(pub i32);
impl DeploymentStatus {
    pub const Unknown: Self = Self(0);
    pub const Ok: Self = Self(1);
    pub const PackageInstallRequired: Self = Self(2);
    pub const PackageInstallFailed: Self = Self(3);
}
impl windows_core::imp::TypeKind for DeploymentStatus {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for DeploymentStatus {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Windows.ApplicationModel.WindowsAppRuntime.DeploymentStatus;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Windows.ApplicationModel.WindowsAppRuntime.DeploymentStatus",
    );
}
windows_core::imp::define_winrt_interface!(
    IDeploymentInitializeOptions,
    IDeploymentInitializeOptions_Vtbl,
    0x578a5fd4_9d7f_5e01_97b8_d8ea61db4027,
    b"Microsoft.Windows.ApplicationModel.WindowsAppRuntime.IDeploymentInitializeOptions"
);
#[repr(C)]
#[doc(hidden)]
pub struct IDeploymentInitializeOptions_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub ForceDeployment:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetForceDeployment:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IDeploymentInitializeOptions2,
    IDeploymentInitializeOptions2_Vtbl,
    0xad902820_149f_5e16_a566_9b2363997de2,
    b"Microsoft.Windows.ApplicationModel.WindowsAppRuntime.IDeploymentInitializeOptions2"
);
#[repr(C)]
#[doc(hidden)]
pub struct IDeploymentInitializeOptions2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub OnErrorShowUI:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetOnErrorShowUI:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IDeploymentManagerStatics,
    IDeploymentManagerStatics_Vtbl,
    0x6782a9d0_bfd0_50ea_81b0_32e9ed37cdf0,
    b"Microsoft.Windows.ApplicationModel.WindowsAppRuntime.IDeploymentManagerStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct IDeploymentManagerStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub GetStatus: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Initialize: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IDeploymentManagerStatics2,
    IDeploymentManagerStatics2_Vtbl,
    0xf49c16ee_6ebc_5f15_bebb_2ba49f8c0b30,
    b"Microsoft.Windows.ApplicationModel.WindowsAppRuntime.IDeploymentManagerStatics2"
);
#[repr(C)]
#[doc(hidden)]
pub struct IDeploymentManagerStatics2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Initialize: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IDeploymentResult,
    IDeploymentResult_Vtbl,
    0x27203f62_463d_587a_8eb7_870098901078,
    b"Microsoft.Windows.ApplicationModel.WindowsAppRuntime.IDeploymentResult"
);
#[repr(C)]
#[doc(hidden)]
pub struct IDeploymentResult_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Status: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut DeploymentStatus,
    ) -> windows_core::HRESULT,
    pub ExtendedError: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut windows_core::HRESULT,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IDeploymentResultFactory,
    IDeploymentResultFactory_Vtbl,
    0xacd7bdae_4ae6_5cac_8205_1e8c305f953b,
    b"Microsoft.Windows.ApplicationModel.WindowsAppRuntime.IDeploymentResultFactory"
);
#[repr(C)]
#[doc(hidden)]
pub struct IDeploymentResultFactory_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CreateInstance: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        DeploymentStatus,
        windows_core::HRESULT,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IReleaseInfoStatics,
    IReleaseInfoStatics_Vtbl,
    0xed9be8ff_073c_5c66_bf97_ef0ce67405c3,
    b"Microsoft.Windows.ApplicationModel.WindowsAppRuntime.IReleaseInfoStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct IReleaseInfoStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Major: unsafe extern "system" fn(*mut core::ffi::c_void, *mut u16) -> windows_core::HRESULT,
    pub Minor: unsafe extern "system" fn(*mut core::ffi::c_void, *mut u16) -> windows_core::HRESULT,
    pub Patch: unsafe extern "system" fn(*mut core::ffi::c_void, *mut u16) -> windows_core::HRESULT,
    pub VersionTag: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub AsString: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IRuntimeCompatibilityOptions,
    IRuntimeCompatibilityOptions_Vtbl,
    0xd7403bd9_b25d_5b8f_8de1_9dcb57d99f6c,
    b"Microsoft.Windows.ApplicationModel.WindowsAppRuntime.IRuntimeCompatibilityOptions"
);
#[repr(C)]
#[doc(hidden)]
pub struct IRuntimeCompatibilityOptions_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub PatchLevel1: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut WindowsAppRuntimeVersion,
    ) -> windows_core::HRESULT,
    pub SetPatchLevel1: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        WindowsAppRuntimeVersion,
    ) -> windows_core::HRESULT,
    pub PatchLevel2: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut WindowsAppRuntimeVersion,
    ) -> windows_core::HRESULT,
    pub SetPatchLevel2: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        WindowsAppRuntimeVersion,
    ) -> windows_core::HRESULT,
    pub DisabledChanges: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Apply: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IRuntimeInfoStatics,
    IRuntimeInfoStatics_Vtbl,
    0xe5cb9549_8951_590e_a753_8f281cd77ab5,
    b"Microsoft.Windows.ApplicationModel.WindowsAppRuntime.IRuntimeInfoStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct IRuntimeInfoStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    #[cfg(feature = "ApplicationModel")]
    pub Version: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::super::super::Windows::ApplicationModel::PackageVersion,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "ApplicationModel"))]
    Version: usize,
    pub AsString: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
pub struct ReleaseInfo;
impl ReleaseInfo {
    pub fn Major() -> windows_core::Result<u16> {
        Self::IReleaseInfoStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Major)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub fn Minor() -> windows_core::Result<u16> {
        Self::IReleaseInfoStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Minor)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub fn Patch() -> windows_core::Result<u16> {
        Self::IReleaseInfoStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Patch)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub fn VersionTag() -> windows_core::Result<windows_core::HSTRING> {
        Self::IReleaseInfoStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).VersionTag)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        })
    }
    pub fn AsString() -> windows_core::Result<windows_core::HSTRING> {
        Self::IReleaseInfoStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).AsString)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        })
    }
    fn IReleaseInfoStatics<R, F: FnOnce(&IReleaseInfoStatics) -> windows_core::Result<R>>(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<ReleaseInfo, IReleaseInfoStatics> =
            windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeName for ReleaseInfo {
    const NAME: &'static str = "Microsoft.Windows.ApplicationModel.WindowsAppRuntime.ReleaseInfo";
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct RuntimeCompatibilityChange(pub i32);
impl RuntimeCompatibilityChange {
    pub const None: Self = Self(0);
    pub const OrientedVirtualizingPanel_FixBoundsOverflow: Self = Self(59890419);
    pub const StoragePickers_PreserveFileTypeChoicesInsertionOrder: Self = Self(60245168);
    pub const StoragePickers_DisplayFileTypeFilterNames: Self = Self(60245660);
    pub const StoragePickers_DoNotTruncateExistingFileOnSave: Self = Self(60257559);
    pub const FixCreateIconElementRendering: Self = Self(60408488);
    pub const InputNonClientPointerSource_PropagateWindowPosChangedMessage: Self = Self(60326952);
    pub const XamlRoot_FixGetHostWindowInNestedIslands: Self = Self(60697780);
    pub const DeploymentManager_PackageDowngradeFix: Self = Self(60760194);
    pub const DwmCoreI_ShutdownManipulationCrash: Self = Self(60823930);
    pub const ModelInitialization_Insights: Self = Self(60909827);
    pub const ModelInitialization_KnownExceptions: Self = Self(60910847);
    pub const DeploymentManager_ActivityCollectionFix: Self = Self(61124029);
    pub const AppLifecycle_SharedMemoryRedirectionQueueFix: Self = Self(60972838);
    pub const SplitMenuFlyoutItem_Available: Self = Self(60878987);
    pub const TextIntelligence_Insights: Self = Self(61106039);
    pub const LanguageModel_ProcessingFix: Self = Self(61200617);
    pub const ImageDescription_ConcurrencyFix: Self = Self(61350696);
    pub const LanguageModel_ContentErrorHandlingFix: Self = Self(61352166);
    pub const InputPointerSource_TouchKeyboardInvocationFix: Self = Self(61456565);
    pub const ListViewSelector_FixFocusedIndex: Self = Self(61499680);
    pub const ModelInitialization_Activities: Self = Self(61509436);
    pub const WindowsML_DiagnosabilityFix: Self = Self(61592144);
    pub const InputPointerSource_PointerCancelCrashFix: Self = Self(61821866);
    pub const Popup_WindowedPopupOverrideScale: Self = Self(61884734);
    pub const RTB_CancelRenderOnTreeLeave: Self = Self(61936248);
    pub const PackageManager_FixCrash: Self = Self(62044301);
    pub const ModelInitialization_GetReadyStateAvailabilityGuard: Self = Self(62056256);
    pub const LanguageModelInsights_GetPartialResultLatency: Self = Self(62083654);
    pub const UIAffinityReleaseQueue_PauseDispatchDuringCleanup: Self = Self(62097119);
    pub const PackageDependency_ResolveDynamically: Self = Self(62052877);
    pub const ItemTemplateWrapper_RecyclePoolLeak: Self = Self(61574370);
    pub const InputPointerSource_TouchUpScrollCrashFix: Self = Self(62086608);
    pub const ThemeSettings_OffThreadDestructorFix: Self = Self(62451730);
    pub const StoragePickers_RestoreFocusAfterDialogCloses: Self = Self(63006043);
    pub const ResourceManager_RestoreDefaultFallbackPath: Self = Self(63048673);
    pub const WindowsAppRuntime_BaseDirectoryIsolation: Self = Self(63098344);
}
impl windows_core::imp::TypeKind for RuntimeCompatibilityChange {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for RuntimeCompatibilityChange {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Windows.ApplicationModel.WindowsAppRuntime.RuntimeCompatibilityChange;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Windows.ApplicationModel.WindowsAppRuntime.RuntimeCompatibilityChange",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RuntimeCompatibilityOptions(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    RuntimeCompatibilityOptions,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl RuntimeCompatibilityOptions {
    pub fn new() -> windows_core::Result<Self> {
        Self::IActivationFactory(|f| f.ActivateInstance::<Self>())
    }
    fn IActivationFactory<
        R,
        F: FnOnce(&windows_core::imp::IGenericFactory) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            RuntimeCompatibilityOptions,
            windows_core::imp::IGenericFactory,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    pub fn PatchLevel1(&self) -> windows_core::Result<WindowsAppRuntimeVersion> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PatchLevel1)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetPatchLevel1(&self, value: WindowsAppRuntimeVersion) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetPatchLevel1)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn PatchLevel2(&self) -> windows_core::Result<WindowsAppRuntimeVersion> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PatchLevel2)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetPatchLevel2(&self, value: WindowsAppRuntimeVersion) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetPatchLevel2)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn DisabledChanges(
        &self,
    ) -> windows_core::Result<windows_collections::IVector<RuntimeCompatibilityChange>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DisabledChanges)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Apply(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).Apply)(windows_core::Interface::as_raw(self))
                .ok()
        }
    }
}
impl windows_core::RuntimeType for RuntimeCompatibilityOptions {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IRuntimeCompatibilityOptions>();
}
unsafe impl windows_core::Interface for RuntimeCompatibilityOptions {
    type Vtable = <IRuntimeCompatibilityOptions as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IRuntimeCompatibilityOptions as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for RuntimeCompatibilityOptions {
    const NAME: &'static str =
        "Microsoft.Windows.ApplicationModel.WindowsAppRuntime.RuntimeCompatibilityOptions";
}
unsafe impl Send for RuntimeCompatibilityOptions {}
unsafe impl Sync for RuntimeCompatibilityOptions {}
pub struct RuntimeInfo;
impl RuntimeInfo {
    #[cfg(feature = "ApplicationModel")]
    pub fn Version()
    -> windows_core::Result<super::super::super::super::Windows::ApplicationModel::PackageVersion>
    {
        Self::IRuntimeInfoStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Version)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub fn AsString() -> windows_core::Result<windows_core::HSTRING> {
        Self::IRuntimeInfoStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).AsString)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        })
    }
    fn IRuntimeInfoStatics<R, F: FnOnce(&IRuntimeInfoStatics) -> windows_core::Result<R>>(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<RuntimeInfo, IRuntimeInfoStatics> =
            windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeName for RuntimeInfo {
    const NAME: &'static str = "Microsoft.Windows.ApplicationModel.WindowsAppRuntime.RuntimeInfo";
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct WindowsAppRuntimeVersion {
    pub Major: u32,
    pub Minor: u32,
    pub Patch: u32,
}
impl windows_core::imp::TypeKind for WindowsAppRuntimeVersion {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for WindowsAppRuntimeVersion {
    const SIGNATURE : windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice (b"struct(Microsoft.Windows.ApplicationModel.WindowsAppRuntime.WindowsAppRuntimeVersion;u4;u4;u4)") ;
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Windows.ApplicationModel.WindowsAppRuntime.WindowsAppRuntimeVersion",
    );
}
