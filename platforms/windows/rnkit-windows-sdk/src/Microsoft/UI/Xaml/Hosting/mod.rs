#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DesktopWindowXamlSource(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    DesktopWindowXamlSource,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(
    DesktopWindowXamlSource,
    super::super::super::super::Windows::Foundation::IClosable
);
impl DesktopWindowXamlSource {
    pub fn Close(&self) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<
            super::super::super::super::Windows::Foundation::IClosable,
        >(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).Close)(windows_core::Interface::as_raw(this))
                .ok()
        }
    }
    #[cfg(feature = "UI_Composition")]
    pub fn Content(&self) -> windows_core::Result<super::UIElement> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Content)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    #[cfg(feature = "UI_Composition")]
    pub fn SetContent<P0>(&self, value: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<super::UIElement>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetContent)(
                windows_core::Interface::as_raw(self),
                value.param().abi(),
            )
            .ok()
        }
    }
    pub fn HasFocus(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).HasFocus)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    #[cfg(feature = "UI_Xaml_Media")]
    pub fn SystemBackdrop(&self) -> windows_core::Result<super::Media::SystemBackdrop> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).SystemBackdrop)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    #[cfg(feature = "UI_Xaml_Media")]
    pub fn SetSystemBackdrop<P0>(&self, value: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<super::Media::SystemBackdrop>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetSystemBackdrop)(
                windows_core::Interface::as_raw(self),
                value.param().abi(),
            )
            .ok()
        }
    }
    #[cfg(feature = "UI_Content")]
    pub fn SiteBridge(
        &self,
    ) -> windows_core::Result<super::super::Content::DesktopChildSiteBridge> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).SiteBridge)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn TakeFocusRequested<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<Self>,
                windows_core::Ref<DesktopWindowXamlSourceTakeFocusRequestedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            DesktopWindowXamlSourceTakeFocusRequestedEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).TakeFocusRequested)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveTakeFocusRequested,
            ))
        }
    }
    pub fn GotFocus<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<DesktopWindowXamlSourceGotFocusEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            DesktopWindowXamlSourceGotFocusEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).GotFocus)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveGotFocus,
            ))
        }
    }
    pub fn NavigateFocus<P0>(
        &self,
        request: P0,
    ) -> windows_core::Result<XamlSourceFocusNavigationResult>
    where
        P0: windows_core::Param<XamlSourceFocusNavigationRequest>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).NavigateFocus)(
                windows_core::Interface::as_raw(self),
                request.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Initialize(&self, parentwindowid: super::super::WindowId) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).Initialize)(
                windows_core::Interface::as_raw(self),
                parentwindowid,
            )
            .ok()
        }
    }
    pub fn ShouldConstrainPopupsToWorkArea(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<IDesktopWindowXamlSource2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).ShouldConstrainPopupsToWorkArea)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetShouldConstrainPopupsToWorkArea(&self, value: bool) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<IDesktopWindowXamlSource2>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetShouldConstrainPopupsToWorkArea)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    pub fn new() -> windows_core::Result<Self> {
        Self::IDesktopWindowXamlSourceFactory(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateInstance)(
                windows_core::Interface::as_raw(this),
                core::ptr::null_mut(),
                &mut None::<windows_core::IInspectable> as *mut _ as _,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub fn compose<T>(compose: T) -> windows_core::Result<Self>
    where
        T: windows_core::Compose,
    {
        Self::IDesktopWindowXamlSourceFactory(|this| unsafe {
            let (derived__, base__) = windows_core::Compose::compose(compose);
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateInstance)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(&derived__),
                base__ as *mut _ as _,
                &mut result__,
            )
            .ok()?;
            let _ = &derived__;
            windows_core::imp::from_abi(result__)
        })
    }
    fn IDesktopWindowXamlSourceFactory<
        R,
        F: FnOnce(&IDesktopWindowXamlSourceFactory) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            DesktopWindowXamlSource,
            IDesktopWindowXamlSourceFactory,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for DesktopWindowXamlSource {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IDesktopWindowXamlSource>();
}
unsafe impl windows_core::Interface for DesktopWindowXamlSource {
    type Vtable = <IDesktopWindowXamlSource as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IDesktopWindowXamlSource as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for DesktopWindowXamlSource {
    const NAME: &'static str = "Microsoft.UI.Xaml.Hosting.DesktopWindowXamlSource";
}
unsafe impl Send for DesktopWindowXamlSource {}
unsafe impl Sync for DesktopWindowXamlSource {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DesktopWindowXamlSourceGotFocusEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    DesktopWindowXamlSourceGotFocusEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl DesktopWindowXamlSourceGotFocusEventArgs {
    pub fn Request(&self) -> windows_core::Result<XamlSourceFocusNavigationRequest> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Request)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
impl windows_core::RuntimeType for DesktopWindowXamlSourceGotFocusEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<
        Self,
        IDesktopWindowXamlSourceGotFocusEventArgs,
    >();
}
unsafe impl windows_core::Interface for DesktopWindowXamlSourceGotFocusEventArgs {
    type Vtable = <IDesktopWindowXamlSourceGotFocusEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <IDesktopWindowXamlSourceGotFocusEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for DesktopWindowXamlSourceGotFocusEventArgs {
    const NAME: &'static str = "Microsoft.UI.Xaml.Hosting.DesktopWindowXamlSourceGotFocusEventArgs";
}
unsafe impl Send for DesktopWindowXamlSourceGotFocusEventArgs {}
unsafe impl Sync for DesktopWindowXamlSourceGotFocusEventArgs {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DesktopWindowXamlSourceTakeFocusRequestedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    DesktopWindowXamlSourceTakeFocusRequestedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl DesktopWindowXamlSourceTakeFocusRequestedEventArgs {
    pub fn Request(&self) -> windows_core::Result<XamlSourceFocusNavigationRequest> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Request)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
impl windows_core::RuntimeType for DesktopWindowXamlSourceTakeFocusRequestedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<
        Self,
        IDesktopWindowXamlSourceTakeFocusRequestedEventArgs,
    >();
}
unsafe impl windows_core::Interface for DesktopWindowXamlSourceTakeFocusRequestedEventArgs {
    type Vtable =
        <IDesktopWindowXamlSourceTakeFocusRequestedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <IDesktopWindowXamlSourceTakeFocusRequestedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for DesktopWindowXamlSourceTakeFocusRequestedEventArgs {
    const NAME: &'static str =
        "Microsoft.UI.Xaml.Hosting.DesktopWindowXamlSourceTakeFocusRequestedEventArgs";
}
unsafe impl Send for DesktopWindowXamlSourceTakeFocusRequestedEventArgs {}
unsafe impl Sync for DesktopWindowXamlSourceTakeFocusRequestedEventArgs {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ElementCompositionPreview(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    ElementCompositionPreview,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl ElementCompositionPreview {
    #[cfg(feature = "UI_Composition")]
    pub fn GetElementVisual<P0>(
        element: P0,
    ) -> windows_core::Result<super::super::Composition::Visual>
    where
        P0: windows_core::Param<super::UIElement>,
    {
        Self::IElementCompositionPreviewStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetElementVisual)(
                windows_core::Interface::as_raw(this),
                element.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    #[cfg(feature = "UI_Composition")]
    pub fn GetElementChildVisual<P0>(
        element: P0,
    ) -> windows_core::Result<super::super::Composition::Visual>
    where
        P0: windows_core::Param<super::UIElement>,
    {
        Self::IElementCompositionPreviewStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetElementChildVisual)(
                windows_core::Interface::as_raw(this),
                element.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    #[cfg(feature = "UI_Composition")]
    pub fn SetElementChildVisual<P0, P1>(element: P0, visual: P1) -> windows_core::Result<()>
    where
        P0: windows_core::Param<super::UIElement>,
        P1: windows_core::Param<super::super::Composition::Visual>,
    {
        Self::IElementCompositionPreviewStatics(|this| unsafe {
            (windows_core::Interface::vtable(this).SetElementChildVisual)(
                windows_core::Interface::as_raw(this),
                element.param().abi(),
                visual.param().abi(),
            )
            .ok()
        })
    }
    #[cfg(all(feature = "UI_Composition", feature = "_rnkit_controls"))]
    pub fn GetScrollViewerManipulationPropertySet<P0>(
        scrollviewer: P0,
    ) -> windows_core::Result<super::super::Composition::CompositionPropertySet>
    where
        P0: windows_core::Param<super::Controls::ScrollViewer>,
    {
        Self::IElementCompositionPreviewStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetScrollViewerManipulationPropertySet)(
                windows_core::Interface::as_raw(this),
                scrollviewer.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    #[cfg(feature = "UI_Composition")]
    pub fn SetImplicitShowAnimation<P0, P1>(element: P0, animation: P1) -> windows_core::Result<()>
    where
        P0: windows_core::Param<super::UIElement>,
        P1: windows_core::Param<super::super::Composition::ICompositionAnimationBase>,
    {
        Self::IElementCompositionPreviewStatics(|this| unsafe {
            (windows_core::Interface::vtable(this).SetImplicitShowAnimation)(
                windows_core::Interface::as_raw(this),
                element.param().abi(),
                animation.param().abi(),
            )
            .ok()
        })
    }
    #[cfg(feature = "UI_Composition")]
    pub fn SetImplicitHideAnimation<P0, P1>(element: P0, animation: P1) -> windows_core::Result<()>
    where
        P0: windows_core::Param<super::UIElement>,
        P1: windows_core::Param<super::super::Composition::ICompositionAnimationBase>,
    {
        Self::IElementCompositionPreviewStatics(|this| unsafe {
            (windows_core::Interface::vtable(this).SetImplicitHideAnimation)(
                windows_core::Interface::as_raw(this),
                element.param().abi(),
                animation.param().abi(),
            )
            .ok()
        })
    }
    #[cfg(feature = "UI_Composition")]
    pub fn SetIsTranslationEnabled<P0>(element: P0, value: bool) -> windows_core::Result<()>
    where
        P0: windows_core::Param<super::UIElement>,
    {
        Self::IElementCompositionPreviewStatics(|this| unsafe {
            (windows_core::Interface::vtable(this).SetIsTranslationEnabled)(
                windows_core::Interface::as_raw(this),
                element.param().abi(),
                value,
            )
            .ok()
        })
    }
    #[cfg(feature = "UI_Composition")]
    pub fn GetPointerPositionPropertySet<P0>(
        targetelement: P0,
    ) -> windows_core::Result<super::super::Composition::CompositionPropertySet>
    where
        P0: windows_core::Param<super::UIElement>,
    {
        Self::IElementCompositionPreviewStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetPointerPositionPropertySet)(
                windows_core::Interface::as_raw(this),
                targetelement.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    #[cfg(any(
        feature = "UI_Composition",
        all(feature = "UI_Composition", feature = "_rnkit_controls")
    ))]
    fn IElementCompositionPreviewStatics<
        R,
        F: FnOnce(&IElementCompositionPreviewStatics) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            ElementCompositionPreview,
            IElementCompositionPreviewStatics,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for ElementCompositionPreview {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IElementCompositionPreview>();
}
unsafe impl windows_core::Interface for ElementCompositionPreview {
    type Vtable = <IElementCompositionPreview as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IElementCompositionPreview as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for ElementCompositionPreview {
    const NAME: &'static str = "Microsoft.UI.Xaml.Hosting.ElementCompositionPreview";
}
unsafe impl Send for ElementCompositionPreview {}
unsafe impl Sync for ElementCompositionPreview {}
windows_core::imp::define_winrt_interface!(
    IDesktopWindowXamlSource,
    IDesktopWindowXamlSource_Vtbl,
    0x553af92c_1381_51d6_bee0_f34beb042ea8,
    b"Microsoft.UI.Xaml.Hosting.IDesktopWindowXamlSource"
);
#[repr(C)]
#[doc(hidden)]
pub struct IDesktopWindowXamlSource_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    #[cfg(feature = "UI_Composition")]
    pub Content: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI_Composition"))]
    Content: usize,
    #[cfg(feature = "UI_Composition")]
    pub SetContent: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI_Composition"))]
    SetContent: usize,
    pub HasFocus:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    #[cfg(feature = "UI_Xaml_Media")]
    pub SystemBackdrop: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI_Xaml_Media"))]
    SystemBackdrop: usize,
    #[cfg(feature = "UI_Xaml_Media")]
    pub SetSystemBackdrop: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI_Xaml_Media"))]
    SetSystemBackdrop: usize,
    #[cfg(feature = "UI_Content")]
    pub SiteBridge: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI_Content"))]
    SiteBridge: usize,
    pub TakeFocusRequested: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveTakeFocusRequested:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub GotFocus: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveGotFocus:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub NavigateFocus: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Initialize: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        super::super::WindowId,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IDesktopWindowXamlSource2,
    IDesktopWindowXamlSource2_Vtbl,
    0xfb02b9f1_8588_5bd3_8951_4664a675d872,
    b"Microsoft.UI.Xaml.Hosting.IDesktopWindowXamlSource2"
);
#[repr(C)]
#[doc(hidden)]
pub struct IDesktopWindowXamlSource2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub ShouldConstrainPopupsToWorkArea:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetShouldConstrainPopupsToWorkArea:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IDesktopWindowXamlSourceFactory,
    IDesktopWindowXamlSourceFactory_Vtbl,
    0x7d2db617_14e7_5d49_aeec_ae10887e595d,
    b"Microsoft.UI.Xaml.Hosting.IDesktopWindowXamlSourceFactory"
);
#[repr(C)]
#[doc(hidden)]
pub struct IDesktopWindowXamlSourceFactory_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CreateInstance: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IDesktopWindowXamlSourceGotFocusEventArgs,
    IDesktopWindowXamlSourceGotFocusEventArgs_Vtbl,
    0xcc63d863_2071_5f6b_aef9_c0ba35f3b8df,
    b"Microsoft.UI.Xaml.Hosting.IDesktopWindowXamlSourceGotFocusEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct IDesktopWindowXamlSourceGotFocusEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Request: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IDesktopWindowXamlSourceTakeFocusRequestedEventArgs,
    IDesktopWindowXamlSourceTakeFocusRequestedEventArgs_Vtbl,
    0x4f5a0e2c_4ddc_5c03_939f_6f3bda560363,
    b"Microsoft.UI.Xaml.Hosting.IDesktopWindowXamlSourceTakeFocusRequestedEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct IDesktopWindowXamlSourceTakeFocusRequestedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Request: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IElementCompositionPreview,
    IElementCompositionPreview_Vtbl,
    0xc8ad1ef4_a93f_5a25_85bd_7c498d9856d3,
    b"Microsoft.UI.Xaml.Hosting.IElementCompositionPreview"
);
#[repr(C)]
#[doc(hidden)]
pub struct IElementCompositionPreview_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IElementCompositionPreviewStatics,
    IElementCompositionPreviewStatics_Vtbl,
    0x84da5a6c_0cfa_532b_9b15_ccd986374342,
    b"Microsoft.UI.Xaml.Hosting.IElementCompositionPreviewStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct IElementCompositionPreviewStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    #[cfg(feature = "UI_Composition")]
    pub GetElementVisual: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI_Composition"))]
    GetElementVisual: usize,
    #[cfg(feature = "UI_Composition")]
    pub GetElementChildVisual: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI_Composition"))]
    GetElementChildVisual: usize,
    #[cfg(feature = "UI_Composition")]
    pub SetElementChildVisual: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI_Composition"))]
    SetElementChildVisual: usize,
    #[cfg(all(feature = "UI_Composition", feature = "_rnkit_controls"))]
    pub GetScrollViewerManipulationPropertySet: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    )
        -> windows_core::HRESULT,
    #[cfg(not(all(feature = "UI_Composition", feature = "_rnkit_controls")))]
    GetScrollViewerManipulationPropertySet: usize,
    #[cfg(feature = "UI_Composition")]
    pub SetImplicitShowAnimation: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI_Composition"))]
    SetImplicitShowAnimation: usize,
    #[cfg(feature = "UI_Composition")]
    pub SetImplicitHideAnimation: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI_Composition"))]
    SetImplicitHideAnimation: usize,
    #[cfg(feature = "UI_Composition")]
    pub SetIsTranslationEnabled: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        bool,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI_Composition"))]
    SetIsTranslationEnabled: usize,
    #[cfg(feature = "UI_Composition")]
    pub GetPointerPositionPropertySet: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI_Composition"))]
    GetPointerPositionPropertySet: usize,
}
windows_core::imp::define_winrt_interface!(
    IWindowsXamlManager,
    IWindowsXamlManager_Vtbl,
    0x85a2e562_7e8f_5333_a104_a3e672a2ffee,
    b"Microsoft.UI.Xaml.Hosting.IWindowsXamlManager"
);
#[repr(C)]
#[doc(hidden)]
pub struct IWindowsXamlManager_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IWindowsXamlManager2,
    IWindowsXamlManager2_Vtbl,
    0xbd67cff5_b887_56da_b0a2_dad10a6520e9,
    b"Microsoft.UI.Xaml.Hosting.IWindowsXamlManager2"
);
#[repr(C)]
#[doc(hidden)]
pub struct IWindowsXamlManager2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub XamlShutdownCompletedOnThread: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveXamlShutdownCompletedOnThread:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IWindowsXamlManagerStatics,
    IWindowsXamlManagerStatics_Vtbl,
    0x56cb591d_de97_539f_881d_8ccdc44fa6c4,
    b"Microsoft.UI.Xaml.Hosting.IWindowsXamlManagerStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct IWindowsXamlManagerStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub InitializeForCurrentThread: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IWindowsXamlManagerStatics2,
    IWindowsXamlManagerStatics2_Vtbl,
    0x1062430e_0898_5240_ba52_89d9225e7e58,
    b"Microsoft.UI.Xaml.Hosting.IWindowsXamlManagerStatics2"
);
#[repr(C)]
#[doc(hidden)]
pub struct IWindowsXamlManagerStatics2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub GetForCurrentThread: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IXamlShutdownCompletedOnThreadEventArgs,
    IXamlShutdownCompletedOnThreadEventArgs_Vtbl,
    0xaccd20e5_3576_5262_a3dd_990657681f1f,
    b"Microsoft.UI.Xaml.Hosting.IXamlShutdownCompletedOnThreadEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct IXamlShutdownCompletedOnThreadEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub GetDispatcherQueueDeferral: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IXamlSourceFocusNavigationRequest,
    IXamlSourceFocusNavigationRequest_Vtbl,
    0xc883ea8b_4ce2_58be_b547_66dedf620312,
    b"Microsoft.UI.Xaml.Hosting.IXamlSourceFocusNavigationRequest"
);
#[repr(C)]
#[doc(hidden)]
pub struct IXamlSourceFocusNavigationRequest_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Reason: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut XamlSourceFocusNavigationReason,
    ) -> windows_core::HRESULT,
    pub HintRect: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::super::super::Windows::Foundation::Rect,
    ) -> windows_core::HRESULT,
    pub CorrelationId: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut windows_core::GUID,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IXamlSourceFocusNavigationRequestFactory,
    IXamlSourceFocusNavigationRequestFactory_Vtbl,
    0x7a5124dd_2876_5ed8_b564_5867731d7f1e,
    b"Microsoft.UI.Xaml.Hosting.IXamlSourceFocusNavigationRequestFactory"
);
#[repr(C)]
#[doc(hidden)]
pub struct IXamlSourceFocusNavigationRequestFactory_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CreateInstance: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        XamlSourceFocusNavigationReason,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateInstanceWithHintRect: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        XamlSourceFocusNavigationReason,
        super::super::super::super::Windows::Foundation::Rect,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateInstanceWithHintRectAndCorrelationId:
        unsafe extern "system" fn(
            *mut core::ffi::c_void,
            XamlSourceFocusNavigationReason,
            super::super::super::super::Windows::Foundation::Rect,
            windows_core::GUID,
            *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IXamlSourceFocusNavigationResult,
    IXamlSourceFocusNavigationResult_Vtbl,
    0xd6bf378e_2aac_5e5b_ac8a_6c5d9a4c1cb8,
    b"Microsoft.UI.Xaml.Hosting.IXamlSourceFocusNavigationResult"
);
#[repr(C)]
#[doc(hidden)]
pub struct IXamlSourceFocusNavigationResult_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub WasFocusMoved:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IXamlSourceFocusNavigationResultFactory,
    IXamlSourceFocusNavigationResultFactory_Vtbl,
    0xf533f53b_5c00_5c88_9a41_3888cb86e495,
    b"Microsoft.UI.Xaml.Hosting.IXamlSourceFocusNavigationResultFactory"
);
#[repr(C)]
#[doc(hidden)]
pub struct IXamlSourceFocusNavigationResultFactory_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CreateInstance: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        bool,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WindowsXamlManager(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    WindowsXamlManager,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(
    WindowsXamlManager,
    super::super::super::super::Windows::Foundation::IClosable
);
impl WindowsXamlManager {
    pub fn Close(&self) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<
            super::super::super::super::Windows::Foundation::IClosable,
        >(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).Close)(windows_core::Interface::as_raw(this))
                .ok()
        }
    }
    pub fn XamlShutdownCompletedOnThread<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<XamlShutdownCompletedOnThreadEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<IWindowsXamlManager2>(self)?;
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            XamlShutdownCompletedOnThreadEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).XamlShutdownCompletedOnThread)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveXamlShutdownCompletedOnThread,
            ))
        }
    }
    pub fn InitializeForCurrentThread() -> windows_core::Result<Self> {
        Self::IWindowsXamlManagerStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).InitializeForCurrentThread)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub fn GetForCurrentThread() -> windows_core::Result<Self> {
        Self::IWindowsXamlManagerStatics2(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetForCurrentThread)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    fn IWindowsXamlManagerStatics<
        R,
        F: FnOnce(&IWindowsXamlManagerStatics) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            WindowsXamlManager,
            IWindowsXamlManagerStatics,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    fn IWindowsXamlManagerStatics2<
        R,
        F: FnOnce(&IWindowsXamlManagerStatics2) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            WindowsXamlManager,
            IWindowsXamlManagerStatics2,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for WindowsXamlManager {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IWindowsXamlManager>();
}
unsafe impl windows_core::Interface for WindowsXamlManager {
    type Vtable = <IWindowsXamlManager as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IWindowsXamlManager as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for WindowsXamlManager {
    const NAME: &'static str = "Microsoft.UI.Xaml.Hosting.WindowsXamlManager";
}
unsafe impl Send for WindowsXamlManager {}
unsafe impl Sync for WindowsXamlManager {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct XamlShutdownCompletedOnThreadEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    XamlShutdownCompletedOnThreadEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl XamlShutdownCompletedOnThreadEventArgs {
    pub fn GetDispatcherQueueDeferral(
        &self,
    ) -> windows_core::Result<super::super::super::super::Windows::Foundation::Deferral> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetDispatcherQueueDeferral)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
impl windows_core::RuntimeType for XamlShutdownCompletedOnThreadEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IXamlShutdownCompletedOnThreadEventArgs>(
        );
}
unsafe impl windows_core::Interface for XamlShutdownCompletedOnThreadEventArgs {
    type Vtable = <IXamlShutdownCompletedOnThreadEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <IXamlShutdownCompletedOnThreadEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for XamlShutdownCompletedOnThreadEventArgs {
    const NAME: &'static str = "Microsoft.UI.Xaml.Hosting.XamlShutdownCompletedOnThreadEventArgs";
}
unsafe impl Send for XamlShutdownCompletedOnThreadEventArgs {}
unsafe impl Sync for XamlShutdownCompletedOnThreadEventArgs {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct XamlSourceFocusNavigationReason(pub i32);
impl XamlSourceFocusNavigationReason {
    pub const Programmatic: Self = Self(0);
    pub const Restore: Self = Self(1);
    pub const First: Self = Self(3);
    pub const Last: Self = Self(4);
    pub const Left: Self = Self(7);
    pub const Up: Self = Self(8);
    pub const Right: Self = Self(9);
    pub const Down: Self = Self(10);
}
impl windows_core::imp::TypeKind for XamlSourceFocusNavigationReason {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for XamlSourceFocusNavigationReason {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.UI.Xaml.Hosting.XamlSourceFocusNavigationReason;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.UI.Xaml.Hosting.XamlSourceFocusNavigationReason",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct XamlSourceFocusNavigationRequest(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    XamlSourceFocusNavigationRequest,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl XamlSourceFocusNavigationRequest {
    pub fn Reason(&self) -> windows_core::Result<XamlSourceFocusNavigationReason> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Reason)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn HintRect(
        &self,
    ) -> windows_core::Result<super::super::super::super::Windows::Foundation::Rect> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).HintRect)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn CorrelationId(&self) -> windows_core::Result<windows_core::GUID> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CorrelationId)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn CreateInstance(reason: XamlSourceFocusNavigationReason) -> windows_core::Result<Self> {
        Self::IXamlSourceFocusNavigationRequestFactory(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateInstance)(
                windows_core::Interface::as_raw(this),
                reason,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub fn CreateInstanceWithHintRect(
        reason: XamlSourceFocusNavigationReason,
        hintrect: super::super::super::super::Windows::Foundation::Rect,
    ) -> windows_core::Result<Self> {
        Self::IXamlSourceFocusNavigationRequestFactory(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateInstanceWithHintRect)(
                windows_core::Interface::as_raw(this),
                reason,
                hintrect,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub fn CreateInstanceWithHintRectAndCorrelationId(
        reason: XamlSourceFocusNavigationReason,
        hintrect: super::super::super::super::Windows::Foundation::Rect,
        correlationid: windows_core::GUID,
    ) -> windows_core::Result<Self> {
        Self::IXamlSourceFocusNavigationRequestFactory(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateInstanceWithHintRectAndCorrelationId)(
                windows_core::Interface::as_raw(this),
                reason,
                hintrect,
                correlationid,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    fn IXamlSourceFocusNavigationRequestFactory<
        R,
        F: FnOnce(&IXamlSourceFocusNavigationRequestFactory) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            XamlSourceFocusNavigationRequest,
            IXamlSourceFocusNavigationRequestFactory,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for XamlSourceFocusNavigationRequest {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IXamlSourceFocusNavigationRequest>();
}
unsafe impl windows_core::Interface for XamlSourceFocusNavigationRequest {
    type Vtable = <IXamlSourceFocusNavigationRequest as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <IXamlSourceFocusNavigationRequest as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for XamlSourceFocusNavigationRequest {
    const NAME: &'static str = "Microsoft.UI.Xaml.Hosting.XamlSourceFocusNavigationRequest";
}
unsafe impl Send for XamlSourceFocusNavigationRequest {}
unsafe impl Sync for XamlSourceFocusNavigationRequest {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct XamlSourceFocusNavigationResult(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    XamlSourceFocusNavigationResult,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl XamlSourceFocusNavigationResult {
    pub fn WasFocusMoved(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).WasFocusMoved)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn CreateInstance(focusmoved: bool) -> windows_core::Result<Self> {
        Self::IXamlSourceFocusNavigationResultFactory(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateInstance)(
                windows_core::Interface::as_raw(this),
                focusmoved,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    fn IXamlSourceFocusNavigationResultFactory<
        R,
        F: FnOnce(&IXamlSourceFocusNavigationResultFactory) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            XamlSourceFocusNavigationResult,
            IXamlSourceFocusNavigationResultFactory,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for XamlSourceFocusNavigationResult {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IXamlSourceFocusNavigationResult>();
}
unsafe impl windows_core::Interface for XamlSourceFocusNavigationResult {
    type Vtable = <IXamlSourceFocusNavigationResult as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <IXamlSourceFocusNavigationResult as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for XamlSourceFocusNavigationResult {
    const NAME: &'static str = "Microsoft.UI.Xaml.Hosting.XamlSourceFocusNavigationResult";
}
unsafe impl Send for XamlSourceFocusNavigationResult {}
unsafe impl Sync for XamlSourceFocusNavigationResult {}
