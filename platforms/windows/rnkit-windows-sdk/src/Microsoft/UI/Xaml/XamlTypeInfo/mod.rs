windows_core::imp::define_winrt_interface!(
    IXamlControlsXamlMetaDataProvider,
    IXamlControlsXamlMetaDataProvider_Vtbl,
    0x17fa3f58_3472_5aa2_a0f8_1ab8a519573d,
    b"Microsoft.UI.Xaml.XamlTypeInfo.IXamlControlsXamlMetaDataProvider"
);
#[repr(C)]
#[doc(hidden)]
pub struct IXamlControlsXamlMetaDataProvider_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IXamlControlsXamlMetaDataProviderStatics,
    IXamlControlsXamlMetaDataProviderStatics_Vtbl,
    0x2d7eb3fd_ecdb_5084_b7e0_12f9598381ef,
    b"Microsoft.UI.Xaml.XamlTypeInfo.IXamlControlsXamlMetaDataProviderStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct IXamlControlsXamlMetaDataProviderStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Initialize: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
}
#[cfg(feature = "UI_Xaml_Markup")]
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct XamlControlsXamlMetaDataProvider(windows_core::IUnknown);
#[cfg(feature = "UI_Xaml_Markup")]
windows_core::imp::interface_hierarchy!(
    XamlControlsXamlMetaDataProvider,
    windows_core::IUnknown,
    windows_core::IInspectable,
    super::Markup::IXamlMetadataProvider
);
#[cfg(feature = "UI_Xaml_Markup")]
impl XamlControlsXamlMetaDataProvider {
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
            XamlControlsXamlMetaDataProvider,
            windows_core::imp::IGenericFactory,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    pub fn Initialize() -> windows_core::Result<()> {
        Self::IXamlControlsXamlMetaDataProviderStatics(|this| unsafe {
            (windows_core::Interface::vtable(this).Initialize)(windows_core::Interface::as_raw(
                this,
            ))
            .ok()
        })
    }
    #[cfg(feature = "UI_Xaml_Interop")]
    pub fn GetXamlType(
        &self,
        r#type: &super::super::super::super::Windows::UI::Xaml::Interop::TypeName,
    ) -> windows_core::Result<super::Markup::IXamlType> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetXamlType)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(r#type),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn GetXamlTypeByFullName(
        &self,
        fullname: &windows_core::HSTRING,
    ) -> windows_core::Result<super::Markup::IXamlType> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetXamlTypeByFullName)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(fullname),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn GetXmlnsDefinitions(
        &self,
    ) -> windows_core::Result<windows_core::Array<super::Markup::XmlnsDefinition>> {
        unsafe {
            let mut result__ = core::ptr::null_mut();
            let mut result_size__ = 0;
            (windows_core::Interface::vtable(self).GetXmlnsDefinitions)(
                windows_core::Interface::as_raw(self),
                &mut result_size__,
                &mut result__,
            )
            .map(|| {
                windows_core::Array::<super::Markup::XmlnsDefinition>::from_raw_parts(
                    result__.cast(),
                    result_size__,
                )
            })
        }
    }
    fn IXamlControlsXamlMetaDataProviderStatics<
        R,
        F: FnOnce(&IXamlControlsXamlMetaDataProviderStatics) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            XamlControlsXamlMetaDataProvider,
            IXamlControlsXamlMetaDataProviderStatics,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
#[cfg(feature = "UI_Xaml_Markup")]
impl windows_core::RuntimeType for XamlControlsXamlMetaDataProvider {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, super::Markup::IXamlMetadataProvider>();
}
#[cfg(feature = "UI_Xaml_Markup")]
unsafe impl windows_core::Interface for XamlControlsXamlMetaDataProvider {
    type Vtable = <super::Markup::IXamlMetadataProvider as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <super::Markup::IXamlMetadataProvider as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
#[cfg(feature = "UI_Xaml_Markup")]
impl windows_core::RuntimeName for XamlControlsXamlMetaDataProvider {
    const NAME: &'static str = "Microsoft.UI.Xaml.XamlTypeInfo.XamlControlsXamlMetaDataProvider";
}
#[cfg(feature = "UI_Xaml_Markup")]
unsafe impl Send for XamlControlsXamlMetaDataProvider {}
#[cfg(feature = "UI_Xaml_Markup")]
unsafe impl Sync for XamlControlsXamlMetaDataProvider {}
