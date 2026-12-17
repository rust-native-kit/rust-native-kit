#[cfg(feature = "Windows_ApplicationModel_Background_UniversalBGTask")]
pub mod UniversalBGTask;
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BackgroundTaskBuilder(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    BackgroundTaskBuilder,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl BackgroundTaskBuilder {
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
            BackgroundTaskBuilder,
            windows_core::imp::IGenericFactory,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    #[cfg(feature = "ApplicationModel_Background")]    pub fn SetTrigger < P0 , > (& self , trigger : P0 ,) -> windows_core::Result < () > where P0 : windows_core::Param < super::super::super::super::Windows::ApplicationModel::Background::IBackgroundTrigger > ,{
        unsafe {
            (windows_core::Interface::vtable(self).SetTrigger)(
                windows_core::Interface::as_raw(self),
                trigger.param().abi(),
            )
            .ok()
        }
    }
    pub fn SetTaskEntryPointClsid(&self, clsid: windows_core::GUID) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetTaskEntryPointClsid)(
                windows_core::Interface::as_raw(self),
                clsid,
            )
            .ok()
        }
    }
    #[cfg(feature = "ApplicationModel_Background")]    pub fn AddCondition < P0 , > (& self , condition : P0 ,) -> windows_core::Result < () > where P0 : windows_core::Param < super::super::super::super::Windows::ApplicationModel::Background::IBackgroundCondition > ,{
        unsafe {
            (windows_core::Interface::vtable(self).AddCondition)(
                windows_core::Interface::as_raw(self),
                condition.param().abi(),
            )
            .ok()
        }
    }
    pub fn SetName(&self, value: &windows_core::HSTRING) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetName)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(value),
            )
            .ok()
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
    #[cfg(feature = "ApplicationModel_Background")]    pub fn SetTaskGroup < P0 , > (& self , value : P0 ,) -> windows_core::Result < () > where P0 : windows_core::Param < super::super::super::super::Windows::ApplicationModel::Background::BackgroundTaskRegistrationGroup > ,{
        unsafe {
            (windows_core::Interface::vtable(self).SetTaskGroup)(
                windows_core::Interface::as_raw(self),
                value.param().abi(),
            )
            .ok()
        }
    }
    #[cfg(feature = "ApplicationModel_Background")]    pub fn TaskGroup < > (& self ,) -> windows_core::Result < super::super::super::super::Windows::ApplicationModel::Background::BackgroundTaskRegistrationGroup >{
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).TaskGroup)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    #[cfg(feature = "ApplicationModel_Background")]    pub fn Register < > (& self ,) -> windows_core::Result < super::super::super::super::Windows::ApplicationModel::Background::BackgroundTaskRegistration >{
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Register)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    #[cfg(feature = "ApplicationModel_Background")]    pub fn Register2 < > (& self , name : & windows_core::HSTRING ,) -> windows_core::Result < super::super::super::super::Windows::ApplicationModel::Background::BackgroundTaskRegistration >{
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Register2)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(name),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
impl windows_core::RuntimeType for BackgroundTaskBuilder {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IBackgroundTaskBuilder>();
}
unsafe impl windows_core::Interface for BackgroundTaskBuilder {
    type Vtable = <IBackgroundTaskBuilder as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IBackgroundTaskBuilder as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for BackgroundTaskBuilder {
    const NAME: &'static str =
        "Microsoft.Windows.ApplicationModel.Background.BackgroundTaskBuilder";
}
unsafe impl Send for BackgroundTaskBuilder {}
unsafe impl Sync for BackgroundTaskBuilder {}
windows_core::imp::define_winrt_interface!(
    IBackgroundTaskBuilder,
    IBackgroundTaskBuilder_Vtbl,
    0x32a355a0_75ca_5cb8_9f8e_2c4ea62d1ee3,
    b"Microsoft.Windows.ApplicationModel.Background.IBackgroundTaskBuilder"
);
#[repr(C)]
#[doc(hidden)]
pub struct IBackgroundTaskBuilder_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    #[cfg(feature = "ApplicationModel_Background")]
    pub SetTrigger: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "ApplicationModel_Background"))]
    SetTrigger: usize,
    pub SetTaskEntryPointClsid: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        windows_core::GUID,
    ) -> windows_core::HRESULT,
    #[cfg(feature = "ApplicationModel_Background")]
    pub AddCondition: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "ApplicationModel_Background"))]
    AddCondition: usize,
    pub SetName: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Name: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(feature = "ApplicationModel_Background")]
    pub SetTaskGroup: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "ApplicationModel_Background"))]
    SetTaskGroup: usize,
    #[cfg(feature = "ApplicationModel_Background")]
    pub TaskGroup: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "ApplicationModel_Background"))]
    TaskGroup: usize,
    #[cfg(feature = "ApplicationModel_Background")]
    pub Register: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "ApplicationModel_Background"))]
    Register: usize,
    #[cfg(feature = "ApplicationModel_Background")]
    pub Register2: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "ApplicationModel_Background"))]
    Register2: usize,
}
