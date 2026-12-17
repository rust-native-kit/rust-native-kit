#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CatalogModelInfo(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CatalogModelInfo,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CatalogModelInfo {
    pub fn Id(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Id)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Name(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Name)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Publisher(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Publisher)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SourceId(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).SourceId)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Uri(
        &self,
    ) -> windows_core::Result<super::super::super::super::Windows::Foundation::Uri> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Uri)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn ExecutionProviders(
        &self,
    ) -> windows_core::Result<windows_collections::IVectorView<windows_core::HSTRING>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ExecutionProviders)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn ModelSizeInBytes(&self) -> windows_core::Result<u64> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ModelSizeInBytes)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Version(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Version)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn License(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).License)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn LicenseUri(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).LicenseUri)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn LicenseText(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).LicenseText)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn GetStatus(&self) -> windows_core::Result<CatalogModelStatus> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetStatus)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn GetInstanceAsync(
        &self,
    ) -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<CatalogModelInstanceResult, f64>,
    > {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetInstanceAsync)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn GetInstanceAsync2<P0>(
        &self,
        additionalheaders: P0,
    ) -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<CatalogModelInstanceResult, f64>,
    >
    where
        P0: windows_core::Param<
                windows_collections::IIterable<
                    windows_collections::IKeyValuePair<
                        windows_core::HSTRING,
                        windows_core::HSTRING,
                    >,
                >,
            >,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetInstanceAsync2)(
                windows_core::Interface::as_raw(self),
                additionalheaders.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
impl windows_core::RuntimeType for CatalogModelInfo {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICatalogModelInfo>();
}
unsafe impl windows_core::Interface for CatalogModelInfo {
    type Vtable = <ICatalogModelInfo as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ICatalogModelInfo as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CatalogModelInfo {
    const NAME: &'static str = "Microsoft.Windows.AI.MachineLearning.CatalogModelInfo";
}
unsafe impl Send for CatalogModelInfo {}
unsafe impl Sync for CatalogModelInfo {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CatalogModelInstance(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CatalogModelInstance,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(
    CatalogModelInstance,
    super::super::super::super::Windows::Foundation::IClosable
);
impl CatalogModelInstance {
    pub fn ModelPaths(
        &self,
    ) -> windows_core::Result<windows_collections::IVectorView<windows_core::HSTRING>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ModelPaths)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn ModelInfo(&self) -> windows_core::Result<CatalogModelInfo> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ModelInfo)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Close(&self) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<
            super::super::super::super::Windows::Foundation::IClosable,
        >(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).Close)(windows_core::Interface::as_raw(this))
                .ok()
        }
    }
}
impl windows_core::RuntimeType for CatalogModelInstance {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICatalogModelInstance>();
}
unsafe impl windows_core::Interface for CatalogModelInstance {
    type Vtable = <ICatalogModelInstance as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ICatalogModelInstance as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CatalogModelInstance {
    const NAME: &'static str = "Microsoft.Windows.AI.MachineLearning.CatalogModelInstance";
}
unsafe impl Send for CatalogModelInstance {}
unsafe impl Sync for CatalogModelInstance {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CatalogModelInstanceResult(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CatalogModelInstanceResult,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CatalogModelInstanceResult {
    pub fn Status(&self) -> windows_core::Result<CatalogModelInstanceStatus> {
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
    pub fn DiagnosticText(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DiagnosticText)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn GetInstance(&self) -> windows_core::Result<CatalogModelInstance> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetInstance)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
impl windows_core::RuntimeType for CatalogModelInstanceResult {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICatalogModelInstanceResult>();
}
unsafe impl windows_core::Interface for CatalogModelInstanceResult {
    type Vtable = <ICatalogModelInstanceResult as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ICatalogModelInstanceResult as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CatalogModelInstanceResult {
    const NAME: &'static str = "Microsoft.Windows.AI.MachineLearning.CatalogModelInstanceResult";
}
unsafe impl Send for CatalogModelInstanceResult {}
unsafe impl Sync for CatalogModelInstanceResult {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CatalogModelInstanceStatus(pub i32);
impl CatalogModelInstanceStatus {
    pub const Available: Self = Self(0);
    pub const InProgress: Self = Self(1);
    pub const Unavailable: Self = Self(2);
}
impl windows_core::imp::TypeKind for CatalogModelInstanceStatus {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CatalogModelInstanceStatus {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Windows.AI.MachineLearning.CatalogModelInstanceStatus;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Windows.AI.MachineLearning.CatalogModelInstanceStatus",
    );
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CatalogModelStatus(pub i32);
impl CatalogModelStatus {
    pub const Ready: Self = Self(0);
    pub const NotReady: Self = Self(1);
}
impl windows_core::imp::TypeKind for CatalogModelStatus {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CatalogModelStatus {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Windows.AI.MachineLearning.CatalogModelStatus;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Windows.AI.MachineLearning.CatalogModelStatus",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExecutionProvider(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    ExecutionProvider,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl ExecutionProvider {
    pub fn Name(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Name)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn LibraryPath(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).LibraryPath)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    #[cfg(feature = "ApplicationModel")]
    pub fn PackageId(
        &self,
    ) -> windows_core::Result<super::super::super::super::Windows::ApplicationModel::PackageId>
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PackageId)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn ReadyState(&self) -> windows_core::Result<ExecutionProviderReadyState> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ReadyState)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Certification(&self) -> windows_core::Result<ExecutionProviderCertification> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Certification)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn EnsureReadyAsync(
        &self,
    ) -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<ExecutionProviderReadyResult, f64>,
    > {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).EnsureReadyAsync)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn TryRegister(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).TryRegister)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
impl windows_core::RuntimeType for ExecutionProvider {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IExecutionProvider>();
}
unsafe impl windows_core::Interface for ExecutionProvider {
    type Vtable = <IExecutionProvider as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IExecutionProvider as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for ExecutionProvider {
    const NAME: &'static str = "Microsoft.Windows.AI.MachineLearning.ExecutionProvider";
}
unsafe impl Send for ExecutionProvider {}
unsafe impl Sync for ExecutionProvider {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExecutionProviderCatalog(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    ExecutionProviderCatalog,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl ExecutionProviderCatalog {
    pub fn FindAllProviders(&self) -> windows_core::Result<windows_core::Array<ExecutionProvider>> {
        unsafe {
            let mut result__ = core::ptr::null_mut();
            let mut result_size__ = 0;
            (windows_core::Interface::vtable(self).FindAllProviders)(
                windows_core::Interface::as_raw(self),
                &mut result_size__,
                &mut result__,
            )
            .map(|| {
                windows_core::Array::<ExecutionProvider>::from_raw_parts(
                    result__.cast(),
                    result_size__,
                )
            })
        }
    }
    pub fn EnsureAndRegisterCertifiedAsync(
        &self,
    ) -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<
            windows_collections::IVector<ExecutionProvider>,
            f64,
        >,
    > {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).EnsureAndRegisterCertifiedAsync)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn RegisterCertifiedAsync(
        &self,
    ) -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<
            windows_collections::IVector<ExecutionProvider>,
            f64,
        >,
    > {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).RegisterCertifiedAsync)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn GetDefault() -> windows_core::Result<Self> {
        Self::IExecutionProviderCatalogStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetDefault)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    fn IExecutionProviderCatalogStatics<
        R,
        F: FnOnce(&IExecutionProviderCatalogStatics) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            ExecutionProviderCatalog,
            IExecutionProviderCatalogStatics,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for ExecutionProviderCatalog {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IExecutionProviderCatalog>();
}
unsafe impl windows_core::Interface for ExecutionProviderCatalog {
    type Vtable = <IExecutionProviderCatalog as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IExecutionProviderCatalog as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for ExecutionProviderCatalog {
    const NAME: &'static str = "Microsoft.Windows.AI.MachineLearning.ExecutionProviderCatalog";
}
unsafe impl Send for ExecutionProviderCatalog {}
unsafe impl Sync for ExecutionProviderCatalog {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ExecutionProviderCertification(pub i32);
impl ExecutionProviderCertification {
    pub const Unknown: Self = Self(0);
    pub const Certified: Self = Self(1);
    pub const Uncertified: Self = Self(2);
}
impl windows_core::imp::TypeKind for ExecutionProviderCertification {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for ExecutionProviderCertification {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Windows.AI.MachineLearning.ExecutionProviderCertification;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Windows.AI.MachineLearning.ExecutionProviderCertification",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExecutionProviderReadyResult(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    ExecutionProviderReadyResult,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl ExecutionProviderReadyResult {
    pub fn Status(&self) -> windows_core::Result<ExecutionProviderReadyResultState> {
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
    pub fn DiagnosticText(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DiagnosticText)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
}
impl windows_core::RuntimeType for ExecutionProviderReadyResult {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IExecutionProviderReadyResult>();
}
unsafe impl windows_core::Interface for ExecutionProviderReadyResult {
    type Vtable = <IExecutionProviderReadyResult as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IExecutionProviderReadyResult as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for ExecutionProviderReadyResult {
    const NAME: &'static str = "Microsoft.Windows.AI.MachineLearning.ExecutionProviderReadyResult";
}
unsafe impl Send for ExecutionProviderReadyResult {}
unsafe impl Sync for ExecutionProviderReadyResult {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ExecutionProviderReadyResultState(pub i32);
impl ExecutionProviderReadyResultState {
    pub const InProgress: Self = Self(0);
    pub const Success: Self = Self(1);
    pub const Failure: Self = Self(2);
}
impl windows_core::imp::TypeKind for ExecutionProviderReadyResultState {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for ExecutionProviderReadyResultState {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Windows.AI.MachineLearning.ExecutionProviderReadyResultState;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Windows.AI.MachineLearning.ExecutionProviderReadyResultState",
    );
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ExecutionProviderReadyState(pub i32);
impl ExecutionProviderReadyState {
    pub const Ready: Self = Self(0);
    pub const NotReady: Self = Self(1);
    pub const NotPresent: Self = Self(2);
}
impl windows_core::imp::TypeKind for ExecutionProviderReadyState {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for ExecutionProviderReadyState {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Windows.AI.MachineLearning.ExecutionProviderReadyState;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Windows.AI.MachineLearning.ExecutionProviderReadyState",
    );
}
windows_core::imp::define_winrt_interface!(
    ICatalogModelInfo,
    ICatalogModelInfo_Vtbl,
    0x62057faa_3def_509f_9ed2_aef1e0de21a4,
    b"Microsoft.Windows.AI.MachineLearning.ICatalogModelInfo"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICatalogModelInfo_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Id: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Name: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Publisher: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SourceId: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Uri: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ExecutionProviders: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ModelSizeInBytes:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut u64) -> windows_core::HRESULT,
    pub Version: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub License: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub LicenseUri: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub LicenseText: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetStatus: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CatalogModelStatus,
    ) -> windows_core::HRESULT,
    pub GetInstanceAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetInstanceAsync2: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICatalogModelInstance,
    ICatalogModelInstance_Vtbl,
    0x9e920521_5e06_5c30_b0c2_8af313efb756,
    b"Microsoft.Windows.AI.MachineLearning.ICatalogModelInstance"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICatalogModelInstance_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub ModelPaths: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ModelInfo: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICatalogModelInstanceResult,
    ICatalogModelInstanceResult_Vtbl,
    0xb3701b71_61fa_5185_a2ce_8df6e6a5c66d,
    b"Microsoft.Windows.AI.MachineLearning.ICatalogModelInstanceResult"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICatalogModelInstanceResult_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Status: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CatalogModelInstanceStatus,
    ) -> windows_core::HRESULT,
    pub ExtendedError: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut windows_core::HRESULT,
    ) -> windows_core::HRESULT,
    pub DiagnosticText: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetInstance: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IExecutionProvider,
    IExecutionProvider_Vtbl,
    0x98356468_cf23_504f_b29c_9347781925ff,
    b"Microsoft.Windows.AI.MachineLearning.IExecutionProvider"
);
#[repr(C)]
#[doc(hidden)]
pub struct IExecutionProvider_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Name: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub LibraryPath: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(feature = "ApplicationModel")]
    pub PackageId: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "ApplicationModel"))]
    PackageId: usize,
    pub ReadyState: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut ExecutionProviderReadyState,
    ) -> windows_core::HRESULT,
    pub Certification: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut ExecutionProviderCertification,
    ) -> windows_core::HRESULT,
    pub EnsureReadyAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub TryRegister:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IExecutionProviderCatalog,
    IExecutionProviderCatalog_Vtbl,
    0xaa9bfe14_2222_5921_8002_4d2a205ea03c,
    b"Microsoft.Windows.AI.MachineLearning.IExecutionProviderCatalog"
);
#[repr(C)]
#[doc(hidden)]
pub struct IExecutionProviderCatalog_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub FindAllProviders: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut u32,
        *mut *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub EnsureAndRegisterCertifiedAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub RegisterCertifiedAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IExecutionProviderCatalogStatics,
    IExecutionProviderCatalogStatics_Vtbl,
    0x550def98_2611_5433_afb8_43673b610848,
    b"Microsoft.Windows.AI.MachineLearning.IExecutionProviderCatalogStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct IExecutionProviderCatalogStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub GetDefault: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IExecutionProviderReadyResult,
    IExecutionProviderReadyResult_Vtbl,
    0x91c1724d_93c7_5284_adbe_ba2bd7be7c79,
    b"Microsoft.Windows.AI.MachineLearning.IExecutionProviderReadyResult"
);
#[repr(C)]
#[doc(hidden)]
pub struct IExecutionProviderReadyResult_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Status: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut ExecutionProviderReadyResultState,
    ) -> windows_core::HRESULT,
    pub ExtendedError: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut windows_core::HRESULT,
    ) -> windows_core::HRESULT,
    pub DiagnosticText: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IModelCatalog,
    IModelCatalog_Vtbl,
    0x8cae018c_49f5_5080_abb8_ef4a1df356da,
    b"Microsoft.Windows.AI.MachineLearning.IModelCatalog"
);
#[repr(C)]
#[doc(hidden)]
pub struct IModelCatalog_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Sources: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ExecutionProviders: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetAvailableModel: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetAvailableModels: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub FindModelAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub FindAllModelsAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IModelCatalogFactory,
    IModelCatalogFactory_Vtbl,
    0x2942d7bd_6243_511f_a12c_42cb151b625f,
    b"Microsoft.Windows.AI.MachineLearning.IModelCatalogFactory"
);
#[repr(C)]
#[doc(hidden)]
pub struct IModelCatalogFactory_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CreateInstance: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        u32,
        *const ModelCatalogSource,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IModelCatalogSource,
    IModelCatalogSource_Vtbl,
    0x3117952c_8dc3_54c9_94fa_bf6f38cbfce9,
    b"Microsoft.Windows.AI.MachineLearning.IModelCatalogSource"
);
#[repr(C)]
#[doc(hidden)]
pub struct IModelCatalogSource_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Id: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Uri: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IModelCatalogSourceStatics,
    IModelCatalogSourceStatics_Vtbl,
    0xdeba0a9b_6eda_571a_9a05_5a7e2a0531ef,
    b"Microsoft.Windows.AI.MachineLearning.IModelCatalogSourceStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct IModelCatalogSourceStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CreateFromUriAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateFromUriAsync2: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ModelCatalog(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    ModelCatalog,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl ModelCatalog {
    pub fn Sources(
        &self,
    ) -> windows_core::Result<windows_collections::IVector<ModelCatalogSource>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Sources)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn ExecutionProviders(
        &self,
    ) -> windows_core::Result<windows_collections::IVector<windows_core::HSTRING>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ExecutionProviders)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn GetAvailableModel(
        &self,
        idorname: &windows_core::HSTRING,
    ) -> windows_core::Result<CatalogModelInfo> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetAvailableModel)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(idorname),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn GetAvailableModels(
        &self,
    ) -> windows_core::Result<windows_collections::IVector<CatalogModelInfo>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetAvailableModels)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn FindModelAsync(
        &self,
        idorname: &windows_core::HSTRING,
    ) -> windows_core::Result<windows_future::IAsyncOperation<CatalogModelInfo>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).FindModelAsync)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(idorname),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn FindAllModelsAsync(
        &self,
    ) -> windows_core::Result<
        windows_future::IAsyncOperation<windows_collections::IVectorView<CatalogModelInfo>>,
    > {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).FindAllModelsAsync)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn CreateInstance(sources: &[Option<ModelCatalogSource>]) -> windows_core::Result<Self> {
        Self::IModelCatalogFactory(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateInstance)(
                windows_core::Interface::as_raw(this),
                sources.len().try_into().unwrap(),
                sources.as_ptr().cast(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    fn IModelCatalogFactory<R, F: FnOnce(&IModelCatalogFactory) -> windows_core::Result<R>>(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<ModelCatalog, IModelCatalogFactory> =
            windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for ModelCatalog {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IModelCatalog>();
}
unsafe impl windows_core::Interface for ModelCatalog {
    type Vtable = <IModelCatalog as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IModelCatalog as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for ModelCatalog {
    const NAME: &'static str = "Microsoft.Windows.AI.MachineLearning.ModelCatalog";
}
unsafe impl Send for ModelCatalog {}
unsafe impl Sync for ModelCatalog {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ModelCatalogSource(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    ModelCatalogSource,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl ModelCatalogSource {
    pub fn Id(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Id)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Uri(
        &self,
    ) -> windows_core::Result<super::super::super::super::Windows::Foundation::Uri> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Uri)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn CreateFromUriAsync<P0>(
        location: P0,
    ) -> windows_core::Result<windows_future::IAsyncOperation<Self>>
    where
        P0: windows_core::Param<super::super::super::super::Windows::Foundation::Uri>,
    {
        Self::IModelCatalogSourceStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateFromUriAsync)(
                windows_core::Interface::as_raw(this),
                location.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub fn CreateFromUriAsync2<P0, P1>(
        location: P0,
        additionalheaders: P1,
    ) -> windows_core::Result<windows_future::IAsyncOperation<Self>>
    where
        P0: windows_core::Param<super::super::super::super::Windows::Foundation::Uri>,
        P1: windows_core::Param<
                windows_collections::IIterable<
                    windows_collections::IKeyValuePair<
                        windows_core::HSTRING,
                        windows_core::HSTRING,
                    >,
                >,
            >,
    {
        Self::IModelCatalogSourceStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateFromUriAsync2)(
                windows_core::Interface::as_raw(this),
                location.param().abi(),
                additionalheaders.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    fn IModelCatalogSourceStatics<
        R,
        F: FnOnce(&IModelCatalogSourceStatics) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            ModelCatalogSource,
            IModelCatalogSourceStatics,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for ModelCatalogSource {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IModelCatalogSource>();
}
unsafe impl windows_core::Interface for ModelCatalogSource {
    type Vtable = <IModelCatalogSource as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IModelCatalogSource as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for ModelCatalogSource {
    const NAME: &'static str = "Microsoft.Windows.AI.MachineLearning.ModelCatalogSource";
}
unsafe impl Send for ModelCatalogSource {}
unsafe impl Sync for ModelCatalogSource {}
