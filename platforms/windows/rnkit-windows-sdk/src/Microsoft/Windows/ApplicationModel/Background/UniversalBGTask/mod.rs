windows_core::imp::define_winrt_interface!(
    ITask,
    ITask_Vtbl,
    0x89cf5f73_8195_590b_8158_bc7d2816ce16,
    b"Microsoft.Windows.ApplicationModel.Background.UniversalBGTask.ITask"
);
#[repr(C)]
#[doc(hidden)]
pub struct ITask_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
#[cfg(feature = "ApplicationModel_Background")]
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Task(windows_core::IUnknown);
#[cfg(feature = "ApplicationModel_Background")]
windows_core::imp::interface_hierarchy!(Task, windows_core::IUnknown, windows_core::IInspectable);
#[cfg(feature = "ApplicationModel_Background")]
windows_core::imp::required_hierarchy!(
    Task,
    super::super::super::super::super::Windows::ApplicationModel::Background::IBackgroundTask
);
#[cfg(feature = "ApplicationModel_Background")]
impl Task {
    pub fn new() -> windows_core::Result<Self> {
        Self::IActivationFactory(|f| f.ActivateInstance::<Self>())
    }
    fn IActivationFactory<
        R,
        F: FnOnce(&windows_core::imp::IGenericFactory) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<Task, windows_core::imp::IGenericFactory> =
            windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }    pub fn Run < P0 , > (& self , taskinstance : P0 ,) -> windows_core::Result < () > where P0 : windows_core::Param < super::super::super::super::super::Windows::ApplicationModel::Background::IBackgroundTaskInstance > ,{
        let this = & windows_core::Interface::cast::< super::super::super::super::super::Windows::ApplicationModel::Background::IBackgroundTask > (self) ? ;
        unsafe {
            (windows_core::Interface::vtable(this).Run)(
                windows_core::Interface::as_raw(this),
                taskinstance.param().abi(),
            )
            .ok()
        }
    }
}
#[cfg(feature = "ApplicationModel_Background")]
impl windows_core::RuntimeType for Task {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ITask>();
}
#[cfg(feature = "ApplicationModel_Background")]
unsafe impl windows_core::Interface for Task {
    type Vtable = <ITask as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ITask as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
#[cfg(feature = "ApplicationModel_Background")]
impl windows_core::RuntimeName for Task {
    const NAME: &'static str = "Microsoft.Windows.ApplicationModel.Background.UniversalBGTask.Task";
}
#[cfg(feature = "ApplicationModel_Background")]
unsafe impl Send for Task {}
#[cfg(feature = "ApplicationModel_Background")]
unsafe impl Sync for Task {}
