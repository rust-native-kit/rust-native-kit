#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DragDropManager(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    DragDropManager,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(
    DragDropManager,
    super::super::super::super::Windows::Foundation::IClosable
);
impl DragDropManager {
    pub fn Close(&self) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<
            super::super::super::super::Windows::Foundation::IClosable,
        >(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).Close)(windows_core::Interface::as_raw(this))
                .ok()
        }
    }
    pub fn AreConcurrentOperationsEnabled(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AreConcurrentOperationsEnabled)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetAreConcurrentOperationsEnabled(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetAreConcurrentOperationsEnabled)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn TargetRequested<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<DropOperationTargetRequestedEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            DropOperationTargetRequestedEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).TargetRequested)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveTargetRequested,
            ))
        }
    }
    #[cfg(all(feature = "UI_Composition", feature = "UI_Content"))]
    pub fn GetForIsland<P0>(content: P0) -> windows_core::Result<Self>
    where
        P0: windows_core::Param<super::super::Content::ContentIsland>,
    {
        Self::IDragDropManagerStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetForIsland)(
                windows_core::Interface::as_raw(this),
                content.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    #[cfg(all(feature = "UI_Composition", feature = "UI_Content"))]
    fn IDragDropManagerStatics<
        R,
        F: FnOnce(&IDragDropManagerStatics) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<DragDropManager, IDragDropManagerStatics> =
            windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for DragDropManager {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IDragDropManager>();
}
unsafe impl windows_core::Interface for DragDropManager {
    type Vtable = <IDragDropManager as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IDragDropManager as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for DragDropManager {
    const NAME: &'static str = "Microsoft.UI.Input.DragDrop.DragDropManager";
}
unsafe impl Send for DragDropManager {}
unsafe impl Sync for DragDropManager {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct DragDropModifiers(pub u32);
impl DragDropModifiers {
    pub const None: Self = Self(0);
    pub const Shift: Self = Self(1);
    pub const Control: Self = Self(2);
    pub const Alt: Self = Self(4);
    pub const LeftButton: Self = Self(8);
    pub const MiddleButton: Self = Self(16);
    pub const RightButton: Self = Self(32);
}
impl windows_core::imp::TypeKind for DragDropModifiers {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for DragDropModifiers {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.UI.Input.DragDrop.DragDropModifiers;u4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.UI.Input.DragDrop.DragDropModifiers",
    );
}
impl DragDropModifiers {
    pub const fn contains(&self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }
}
impl core::ops::BitOr for DragDropModifiers {
    type Output = Self;
    fn bitor(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}
impl core::ops::BitAnd for DragDropModifiers {
    type Output = Self;
    fn bitand(self, other: Self) -> Self {
        Self(self.0 & other.0)
    }
}
impl core::ops::BitOrAssign for DragDropModifiers {
    fn bitor_assign(&mut self, other: Self) {
        self.0.bitor_assign(other.0);
    }
}
impl core::ops::BitAndAssign for DragDropModifiers {
    fn bitand_assign(&mut self, other: Self) {
        self.0.bitand_assign(other.0);
    }
}
impl core::ops::Not for DragDropModifiers {
    type Output = Self;
    fn not(self) -> Self {
        Self(self.0.not())
    }
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DragInfo(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    DragInfo,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl DragInfo {
    #[cfg(feature = "ApplicationModel_DataTransfer")]
    pub fn AllowedOperations(
        &self,
    ) -> windows_core::Result<
        super::super::super::super::Windows::ApplicationModel::DataTransfer::DataPackageOperation,
    > {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AllowedOperations)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    #[cfg(feature = "ApplicationModel_DataTransfer")]
    pub fn Data(
        &self,
    ) -> windows_core::Result<
        super::super::super::super::Windows::ApplicationModel::DataTransfer::DataPackageView,
    > {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Data)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Modifiers(&self) -> windows_core::Result<DragDropModifiers> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Modifiers)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Position(
        &self,
    ) -> windows_core::Result<super::super::super::super::Windows::Foundation::Point> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Position)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
impl windows_core::RuntimeType for DragInfo {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IDragInfo>();
}
unsafe impl windows_core::Interface for DragInfo {
    type Vtable = <IDragInfo as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IDragInfo as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for DragInfo {
    const NAME: &'static str = "Microsoft.UI.Input.DragDrop.DragInfo";
}
unsafe impl Send for DragInfo {}
unsafe impl Sync for DragInfo {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DragOperation(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    DragOperation,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(
    DragOperation,
    super::super::super::super::Windows::Foundation::IClosable
);
impl DragOperation {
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
            DragOperation,
            windows_core::imp::IGenericFactory,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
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
    #[cfg(feature = "ApplicationModel_DataTransfer")]
    pub fn AllowedOperations(
        &self,
    ) -> windows_core::Result<
        super::super::super::super::Windows::ApplicationModel::DataTransfer::DataPackageOperation,
    > {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AllowedOperations)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    #[cfg(feature = "ApplicationModel_DataTransfer")]
    pub fn SetAllowedOperations(
        &self,
        value : super::super::super::super::Windows::ApplicationModel::DataTransfer::DataPackageOperation,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetAllowedOperations)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    #[cfg(feature = "ApplicationModel_DataTransfer")]
    pub fn Data(
        &self,
    ) -> windows_core::Result<
        super::super::super::super::Windows::ApplicationModel::DataTransfer::DataPackage,
    > {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Data)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn DragUIContentMode(&self) -> windows_core::Result<DragUIContentMode> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DragUIContentMode)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetDragUIContentMode(&self, value: DragUIContentMode) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetDragUIContentMode)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    #[cfg(feature = "Graphics_Imaging")]
    pub fn SetDragUIContentFromSoftwareBitmap<P0>(&self, bitmap: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<
                super::super::super::super::Windows::Graphics::Imaging::SoftwareBitmap,
            >,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetDragUIContentFromSoftwareBitmap)(
                windows_core::Interface::as_raw(self),
                bitmap.param().abi(),
            )
            .ok()
        }
    }
    #[cfg(feature = "Graphics_Imaging")]
    pub fn SetDragUIContentFromSoftwareBitmap2<P0>(
        &self,
        bitmap: P0,
        anchorpoint: super::super::super::super::Windows::Foundation::Point,
    ) -> windows_core::Result<()>
    where
        P0: windows_core::Param<
                super::super::super::super::Windows::Graphics::Imaging::SoftwareBitmap,
            >,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetDragUIContentFromSoftwareBitmap2)(
                windows_core::Interface::as_raw(self),
                bitmap.param().abi(),
                anchorpoint,
            )
            .ok()
        }
    }
    #[cfg(feature = "ApplicationModel_DataTransfer")]    pub fn StartAsync < P0 , P1 , > (& self , initialtarget : P0 , initialpointerpoint : P1 ,) -> windows_core::Result < windows_future::IAsyncOperation < super::super::super::super::Windows::ApplicationModel::DataTransfer::DataPackageOperation > > where P0 : windows_core::Param < DragDropManager > , P1 : windows_core::Param < super::PointerPoint > ,{
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).StartAsync)(
                windows_core::Interface::as_raw(self),
                initialtarget.param().abi(),
                initialpointerpoint.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
impl windows_core::RuntimeType for DragOperation {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IDragOperation>();
}
unsafe impl windows_core::Interface for DragOperation {
    type Vtable = <IDragOperation as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IDragOperation as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for DragOperation {
    const NAME: &'static str = "Microsoft.UI.Input.DragDrop.DragOperation";
}
unsafe impl Send for DragOperation {}
unsafe impl Sync for DragOperation {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct DragUIContentMode(pub i32);
impl DragUIContentMode {
    pub const Auto: Self = Self(0);
    pub const Deferred: Self = Self(1);
}
impl windows_core::imp::TypeKind for DragUIContentMode {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for DragUIContentMode {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.UI.Input.DragDrop.DragUIContentMode;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.UI.Input.DragDrop.DragUIContentMode",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DragUIOverride(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    DragUIOverride,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl DragUIOverride {
    pub fn Caption(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Caption)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SetCaption(&self, value: &windows_core::HSTRING) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetCaption)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(value),
            )
            .ok()
        }
    }
    pub fn IsCaptionVisible(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsCaptionVisible)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetIsCaptionVisible(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetIsCaptionVisible)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn IsContentVisible(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsContentVisible)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetIsContentVisible(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetIsContentVisible)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn IsGlyphVisible(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsGlyphVisible)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetIsGlyphVisible(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetIsGlyphVisible)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn Clear(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).Clear)(windows_core::Interface::as_raw(self))
                .ok()
        }
    }
    #[cfg(feature = "Graphics_Imaging")]
    pub fn SetContentFromSoftwareBitmap<P0>(&self, bitmap: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<
                super::super::super::super::Windows::Graphics::Imaging::SoftwareBitmap,
            >,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetContentFromSoftwareBitmap)(
                windows_core::Interface::as_raw(self),
                bitmap.param().abi(),
            )
            .ok()
        }
    }
    #[cfg(feature = "Graphics_Imaging")]
    pub fn SetContentFromSoftwareBitmap2<P0>(
        &self,
        bitmap: P0,
        anchorpoint: super::super::super::super::Windows::Foundation::Point,
    ) -> windows_core::Result<()>
    where
        P0: windows_core::Param<
                super::super::super::super::Windows::Graphics::Imaging::SoftwareBitmap,
            >,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetContentFromSoftwareBitmap2)(
                windows_core::Interface::as_raw(self),
                bitmap.param().abi(),
                anchorpoint,
            )
            .ok()
        }
    }
}
impl windows_core::RuntimeType for DragUIOverride {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IDragUIOverride>();
}
unsafe impl windows_core::Interface for DragUIOverride {
    type Vtable = <IDragUIOverride as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IDragUIOverride as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for DragUIOverride {
    const NAME: &'static str = "Microsoft.UI.Input.DragDrop.DragUIOverride";
}
unsafe impl Send for DragUIOverride {}
unsafe impl Sync for DragUIOverride {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DropOperationTargetRequestedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    DropOperationTargetRequestedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl DropOperationTargetRequestedEventArgs {
    pub fn SetTarget<P0>(&self, target: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<IDropOperationTarget>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetTarget)(
                windows_core::Interface::as_raw(self),
                target.param().abi(),
            )
            .ok()
        }
    }
}
impl windows_core::RuntimeType for DropOperationTargetRequestedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IDropOperationTargetRequestedEventArgs>();
}
unsafe impl windows_core::Interface for DropOperationTargetRequestedEventArgs {
    type Vtable = <IDropOperationTargetRequestedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <IDropOperationTargetRequestedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for DropOperationTargetRequestedEventArgs {
    const NAME: &'static str = "Microsoft.UI.Input.DragDrop.DropOperationTargetRequestedEventArgs";
}
unsafe impl Send for DropOperationTargetRequestedEventArgs {}
unsafe impl Sync for DropOperationTargetRequestedEventArgs {}
windows_core::imp::define_winrt_interface!(
    IDragDropManager,
    IDragDropManager_Vtbl,
    0x4fea9efc_b073_5fbe_9c95_a4113ef6393f,
    b"Microsoft.UI.Input.DragDrop.IDragDropManager"
);
#[repr(C)]
#[doc(hidden)]
pub struct IDragDropManager_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub AreConcurrentOperationsEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetAreConcurrentOperationsEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub TargetRequested: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveTargetRequested:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IDragDropManagerStatics,
    IDragDropManagerStatics_Vtbl,
    0x5587c863_57d7_5d0f_8ea9_e5dcf06a0f83,
    b"Microsoft.UI.Input.DragDrop.IDragDropManagerStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct IDragDropManagerStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    #[cfg(all(feature = "UI_Composition", feature = "UI_Content"))]
    pub GetForIsland: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(all(feature = "UI_Composition", feature = "UI_Content")))]
    GetForIsland: usize,
}
windows_core::imp::define_winrt_interface!(
    IDragInfo,
    IDragInfo_Vtbl,
    0x7507d891_62a8_5a79_a880_ac7353d001ec,
    b"Microsoft.UI.Input.DragDrop.IDragInfo"
);
#[repr(C)]
#[doc(hidden)]
pub struct IDragInfo_Vtbl where { pub base__ : windows_core::IInspectable_Vtbl , # [cfg (feature = "ApplicationModel_DataTransfer")] pub AllowedOperations : unsafe extern "system" fn (* mut core::ffi::c_void , * mut super::super::super::super::Windows::ApplicationModel::DataTransfer::DataPackageOperation) -> windows_core::HRESULT , # [cfg (not (feature = "ApplicationModel_DataTransfer"))] AllowedOperations : usize , # [cfg (feature = "ApplicationModel_DataTransfer")] pub Data : unsafe extern "system" fn (* mut core::ffi::c_void , * mut * mut core::ffi::c_void) -> windows_core::HRESULT , # [cfg (not (feature = "ApplicationModel_DataTransfer"))] Data : usize , pub Modifiers : unsafe extern "system" fn (* mut core::ffi::c_void , * mut DragDropModifiers) -> windows_core::HRESULT , pub Position : unsafe extern "system" fn (* mut core::ffi::c_void , * mut super::super::super::super::Windows::Foundation::Point) -> windows_core::HRESULT , }
windows_core::imp::define_winrt_interface!(
    IDragOperation,
    IDragOperation_Vtbl,
    0xef122288_7984_53d3_8488_133dcd3de793,
    b"Microsoft.UI.Input.DragDrop.IDragOperation"
);
#[repr(C)]
#[doc(hidden)]
pub struct IDragOperation_Vtbl where { pub base__ : windows_core::IInspectable_Vtbl , # [cfg (feature = "ApplicationModel_DataTransfer")] pub AllowedOperations : unsafe extern "system" fn (* mut core::ffi::c_void , * mut super::super::super::super::Windows::ApplicationModel::DataTransfer::DataPackageOperation) -> windows_core::HRESULT , # [cfg (not (feature = "ApplicationModel_DataTransfer"))] AllowedOperations : usize , # [cfg (feature = "ApplicationModel_DataTransfer")] pub SetAllowedOperations : unsafe extern "system" fn (* mut core::ffi::c_void , super::super::super::super::Windows::ApplicationModel::DataTransfer::DataPackageOperation ,) -> windows_core::HRESULT , # [cfg (not (feature = "ApplicationModel_DataTransfer"))] SetAllowedOperations : usize , # [cfg (feature = "ApplicationModel_DataTransfer")] pub Data : unsafe extern "system" fn (* mut core::ffi::c_void , * mut * mut core::ffi::c_void) -> windows_core::HRESULT , # [cfg (not (feature = "ApplicationModel_DataTransfer"))] Data : usize , pub DragUIContentMode : unsafe extern "system" fn (* mut core::ffi::c_void , * mut DragUIContentMode) -> windows_core::HRESULT , pub SetDragUIContentMode : unsafe extern "system" fn (* mut core::ffi::c_void , DragUIContentMode ,) -> windows_core::HRESULT , # [cfg (feature = "Graphics_Imaging")] pub SetDragUIContentFromSoftwareBitmap : unsafe extern "system" fn (* mut core::ffi::c_void , * mut core::ffi::c_void ,) -> windows_core::HRESULT , # [cfg (not (feature = "Graphics_Imaging"))] SetDragUIContentFromSoftwareBitmap : usize , # [cfg (feature = "Graphics_Imaging")] pub SetDragUIContentFromSoftwareBitmap2 : unsafe extern "system" fn (* mut core::ffi::c_void , * mut core::ffi::c_void , super::super::super::super::Windows::Foundation::Point ,) -> windows_core::HRESULT , # [cfg (not (feature = "Graphics_Imaging"))] SetDragUIContentFromSoftwareBitmap2 : usize , # [cfg (feature = "ApplicationModel_DataTransfer")] pub StartAsync : unsafe extern "system" fn (* mut core::ffi::c_void , * mut core::ffi::c_void , * mut core::ffi::c_void , * mut * mut core::ffi::c_void) -> windows_core::HRESULT , # [cfg (not (feature = "ApplicationModel_DataTransfer"))] StartAsync : usize , }
windows_core::imp::define_winrt_interface!(
    IDragUIOverride,
    IDragUIOverride_Vtbl,
    0x8432fbac_a17f_5a95_8f56_fb432280b54d,
    b"Microsoft.UI.Input.DragDrop.IDragUIOverride"
);
#[repr(C)]
#[doc(hidden)]
pub struct IDragUIOverride_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Caption: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetCaption: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub IsCaptionVisible:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetIsCaptionVisible:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub IsContentVisible:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetIsContentVisible:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub IsGlyphVisible:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetIsGlyphVisible:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub Clear: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    #[cfg(feature = "Graphics_Imaging")]
    pub SetContentFromSoftwareBitmap: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Graphics_Imaging"))]
    SetContentFromSoftwareBitmap: usize,
    #[cfg(feature = "Graphics_Imaging")]
    pub SetContentFromSoftwareBitmap2: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        super::super::super::super::Windows::Foundation::Point,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Graphics_Imaging"))]
    SetContentFromSoftwareBitmap2: usize,
}
windows_core::imp::define_winrt_interface!(
    IDropOperationTarget,
    IDropOperationTarget_Vtbl,
    0x1c2707d9_0065_53c7_bbfb_50850378caf3,
    b"Microsoft.UI.Input.DragDrop.IDropOperationTarget"
);
windows_core::imp::interface_hierarchy!(
    IDropOperationTarget,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl IDropOperationTarget {
    #[cfg(feature = "ApplicationModel_DataTransfer")]    pub fn DropAsync < P0 , > (& self , draginfo : P0 ,) -> windows_core::Result < windows_future::IAsyncOperation < super::super::super::super::Windows::ApplicationModel::DataTransfer::DataPackageOperation > > where P0 : windows_core::Param < DragInfo > ,{
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DropAsync)(
                windows_core::Interface::as_raw(self),
                draginfo.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    #[cfg(feature = "ApplicationModel_DataTransfer")]    pub fn EnterAsync < P0 , P1 , > (& self , draginfo : P0 , draguioverride : P1 ,) -> windows_core::Result < windows_future::IAsyncOperation < super::super::super::super::Windows::ApplicationModel::DataTransfer::DataPackageOperation > > where P0 : windows_core::Param < DragInfo > , P1 : windows_core::Param < DragUIOverride > ,{
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).EnterAsync)(
                windows_core::Interface::as_raw(self),
                draginfo.param().abi(),
                draguioverride.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn LeaveAsync<P0>(&self, draginfo: P0) -> windows_core::Result<windows_future::IAsyncAction>
    where
        P0: windows_core::Param<DragInfo>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).LeaveAsync)(
                windows_core::Interface::as_raw(self),
                draginfo.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    #[cfg(feature = "ApplicationModel_DataTransfer")]    pub fn OverAsync < P0 , P1 , > (& self , draginfo : P0 , draguioverride : P1 ,) -> windows_core::Result < windows_future::IAsyncOperation < super::super::super::super::Windows::ApplicationModel::DataTransfer::DataPackageOperation > > where P0 : windows_core::Param < DragInfo > , P1 : windows_core::Param < DragUIOverride > ,{
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).OverAsync)(
                windows_core::Interface::as_raw(self),
                draginfo.param().abi(),
                draguioverride.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[cfg(feature = "ApplicationModel_DataTransfer")]
impl windows_core::RuntimeName for IDropOperationTarget {
    const NAME: &'static str = "Microsoft.UI.Input.DragDrop.IDropOperationTarget";
}
#[cfg(feature = "ApplicationModel_DataTransfer")]
pub trait IDropOperationTarget_Impl: windows_core::IUnknownImpl {
    fn DropAsync (& self , dragInfo : windows_core::Ref < DragInfo >) -> windows_core::Result < windows_future::IAsyncOperation < super::super::super::super::Windows::ApplicationModel::DataTransfer::DataPackageOperation > > ;
    fn EnterAsync (& self , dragInfo : windows_core::Ref < DragInfo > , dragUIOverride : windows_core::Ref < DragUIOverride >) -> windows_core::Result < windows_future::IAsyncOperation < super::super::super::super::Windows::ApplicationModel::DataTransfer::DataPackageOperation > > ;
    fn LeaveAsync(
        &self,
        dragInfo: windows_core::Ref<DragInfo>,
    ) -> windows_core::Result<windows_future::IAsyncAction>;
    fn OverAsync (& self , dragInfo : windows_core::Ref < DragInfo > , dragUIOverride : windows_core::Ref < DragUIOverride >) -> windows_core::Result < windows_future::IAsyncOperation < super::super::super::super::Windows::ApplicationModel::DataTransfer::DataPackageOperation > > ;
}
#[cfg(feature = "ApplicationModel_DataTransfer")]
impl IDropOperationTarget_Vtbl {
    pub const fn new<Identity: IDropOperationTarget_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn DropAsync<
            Identity: IDropOperationTarget_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            draginfo: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IDropOperationTarget_Impl::DropAsync(
                    this,
                    core::mem::transmute_copy(&draginfo),
                ) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn EnterAsync<
            Identity: IDropOperationTarget_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            draginfo: *mut core::ffi::c_void,
            draguioverride: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IDropOperationTarget_Impl::EnterAsync(
                    this,
                    core::mem::transmute_copy(&draginfo),
                    core::mem::transmute_copy(&draguioverride),
                ) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn LeaveAsync<
            Identity: IDropOperationTarget_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            draginfo: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IDropOperationTarget_Impl::LeaveAsync(
                    this,
                    core::mem::transmute_copy(&draginfo),
                ) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn OverAsync<
            Identity: IDropOperationTarget_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            draginfo: *mut core::ffi::c_void,
            draguioverride: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IDropOperationTarget_Impl::OverAsync(
                    this,
                    core::mem::transmute_copy(&draginfo),
                    core::mem::transmute_copy(&draguioverride),
                ) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            DropAsync: DropAsync::<Identity, OFFSET>,
            EnterAsync: EnterAsync::<Identity, OFFSET>,
            LeaveAsync: LeaveAsync::<Identity, OFFSET>,
            OverAsync: OverAsync::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IDropOperationTarget as windows_core::Interface>::IID
    }
}
#[repr(C)]
#[doc(hidden)]
pub struct IDropOperationTarget_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    #[cfg(feature = "ApplicationModel_DataTransfer")]
    pub DropAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "ApplicationModel_DataTransfer"))]
    DropAsync: usize,
    #[cfg(feature = "ApplicationModel_DataTransfer")]
    pub EnterAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "ApplicationModel_DataTransfer"))]
    EnterAsync: usize,
    pub LeaveAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(feature = "ApplicationModel_DataTransfer")]
    pub OverAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "ApplicationModel_DataTransfer"))]
    OverAsync: usize,
}
windows_core::imp::define_winrt_interface!(
    IDropOperationTargetRequestedEventArgs,
    IDropOperationTargetRequestedEventArgs_Vtbl,
    0xf61c5b62_720e_59ff_ad0b_e77fc5b8a4a3,
    b"Microsoft.UI.Input.DragDrop.IDropOperationTargetRequestedEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct IDropOperationTargetRequestedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub SetTarget: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
