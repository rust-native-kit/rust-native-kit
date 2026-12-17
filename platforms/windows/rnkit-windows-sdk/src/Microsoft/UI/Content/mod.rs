#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ChildSiteLink(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    ChildSiteLink,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(
    ChildSiteLink,
    super::super::super::Windows::Foundation::IClosable,
    super::IClosableNotifier,
    IContentSiteAutomation,
    IContentSiteInput,
    IContentSiteLink
);
impl ChildSiteLink {
    pub fn ActualSize(&self) -> windows_core::Result<windows_numerics::Vector2> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ActualSize)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetActualSize(&self, value: windows_numerics::Vector2) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetActualSize)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    #[cfg(feature = "UI_Dispatching")]
    pub fn DispatcherQueue(&self) -> windows_core::Result<super::Dispatching::DispatcherQueue> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DispatcherQueue)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn LocalToParentTransformMatrix(
        &self,
    ) -> windows_core::Result<windows_numerics::Matrix4x4> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).LocalToParentTransformMatrix)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetLocalToParentTransformMatrix(
        &self,
        value: windows_numerics::Matrix4x4,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetLocalToParentTransformMatrix)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn SiteView(&self) -> windows_core::Result<ContentSiteView> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).SiteView)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    #[cfg(feature = "UI_Composition")]
    pub fn Connect<P0>(&self, content: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<ContentIsland>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).Connect)(
                windows_core::Interface::as_raw(self),
                content.param().abi(),
            )
            .ok()
        }
    }
    #[cfg(feature = "UI_Composition")]
    pub fn Create<P0, P1>(parent: P0, placementvisual: P1) -> windows_core::Result<Self>
    where
        P0: windows_core::Param<ContentIsland>,
        P1: windows_core::Param<super::Composition::ContainerVisual>,
    {
        Self::IChildSiteLinkStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Create)(
                windows_core::Interface::as_raw(this),
                parent.param().abi(),
                placementvisual.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    #[cfg(feature = "UI_Composition")]
    pub fn CreateForSystemVisual<P0, P1>(
        parent: P0,
        placementvisual: P1,
    ) -> windows_core::Result<Self>
    where
        P0: windows_core::Param<ContentIsland>,
        P1: windows_core::Param<super::super::super::Windows::UI::Composition::ContainerVisual>,
    {
        Self::IChildSiteLinkStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateForSystemVisual)(
                windows_core::Interface::as_raw(this),
                parent.param().abi(),
                placementvisual.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub fn Close(&self) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<
            super::super::super::Windows::Foundation::IClosable,
        >(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).Close)(windows_core::Interface::as_raw(this))
                .ok()
        }
    }
    pub fn IsClosed(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<super::IClosableNotifier>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).IsClosed)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Closed<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn() + Send + Sync + 'static,
    {
        let this = &windows_core::Interface::cast::<super::IClosableNotifier>(self)?;
        let handler = <super::ClosableNotifierHandler>::new(move || {
            handler();
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).Closed)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveClosed,
            ))
        }
    }
    pub fn FrameworkClosed<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn() + Send + Sync + 'static,
    {
        let this = &windows_core::Interface::cast::<super::IClosableNotifier>(self)?;
        let handler = <super::ClosableNotifierHandler>::new(move || {
            handler();
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).FrameworkClosed)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveFrameworkClosed,
            ))
        }
    }
    pub fn AutomationOption(&self) -> windows_core::Result<ContentAutomationOptions> {
        let this = &windows_core::Interface::cast::<IContentSiteAutomation>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).AutomationOption)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetAutomationOption(&self, value: ContentAutomationOptions) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<IContentSiteAutomation>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetAutomationOption)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    pub fn AutomationProvider(&self) -> windows_core::Result<windows_core::IInspectable> {
        let this = &windows_core::Interface::cast::<IContentSiteAutomation>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).AutomationProvider)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn FragmentRootAutomationProviderRequested<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<IContentSiteAutomation>,
                windows_core::Ref<ContentSiteAutomationProviderRequestedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<IContentSiteAutomation>(self)?;
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            IContentSiteAutomation,
            ContentSiteAutomationProviderRequestedEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this)
                .FragmentRootAutomationProviderRequested)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveFragmentRootAutomationProviderRequested,
            ))
        }
    }
    pub fn NextSiblingAutomationProviderRequested<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<IContentSiteAutomation>,
                windows_core::Ref<ContentSiteAutomationProviderRequestedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<IContentSiteAutomation>(self)?;
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            IContentSiteAutomation,
            ContentSiteAutomationProviderRequestedEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this)
                .NextSiblingAutomationProviderRequested)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveNextSiblingAutomationProviderRequested,
            ))
        }
    }
    pub fn ParentAutomationProviderRequested<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<IContentSiteAutomation>,
                windows_core::Ref<ContentSiteAutomationProviderRequestedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<IContentSiteAutomation>(self)?;
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            IContentSiteAutomation,
            ContentSiteAutomationProviderRequestedEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ =
                (windows_core::Interface::vtable(this).ParentAutomationProviderRequested)(
                    windows_core::Interface::as_raw(this),
                    windows_core::Interface::as_raw(&handler),
                    &mut result__,
                )
                .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveParentAutomationProviderRequested,
            ))
        }
    }
    pub fn PreviousSiblingAutomationProviderRequested<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<IContentSiteAutomation>,
                windows_core::Ref<ContentSiteAutomationProviderRequestedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<IContentSiteAutomation>(self)?;
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            IContentSiteAutomation,
            ContentSiteAutomationProviderRequestedEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this)
                .PreviousSiblingAutomationProviderRequested)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this)
                    .RemovePreviousSiblingAutomationProviderRequested,
            ))
        }
    }
    pub fn ProcessesKeyboardInput(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<IContentSiteInput>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).ProcessesKeyboardInput)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetProcessesKeyboardInput(&self, value: bool) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<IContentSiteInput>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetProcessesKeyboardInput)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    pub fn ProcessesPointerInput(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<IContentSiteInput>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).ProcessesPointerInput)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetProcessesPointerInput(&self, value: bool) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<IContentSiteInput>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetProcessesPointerInput)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    #[cfg(feature = "UI_Composition")]
    pub fn Parent(&self) -> windows_core::Result<ContentIsland> {
        let this = &windows_core::Interface::cast::<IContentSiteLink>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Parent)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    #[cfg(feature = "UI_Composition")]
    fn IChildSiteLinkStatics<R, F: FnOnce(&IChildSiteLinkStatics) -> windows_core::Result<R>>(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<ChildSiteLink, IChildSiteLinkStatics> =
            windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for ChildSiteLink {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IChildSiteLink>();
}
unsafe impl windows_core::Interface for ChildSiteLink {
    type Vtable = <IChildSiteLink as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IChildSiteLink as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for ChildSiteLink {
    const NAME: &'static str = "Microsoft.UI.Content.ChildSiteLink";
}
unsafe impl Send for ChildSiteLink {}
unsafe impl Sync for ChildSiteLink {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ContentAutomationOptions(pub i32);
impl ContentAutomationOptions {
    pub const None: Self = Self(0);
    pub const FrameworkBased: Self = Self(1);
    pub const FragmentBased: Self = Self(2);
}
impl windows_core::imp::TypeKind for ContentAutomationOptions {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for ContentAutomationOptions {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.UI.Content.ContentAutomationOptions;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.UI.Content.ContentAutomationOptions",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContentCoordinateConverter(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    ContentCoordinateConverter,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl ContentCoordinateConverter {
    #[cfg(feature = "Graphics")]
    pub fn ConvertLocalToScreenWithPoint(
        &self,
        localpoint: super::super::super::Windows::Foundation::Point,
    ) -> windows_core::Result<super::super::super::Windows::Graphics::PointInt32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ConvertLocalToScreenWithPoint)(
                windows_core::Interface::as_raw(self),
                localpoint,
                &mut result__,
            )
            .map(|| result__)
        }
    }
    #[cfg(feature = "Graphics")]
    pub fn ConvertLocalToScreenWithPoints(
        &self,
        localpoints: &[super::super::super::Windows::Foundation::Point],
    ) -> windows_core::Result<windows_core::Array<super::super::super::Windows::Graphics::PointInt32>>
    {
        unsafe {
            let mut result__ = core::ptr::null_mut();
            let mut result_size__ = 0;
            (windows_core::Interface::vtable (self) . ConvertLocalToScreenWithPoints) (windows_core::Interface::as_raw (self) , localpoints . len () . try_into () . unwrap () , localpoints . as_ptr () , & mut result_size__ , & mut result__) . map (|| windows_core::Array::< super::super::super::Windows::Graphics::PointInt32 >::from_raw_parts (result__ . cast () , result_size__))
        }
    }
    #[cfg(feature = "Graphics")]
    pub fn ConvertLocalToScreenWithPointsAndRoundingMode(
        &self,
        localpoints: &[super::super::super::Windows::Foundation::Point],
        roundingmode: ContentCoordinateRoundingMode,
    ) -> windows_core::Result<windows_core::Array<super::super::super::Windows::Graphics::PointInt32>>
    {
        unsafe {
            let mut result__ = core::ptr::null_mut();
            let mut result_size__ = 0;
            (windows_core::Interface::vtable (self) . ConvertLocalToScreenWithPointsAndRoundingMode) (windows_core::Interface::as_raw (self) , localpoints . len () . try_into () . unwrap () , localpoints . as_ptr () , roundingmode , & mut result_size__ , & mut result__) . map (|| windows_core::Array::< super::super::super::Windows::Graphics::PointInt32 >::from_raw_parts (result__ . cast () , result_size__))
        }
    }
    #[cfg(feature = "Graphics")]
    pub fn ConvertLocalToScreenWithRect(
        &self,
        localrect: super::super::super::Windows::Foundation::Rect,
    ) -> windows_core::Result<super::super::super::Windows::Graphics::RectInt32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ConvertLocalToScreenWithRect)(
                windows_core::Interface::as_raw(self),
                localrect,
                &mut result__,
            )
            .map(|| result__)
        }
    }
    #[cfg(feature = "Graphics")]
    pub fn ConvertScreenToLocalWithPoint(
        &self,
        screenpoint: super::super::super::Windows::Graphics::PointInt32,
    ) -> windows_core::Result<super::super::super::Windows::Foundation::Point> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ConvertScreenToLocalWithPoint)(
                windows_core::Interface::as_raw(self),
                screenpoint,
                &mut result__,
            )
            .map(|| result__)
        }
    }
    #[cfg(feature = "Graphics")]
    pub fn ConvertScreenToLocalWithPoints(
        &self,
        screenpoints: &[super::super::super::Windows::Graphics::PointInt32],
    ) -> windows_core::Result<windows_core::Array<super::super::super::Windows::Foundation::Point>>
    {
        unsafe {
            let mut result__ = core::ptr::null_mut();
            let mut result_size__ = 0;
            (windows_core::Interface::vtable (self) . ConvertScreenToLocalWithPoints) (windows_core::Interface::as_raw (self) , screenpoints . len () . try_into () . unwrap () , screenpoints . as_ptr () , & mut result_size__ , & mut result__) . map (|| windows_core::Array::< super::super::super::Windows::Foundation::Point >::from_raw_parts (result__ . cast () , result_size__))
        }
    }
    #[cfg(feature = "Graphics")]
    pub fn ConvertScreenToLocalWithRect(
        &self,
        screenrect: super::super::super::Windows::Graphics::RectInt32,
    ) -> windows_core::Result<super::super::super::Windows::Foundation::Rect> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ConvertScreenToLocalWithRect)(
                windows_core::Interface::as_raw(self),
                screenrect,
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn CreateForWindowId(windowid: super::WindowId) -> windows_core::Result<Self> {
        Self::IContentCoordinateConverterStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateForWindowId)(
                windows_core::Interface::as_raw(this),
                windowid,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    fn IContentCoordinateConverterStatics<
        R,
        F: FnOnce(&IContentCoordinateConverterStatics) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            ContentCoordinateConverter,
            IContentCoordinateConverterStatics,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for ContentCoordinateConverter {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IContentCoordinateConverter>();
}
unsafe impl windows_core::Interface for ContentCoordinateConverter {
    type Vtable = <IContentCoordinateConverter as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IContentCoordinateConverter as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for ContentCoordinateConverter {
    const NAME: &'static str = "Microsoft.UI.Content.ContentCoordinateConverter";
}
unsafe impl Send for ContentCoordinateConverter {}
unsafe impl Sync for ContentCoordinateConverter {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ContentCoordinateRoundingMode(pub i32);
impl ContentCoordinateRoundingMode {
    pub const Auto: Self = Self(0);
    pub const Floor: Self = Self(1);
    pub const Round: Self = Self(2);
    pub const Ceiling: Self = Self(3);
}
impl windows_core::imp::TypeKind for ContentCoordinateRoundingMode {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for ContentCoordinateRoundingMode {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.UI.Content.ContentCoordinateRoundingMode;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.UI.Content.ContentCoordinateRoundingMode",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContentDeferral(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    ContentDeferral,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl ContentDeferral {
    pub fn Complete(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).Complete)(windows_core::Interface::as_raw(self))
                .ok()
        }
    }
}
impl windows_core::RuntimeType for ContentDeferral {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IContentDeferral>();
}
unsafe impl windows_core::Interface for ContentDeferral {
    type Vtable = <IContentDeferral as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IContentDeferral as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for ContentDeferral {
    const NAME: &'static str = "Microsoft.UI.Content.ContentDeferral";
}
unsafe impl Send for ContentDeferral {}
unsafe impl Sync for ContentDeferral {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContentEnvironmentSettingChangedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    ContentEnvironmentSettingChangedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl ContentEnvironmentSettingChangedEventArgs {
    pub fn SettingName(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).SettingName)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
}
impl windows_core::RuntimeType for ContentEnvironmentSettingChangedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<
        Self,
        IContentEnvironmentSettingChangedEventArgs,
    >();
}
unsafe impl windows_core::Interface for ContentEnvironmentSettingChangedEventArgs {
    type Vtable = <IContentEnvironmentSettingChangedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <IContentEnvironmentSettingChangedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for ContentEnvironmentSettingChangedEventArgs {
    const NAME: &'static str = "Microsoft.UI.Content.ContentEnvironmentSettingChangedEventArgs";
}
unsafe impl Send for ContentEnvironmentSettingChangedEventArgs {}
unsafe impl Sync for ContentEnvironmentSettingChangedEventArgs {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContentEnvironmentStateChangedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    ContentEnvironmentStateChangedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl ContentEnvironmentStateChangedEventArgs {
    pub fn DidAppWindowIdChange(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DidAppWindowIdChange)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn DidDisplayIdChange(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DidDisplayIdChange)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn DidDisplayScaleChange(&self) -> windows_core::Result<bool> {
        let this =
            &windows_core::Interface::cast::<IContentEnvironmentStateChangedEventArgs2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).DidDisplayScaleChange)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
impl windows_core::RuntimeType for ContentEnvironmentStateChangedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<
        Self,
        IContentEnvironmentStateChangedEventArgs,
    >();
}
unsafe impl windows_core::Interface for ContentEnvironmentStateChangedEventArgs {
    type Vtable = <IContentEnvironmentStateChangedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <IContentEnvironmentStateChangedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for ContentEnvironmentStateChangedEventArgs {
    const NAME: &'static str = "Microsoft.UI.Content.ContentEnvironmentStateChangedEventArgs";
}
unsafe impl Send for ContentEnvironmentStateChangedEventArgs {}
unsafe impl Sync for ContentEnvironmentStateChangedEventArgs {}
#[cfg(feature = "UI_Composition")]
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContentIsland(windows_core::IUnknown);
#[cfg(feature = "UI_Composition")]
windows_core::imp::interface_hierarchy!(
    ContentIsland,
    windows_core::IUnknown,
    windows_core::IInspectable
);
#[cfg(feature = "UI_Composition")]
windows_core::imp::required_hierarchy!(
    ContentIsland,
    super::super::super::Windows::Foundation::IClosable,
    super::IClosableNotifier,
    super::Composition::ICompositionSupportsSystemBackdrop
);
#[cfg(feature = "UI_Composition")]
impl ContentIsland {
    pub fn Close(&self) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<
            super::super::super::Windows::Foundation::IClosable,
        >(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).Close)(windows_core::Interface::as_raw(this))
                .ok()
        }
    }
    pub fn IsClosed(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<super::IClosableNotifier>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).IsClosed)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Closed<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn() + Send + Sync + 'static,
    {
        let this = &windows_core::Interface::cast::<super::IClosableNotifier>(self)?;
        let handler = <super::ClosableNotifierHandler>::new(move || {
            handler();
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).Closed)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveClosed,
            ))
        }
    }
    pub fn FrameworkClosed<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn() + Send + Sync + 'static,
    {
        let this = &windows_core::Interface::cast::<super::IClosableNotifier>(self)?;
        let handler = <super::ClosableNotifierHandler>::new(move || {
            handler();
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).FrameworkClosed)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveFrameworkClosed,
            ))
        }
    }
    #[cfg(feature = "UI_Composition")]
    pub fn SystemBackdrop(
        &self,
    ) -> windows_core::Result<super::super::super::Windows::UI::Composition::CompositionBrush> {
        let this = &windows_core::Interface::cast::<
            super::Composition::ICompositionSupportsSystemBackdrop,
        >(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).SystemBackdrop)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    #[cfg(feature = "UI_Composition")]
    pub fn SetSystemBackdrop<P0>(&self, value: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<super::super::super::Windows::UI::Composition::CompositionBrush>,
    {
        let this = &windows_core::Interface::cast::<
            super::Composition::ICompositionSupportsSystemBackdrop,
        >(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetSystemBackdrop)(
                windows_core::Interface::as_raw(this),
                value.param().abi(),
            )
            .ok()
        }
    }
    pub fn ActualSize(&self) -> windows_core::Result<windows_numerics::Vector2> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ActualSize)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn AppData(&self) -> windows_core::Result<windows_core::IInspectable> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AppData)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn SetAppData<P0>(&self, value: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<windows_core::IInspectable>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetAppData)(
                windows_core::Interface::as_raw(self),
                value.param().abi(),
            )
            .ok()
        }
    }
    pub fn CoordinateConverter(&self) -> windows_core::Result<ContentCoordinateConverter> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CoordinateConverter)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    #[cfg(feature = "Foundation_Collections")]
    pub fn CustomProperties(
        &self,
    ) -> windows_core::Result<super::super::super::Windows::Foundation::Collections::IPropertySet>
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CustomProperties)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    #[cfg(feature = "UI_Dispatching")]
    pub fn DispatcherQueue(&self) -> windows_core::Result<super::Dispatching::DispatcherQueue> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DispatcherQueue)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Environment(&self) -> windows_core::Result<ContentIslandEnvironment> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Environment)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Id(&self) -> windows_core::Result<u64> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Id)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn IsConnected(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsConnected)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn IsHitTestVisibleWhenTransparent(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsHitTestVisibleWhenTransparent)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetIsHitTestVisibleWhenTransparent(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetIsHitTestVisibleWhenTransparent)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn IsIslandEnabled(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsIslandEnabled)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetIsIslandEnabled(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetIsIslandEnabled)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn IsIslandVisible(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsIslandVisible)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetIsIslandVisible(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetIsIslandVisible)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn IsSiteEnabled(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsSiteEnabled)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn IsSiteVisible(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsSiteVisible)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn LayoutDirection(&self) -> windows_core::Result<ContentLayoutDirection> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).LayoutDirection)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn RasterizationScale(&self) -> windows_core::Result<f32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).RasterizationScale)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn GetAutomationHostProvider(&self) -> windows_core::Result<windows_core::IInspectable> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetAutomationHostProvider)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn GetStateChangeDeferral(&self) -> windows_core::Result<ContentDeferral> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetStateChangeDeferral)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn RequestSize(&self, size: windows_numerics::Vector2) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).RequestSize)(
                windows_core::Interface::as_raw(self),
                size,
            )
            .ok()
        }
    }
    pub fn AutomationProviderRequested<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<Self>,
                windows_core::Ref<ContentIslandAutomationProviderRequestedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            ContentIslandAutomationProviderRequestedEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).AutomationProviderRequested)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveAutomationProviderRequested,
            ))
        }
    }
    pub fn StateChanged<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<ContentIslandStateChangedEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            ContentIslandStateChangedEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).StateChanged)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveStateChanged,
            ))
        }
    }
    pub fn Children(&self) -> windows_core::Result<windows_collections::IIterable<ChildSiteLink>> {
        let this = &windows_core::Interface::cast::<IContentIsland2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Children)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn LocalToClientTransformMatrix(
        &self,
    ) -> windows_core::Result<windows_numerics::Matrix4x4> {
        let this = &windows_core::Interface::cast::<IContentIsland2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).LocalToClientTransformMatrix)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn LocalToParentTransformMatrix(
        &self,
    ) -> windows_core::Result<windows_numerics::Matrix4x4> {
        let this = &windows_core::Interface::cast::<IContentIsland2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).LocalToParentTransformMatrix)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Popups(
        &self,
    ) -> windows_core::Result<windows_collections::IIterable<DesktopPopupSiteBridge>> {
        let this = &windows_core::Interface::cast::<IContentIsland2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Popups)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn ProcessesKeyboardInput(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<IContentIsland2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).ProcessesKeyboardInput)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn ProcessesPointerInput(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<IContentIsland2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).ProcessesPointerInput)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn AutomationOption(&self) -> windows_core::Result<ContentAutomationOptions> {
        let this = &windows_core::Interface::cast::<IContentIslandAutomation>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).AutomationOption)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn FragmentRootAutomationProvider(
        &self,
    ) -> windows_core::Result<windows_core::IInspectable> {
        let this = &windows_core::Interface::cast::<IContentIslandAutomation>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).FragmentRootAutomationProvider)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn NextSiblingAutomationProvider(
        &self,
    ) -> windows_core::Result<windows_core::IInspectable> {
        let this = &windows_core::Interface::cast::<IContentIslandAutomation>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).NextSiblingAutomationProvider)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn ParentAutomationProvider(&self) -> windows_core::Result<windows_core::IInspectable> {
        let this = &windows_core::Interface::cast::<IContentIslandAutomation>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).ParentAutomationProvider)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn PreviousSiblingAutomationProvider(
        &self,
    ) -> windows_core::Result<windows_core::IInspectable> {
        let this = &windows_core::Interface::cast::<IContentIslandAutomation>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).PreviousSiblingAutomationProvider)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Create<P0>(root: P0) -> windows_core::Result<Self>
    where
        P0: windows_core::Param<super::Composition::Visual>,
    {
        Self::IContentIslandStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Create)(
                windows_core::Interface::as_raw(this),
                root.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub fn FindAllForCompositor<P0>(
        compositor: P0,
    ) -> windows_core::Result<windows_core::Array<Self>>
    where
        P0: windows_core::Param<super::Composition::Compositor>,
    {
        Self::IContentIslandStatics(|this| unsafe {
            let mut result__ = core::ptr::null_mut();
            let mut result_size__ = 0;
            (windows_core::Interface::vtable(this).FindAllForCompositor)(
                windows_core::Interface::as_raw(this),
                compositor.param().abi(),
                &mut result_size__,
                &mut result__,
            )
            .map(|| windows_core::Array::<Self>::from_raw_parts(result__.cast(), result_size__))
        })
    }
    pub fn FindAllForCurrentThread() -> windows_core::Result<windows_core::Array<Self>> {
        Self::IContentIslandStatics(|this| unsafe {
            let mut result__ = core::ptr::null_mut();
            let mut result_size__ = 0;
            (windows_core::Interface::vtable(this).FindAllForCurrentThread)(
                windows_core::Interface::as_raw(this),
                &mut result_size__,
                &mut result__,
            )
            .map(|| windows_core::Array::<Self>::from_raw_parts(result__.cast(), result_size__))
        })
    }
    pub fn GetByVisual<P0>(child: P0) -> windows_core::Result<Self>
    where
        P0: windows_core::Param<super::Composition::Visual>,
    {
        Self::IContentIslandStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetByVisual)(
                windows_core::Interface::as_raw(this),
                child.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub fn GetFromId(id: u64) -> windows_core::Result<Self> {
        Self::IContentIslandStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetFromId)(
                windows_core::Interface::as_raw(this),
                id,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    #[cfg(all(feature = "UI_Composition", feature = "UI_Dispatching"))]
    pub fn CreateForSystemVisual<P0, P1>(queue: P0, root: P1) -> windows_core::Result<Self>
    where
        P0: windows_core::Param<super::Dispatching::DispatcherQueue>,
        P1: windows_core::Param<super::super::super::Windows::UI::Composition::Visual>,
    {
        Self::IContentIslandStatics2(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateForSystemVisual)(
                windows_core::Interface::as_raw(this),
                queue.param().abi(),
                root.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    #[cfg(feature = "UI_Composition")]
    pub fn FindAllForSystemCompositor<P0>(
        compositor: P0,
    ) -> windows_core::Result<windows_core::Array<Self>>
    where
        P0: windows_core::Param<super::super::super::Windows::UI::Composition::Compositor>,
    {
        Self::IContentIslandStatics2(|this| unsafe {
            let mut result__ = core::ptr::null_mut();
            let mut result_size__ = 0;
            (windows_core::Interface::vtable(this).FindAllForSystemCompositor)(
                windows_core::Interface::as_raw(this),
                compositor.param().abi(),
                &mut result_size__,
                &mut result__,
            )
            .map(|| windows_core::Array::<Self>::from_raw_parts(result__.cast(), result_size__))
        })
    }
    #[cfg(feature = "UI_Composition")]
    pub fn GetBySystemVisual<P0>(child: P0) -> windows_core::Result<Self>
    where
        P0: windows_core::Param<super::super::super::Windows::UI::Composition::Visual>,
    {
        Self::IContentIslandStatics2(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetBySystemVisual)(
                windows_core::Interface::as_raw(this),
                child.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    fn IContentIslandStatics<R, F: FnOnce(&IContentIslandStatics) -> windows_core::Result<R>>(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<ContentIsland, IContentIslandStatics> =
            windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    #[cfg(any(
        feature = "UI_Composition",
        all(feature = "UI_Composition", feature = "UI_Dispatching")
    ))]
    fn IContentIslandStatics2<R, F: FnOnce(&IContentIslandStatics2) -> windows_core::Result<R>>(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<ContentIsland, IContentIslandStatics2> =
            windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
#[cfg(feature = "UI_Composition")]
impl windows_core::RuntimeType for ContentIsland {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IContentIsland>();
}
#[cfg(feature = "UI_Composition")]
unsafe impl windows_core::Interface for ContentIsland {
    type Vtable = <IContentIsland as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IContentIsland as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
#[cfg(feature = "UI_Composition")]
impl windows_core::RuntimeName for ContentIsland {
    const NAME: &'static str = "Microsoft.UI.Content.ContentIsland";
}
#[cfg(feature = "UI_Composition")]
unsafe impl Send for ContentIsland {}
#[cfg(feature = "UI_Composition")]
unsafe impl Sync for ContentIsland {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContentIslandAutomationProviderRequestedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    ContentIslandAutomationProviderRequestedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl ContentIslandAutomationProviderRequestedEventArgs {
    pub fn AutomationProvider(&self) -> windows_core::Result<windows_core::IInspectable> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AutomationProvider)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn SetAutomationProvider<P0>(&self, value: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<windows_core::IInspectable>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetAutomationProvider)(
                windows_core::Interface::as_raw(self),
                value.param().abi(),
            )
            .ok()
        }
    }
    pub fn Handled(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Handled)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetHandled(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetHandled)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
}
impl windows_core::RuntimeType for ContentIslandAutomationProviderRequestedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<
        Self,
        IContentIslandAutomationProviderRequestedEventArgs,
    >();
}
unsafe impl windows_core::Interface for ContentIslandAutomationProviderRequestedEventArgs {
    type Vtable =
        <IContentIslandAutomationProviderRequestedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <IContentIslandAutomationProviderRequestedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for ContentIslandAutomationProviderRequestedEventArgs {
    const NAME: &'static str =
        "Microsoft.UI.Content.ContentIslandAutomationProviderRequestedEventArgs";
}
unsafe impl Send for ContentIslandAutomationProviderRequestedEventArgs {}
unsafe impl Sync for ContentIslandAutomationProviderRequestedEventArgs {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContentIslandEnvironment(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    ContentIslandEnvironment,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl ContentIslandEnvironment {
    pub fn AppWindowId(&self) -> windows_core::Result<super::WindowId> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AppWindowId)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn DisplayId(&self) -> windows_core::Result<super::DisplayId> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DisplayId)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SettingChanged<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<Self>,
                windows_core::Ref<ContentEnvironmentSettingChangedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            ContentEnvironmentSettingChangedEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).SettingChanged)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveSettingChanged,
            ))
        }
    }
    pub fn StateChanged<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<ContentEnvironmentStateChangedEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            ContentEnvironmentStateChangedEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).StateChanged)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveStateChanged,
            ))
        }
    }
    pub fn DisplayScale(&self) -> windows_core::Result<f32> {
        let this = &windows_core::Interface::cast::<IContentIslandEnvironment2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).DisplayScale)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
impl windows_core::RuntimeType for ContentIslandEnvironment {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IContentIslandEnvironment>();
}
unsafe impl windows_core::Interface for ContentIslandEnvironment {
    type Vtable = <IContentIslandEnvironment as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IContentIslandEnvironment as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for ContentIslandEnvironment {
    const NAME: &'static str = "Microsoft.UI.Content.ContentIslandEnvironment";
}
unsafe impl Send for ContentIslandEnvironment {}
unsafe impl Sync for ContentIslandEnvironment {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContentIslandStateChangedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    ContentIslandStateChangedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl ContentIslandStateChangedEventArgs {
    pub fn DidActualSizeChange(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DidActualSizeChange)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn DidSiteEnabledChange(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DidSiteEnabledChange)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn DidSiteVisibleChange(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DidSiteVisibleChange)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn DidLayoutDirectionChange(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DidLayoutDirectionChange)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn DidRasterizationScaleChange(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DidRasterizationScaleChange)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn DidLocalToClientTransformMatrixChange(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<IContentIslandStateChangedEventArgs2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).DidLocalToClientTransformMatrixChange)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn DidLocalToParentTransformMatrixChange(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<IContentIslandStateChangedEventArgs2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).DidLocalToParentTransformMatrixChange)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
impl windows_core::RuntimeType for ContentIslandStateChangedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IContentIslandStateChangedEventArgs>();
}
unsafe impl windows_core::Interface for ContentIslandStateChangedEventArgs {
    type Vtable = <IContentIslandStateChangedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <IContentIslandStateChangedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for ContentIslandStateChangedEventArgs {
    const NAME: &'static str = "Microsoft.UI.Content.ContentIslandStateChangedEventArgs";
}
unsafe impl Send for ContentIslandStateChangedEventArgs {}
unsafe impl Sync for ContentIslandStateChangedEventArgs {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ContentLayoutDirection(pub i32);
impl ContentLayoutDirection {
    pub const LeftToRight: Self = Self(0);
    pub const RightToLeft: Self = Self(1);
}
impl windows_core::imp::TypeKind for ContentLayoutDirection {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for ContentLayoutDirection {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.UI.Content.ContentLayoutDirection;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"Microsoft.UI.Content.ContentLayoutDirection");
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContentSite(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    ContentSite,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(
    ContentSite,
    super::super::super::Windows::Foundation::IClosable,
    super::IClosableNotifier
);
impl ContentSite {
    pub fn Close(&self) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<
            super::super::super::Windows::Foundation::IClosable,
        >(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).Close)(windows_core::Interface::as_raw(this))
                .ok()
        }
    }
    pub fn IsClosed(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<super::IClosableNotifier>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).IsClosed)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Closed<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn() + Send + Sync + 'static,
    {
        let this = &windows_core::Interface::cast::<super::IClosableNotifier>(self)?;
        let handler = <super::ClosableNotifierHandler>::new(move || {
            handler();
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).Closed)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveClosed,
            ))
        }
    }
    pub fn FrameworkClosed<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn() + Send + Sync + 'static,
    {
        let this = &windows_core::Interface::cast::<super::IClosableNotifier>(self)?;
        let handler = <super::ClosableNotifierHandler>::new(move || {
            handler();
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).FrameworkClosed)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveFrameworkClosed,
            ))
        }
    }
    pub fn ActualSize(&self) -> windows_core::Result<windows_numerics::Vector2> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ActualSize)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetActualSize(&self, value: windows_numerics::Vector2) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetActualSize)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    #[cfg(feature = "Graphics")]
    pub fn ClientSize(
        &self,
    ) -> windows_core::Result<super::super::super::Windows::Graphics::SizeInt32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ClientSize)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    #[cfg(feature = "Graphics")]
    pub fn SetClientSize(
        &self,
        value: super::super::super::Windows::Graphics::SizeInt32,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetClientSize)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn CoordinateConverter(&self) -> windows_core::Result<ContentCoordinateConverter> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CoordinateConverter)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    #[cfg(feature = "UI_Dispatching")]
    pub fn DispatcherQueue(&self) -> windows_core::Result<super::Dispatching::DispatcherQueue> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DispatcherQueue)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Environment(&self) -> windows_core::Result<ContentSiteEnvironment> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Environment)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn IsConnected(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsConnected)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn IsSiteEnabled(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsSiteEnabled)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetIsSiteEnabled(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetIsSiteEnabled)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn IsSiteVisible(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsSiteVisible)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetIsSiteVisible(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetIsSiteVisible)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn LayoutDirection(&self) -> windows_core::Result<ContentLayoutDirection> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).LayoutDirection)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetLayoutDirection(&self, value: ContentLayoutDirection) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetLayoutDirection)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn OverrideScale(&self) -> windows_core::Result<f32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).OverrideScale)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetOverrideScale(&self, value: f32) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetOverrideScale)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn ParentScale(&self) -> windows_core::Result<f32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ParentScale)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetParentScale(&self, value: f32) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetParentScale)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn RasterizationScale(&self) -> windows_core::Result<f32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).RasterizationScale)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn RequestedSize(&self) -> windows_core::Result<windows_numerics::Vector2> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).RequestedSize)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn ShouldApplyRasterizationScale(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ShouldApplyRasterizationScale)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetShouldApplyRasterizationScale(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetShouldApplyRasterizationScale)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn View(&self) -> windows_core::Result<ContentSiteView> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).View)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn GetIslandStateChangeDeferral(&self) -> windows_core::Result<ContentDeferral> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetIslandStateChangeDeferral)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn RequestedStateChanged<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<Self>,
                windows_core::Ref<ContentSiteRequestedStateChangedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            ContentSiteRequestedStateChangedEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).RequestedStateChanged)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveRequestedStateChanged,
            ))
        }
    }
    pub fn LocalToClientTransformMatrix(
        &self,
    ) -> windows_core::Result<windows_numerics::Matrix4x4> {
        let this = &windows_core::Interface::cast::<IContentSite2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).LocalToClientTransformMatrix)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn LocalToParentTransformMatrix(
        &self,
    ) -> windows_core::Result<windows_numerics::Matrix4x4> {
        let this = &windows_core::Interface::cast::<IContentSite2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).LocalToParentTransformMatrix)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetLocalToParentTransformMatrix(
        &self,
        value: windows_numerics::Matrix4x4,
    ) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<IContentSite2>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetLocalToParentTransformMatrix)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    pub fn ProcessesKeyboardInput(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<IContentSite2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).ProcessesKeyboardInput)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetProcessesKeyboardInput(&self, value: bool) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<IContentSite2>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetProcessesKeyboardInput)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    pub fn ProcessesPointerInput(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<IContentSite2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).ProcessesPointerInput)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetProcessesPointerInput(&self, value: bool) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<IContentSite2>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetProcessesPointerInput)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
}
impl windows_core::RuntimeType for ContentSite {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IContentSite>();
}
unsafe impl windows_core::Interface for ContentSite {
    type Vtable = <IContentSite as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IContentSite as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for ContentSite {
    const NAME: &'static str = "Microsoft.UI.Content.ContentSite";
}
unsafe impl Send for ContentSite {}
unsafe impl Sync for ContentSite {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContentSiteAutomationProviderRequestedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    ContentSiteAutomationProviderRequestedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl ContentSiteAutomationProviderRequestedEventArgs {
    pub fn AutomationProvider(&self) -> windows_core::Result<windows_core::IInspectable> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AutomationProvider)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn SetAutomationProvider<P0>(&self, value: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<windows_core::IInspectable>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetAutomationProvider)(
                windows_core::Interface::as_raw(self),
                value.param().abi(),
            )
            .ok()
        }
    }
    pub fn Handled(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Handled)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetHandled(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetHandled)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
}
impl windows_core::RuntimeType for ContentSiteAutomationProviderRequestedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<
        Self,
        IContentSiteAutomationProviderRequestedEventArgs,
    >();
}
unsafe impl windows_core::Interface for ContentSiteAutomationProviderRequestedEventArgs {
    type Vtable =
        <IContentSiteAutomationProviderRequestedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <IContentSiteAutomationProviderRequestedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for ContentSiteAutomationProviderRequestedEventArgs {
    const NAME: &'static str =
        "Microsoft.UI.Content.ContentSiteAutomationProviderRequestedEventArgs";
}
unsafe impl Send for ContentSiteAutomationProviderRequestedEventArgs {}
unsafe impl Sync for ContentSiteAutomationProviderRequestedEventArgs {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContentSiteEnvironment(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    ContentSiteEnvironment,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl ContentSiteEnvironment {
    pub fn AppWindowId(&self) -> windows_core::Result<super::WindowId> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AppWindowId)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetAppWindowId(&self, value: super::WindowId) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetAppWindowId)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn DisplayId(&self) -> windows_core::Result<super::DisplayId> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DisplayId)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetDisplayId(&self, value: super::DisplayId) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetDisplayId)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn View(&self) -> windows_core::Result<ContentSiteEnvironmentView> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).View)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn NotifySettingChanged(
        &self,
        setting: &windows_core::HSTRING,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).NotifySettingChanged)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(setting),
            )
            .ok()
        }
    }
    pub fn DisplayScale(&self) -> windows_core::Result<f32> {
        let this = &windows_core::Interface::cast::<IContentSiteEnvironment2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).DisplayScale)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetDisplayScale(&self, value: f32) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<IContentSiteEnvironment2>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetDisplayScale)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
}
impl windows_core::RuntimeType for ContentSiteEnvironment {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IContentSiteEnvironment>();
}
unsafe impl windows_core::Interface for ContentSiteEnvironment {
    type Vtable = <IContentSiteEnvironment as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IContentSiteEnvironment as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for ContentSiteEnvironment {
    const NAME: &'static str = "Microsoft.UI.Content.ContentSiteEnvironment";
}
unsafe impl Send for ContentSiteEnvironment {}
unsafe impl Sync for ContentSiteEnvironment {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContentSiteEnvironmentView(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    ContentSiteEnvironmentView,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl ContentSiteEnvironmentView {
    pub fn AppWindowId(&self) -> windows_core::Result<super::WindowId> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AppWindowId)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn DisplayId(&self) -> windows_core::Result<super::DisplayId> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DisplayId)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn DisplayScale(&self) -> windows_core::Result<f32> {
        let this = &windows_core::Interface::cast::<IContentSiteEnvironmentView2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).DisplayScale)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
impl windows_core::RuntimeType for ContentSiteEnvironmentView {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IContentSiteEnvironmentView>();
}
unsafe impl windows_core::Interface for ContentSiteEnvironmentView {
    type Vtable = <IContentSiteEnvironmentView as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IContentSiteEnvironmentView as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for ContentSiteEnvironmentView {
    const NAME: &'static str = "Microsoft.UI.Content.ContentSiteEnvironmentView";
}
unsafe impl Send for ContentSiteEnvironmentView {}
unsafe impl Sync for ContentSiteEnvironmentView {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContentSiteRequestedStateChangedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    ContentSiteRequestedStateChangedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl ContentSiteRequestedStateChangedEventArgs {
    pub fn DidRequestedSizeChange(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DidRequestedSizeChange)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
impl windows_core::RuntimeType for ContentSiteRequestedStateChangedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<
        Self,
        IContentSiteRequestedStateChangedEventArgs,
    >();
}
unsafe impl windows_core::Interface for ContentSiteRequestedStateChangedEventArgs {
    type Vtable = <IContentSiteRequestedStateChangedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <IContentSiteRequestedStateChangedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for ContentSiteRequestedStateChangedEventArgs {
    const NAME: &'static str = "Microsoft.UI.Content.ContentSiteRequestedStateChangedEventArgs";
}
unsafe impl Send for ContentSiteRequestedStateChangedEventArgs {}
unsafe impl Sync for ContentSiteRequestedStateChangedEventArgs {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContentSiteView(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    ContentSiteView,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl ContentSiteView {
    pub fn ActualSize(&self) -> windows_core::Result<windows_numerics::Vector2> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ActualSize)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    #[cfg(feature = "Graphics")]
    pub fn ClientSize(
        &self,
    ) -> windows_core::Result<super::super::super::Windows::Graphics::SizeInt32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ClientSize)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn CoordinateConverter(&self) -> windows_core::Result<ContentCoordinateConverter> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CoordinateConverter)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    #[cfg(feature = "UI_Dispatching")]
    pub fn DispatcherQueue(&self) -> windows_core::Result<super::Dispatching::DispatcherQueue> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DispatcherQueue)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn EnvironmentView(&self) -> windows_core::Result<ContentSiteEnvironmentView> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).EnvironmentView)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn IsConnected(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsConnected)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn IsSiteEnabled(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsSiteEnabled)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn IsSiteVisible(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsSiteVisible)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn LayoutDirection(&self) -> windows_core::Result<ContentLayoutDirection> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).LayoutDirection)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn OverrideScale(&self) -> windows_core::Result<f32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).OverrideScale)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn ParentScale(&self) -> windows_core::Result<f32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ParentScale)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn RasterizationScale(&self) -> windows_core::Result<f32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).RasterizationScale)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn RequestedSize(&self) -> windows_core::Result<windows_numerics::Vector2> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).RequestedSize)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn ShouldApplyRasterizationScale(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ShouldApplyRasterizationScale)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn LocalToClientTransformMatrix(
        &self,
    ) -> windows_core::Result<windows_numerics::Matrix4x4> {
        let this = &windows_core::Interface::cast::<IContentSiteView2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).LocalToClientTransformMatrix)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn LocalToParentTransformMatrix(
        &self,
    ) -> windows_core::Result<windows_numerics::Matrix4x4> {
        let this = &windows_core::Interface::cast::<IContentSiteView2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).LocalToParentTransformMatrix)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn ProcessesKeyboardInput(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<IContentSiteView2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).ProcessesKeyboardInput)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn ProcessesPointerInput(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<IContentSiteView2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).ProcessesPointerInput)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn AutomationOption(&self) -> windows_core::Result<ContentAutomationOptions> {
        let this = &windows_core::Interface::cast::<IContentSiteViewAutomation>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).AutomationOption)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
impl windows_core::RuntimeType for ContentSiteView {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IContentSiteView>();
}
unsafe impl windows_core::Interface for ContentSiteView {
    type Vtable = <IContentSiteView as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IContentSiteView as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for ContentSiteView {
    const NAME: &'static str = "Microsoft.UI.Content.ContentSiteView";
}
unsafe impl Send for ContentSiteView {}
unsafe impl Sync for ContentSiteView {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ContentSizePolicy(pub i32);
impl ContentSizePolicy {
    pub const None: Self = Self(0);
    pub const ResizeContentToParentWindow: Self = Self(1);
    pub const ResizeParentWindowToContent: Self = Self(2);
}
impl windows_core::imp::TypeKind for ContentSizePolicy {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for ContentSizePolicy {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.UI.Content.ContentSizePolicy;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"Microsoft.UI.Content.ContentSizePolicy");
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DesktopAttachedSiteBridge(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    DesktopAttachedSiteBridge,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(
    DesktopAttachedSiteBridge,
    super::super::super::Windows::Foundation::IClosable,
    super::IClosableNotifier,
    IContentSiteBridge,
    IContentSiteInput
);
impl DesktopAttachedSiteBridge {
    pub fn Close(&self) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<
            super::super::super::Windows::Foundation::IClosable,
        >(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).Close)(windows_core::Interface::as_raw(this))
                .ok()
        }
    }
    pub fn IsClosed(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<super::IClosableNotifier>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).IsClosed)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Closed<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn() + Send + Sync + 'static,
    {
        let this = &windows_core::Interface::cast::<super::IClosableNotifier>(self)?;
        let handler = <super::ClosableNotifierHandler>::new(move || {
            handler();
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).Closed)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveClosed,
            ))
        }
    }
    pub fn FrameworkClosed<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn() + Send + Sync + 'static,
    {
        let this = &windows_core::Interface::cast::<super::IClosableNotifier>(self)?;
        let handler = <super::ClosableNotifierHandler>::new(move || {
            handler();
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).FrameworkClosed)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveFrameworkClosed,
            ))
        }
    }
    #[cfg(feature = "UI_Dispatching")]
    pub fn DispatcherQueue(&self) -> windows_core::Result<super::Dispatching::DispatcherQueue> {
        let this = &windows_core::Interface::cast::<IContentSiteBridge>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).DispatcherQueue)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn LayoutDirectionOverride(&self) -> windows_core::Result<ContentLayoutDirection> {
        let this = &windows_core::Interface::cast::<IContentSiteBridge>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).LayoutDirectionOverride)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
            .and_then(|r__: windows_reference::IReference<ContentLayoutDirection>| r__.Value())
        }
    }
    pub fn SetLayoutDirectionOverride(
        &self,
        value: Option<ContentLayoutDirection>,
    ) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<IContentSiteBridge>(self)?;
        let value__ =
            value.map(<windows_reference::IReference<ContentLayoutDirection> as From<_>>::from);
        unsafe {
            (windows_core::Interface::vtable(this).SetLayoutDirectionOverride)(
                windows_core::Interface::as_raw(this),
                windows_core::Param::param(value__.as_ref()).abi(),
            )
            .ok()
        }
    }
    pub fn OverrideScale(&self) -> windows_core::Result<f32> {
        let this = &windows_core::Interface::cast::<IContentSiteBridge>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).OverrideScale)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetOverrideScale(&self, value: f32) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<IContentSiteBridge>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetOverrideScale)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    pub fn ProcessesKeyboardInput(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<IContentSiteInput>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).ProcessesKeyboardInput)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetProcessesKeyboardInput(&self, value: bool) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<IContentSiteInput>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetProcessesKeyboardInput)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    pub fn ProcessesPointerInput(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<IContentSiteInput>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).ProcessesPointerInput)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetProcessesPointerInput(&self, value: bool) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<IContentSiteInput>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetProcessesPointerInput)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    pub fn SiteView(&self) -> windows_core::Result<ContentSiteView> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).SiteView)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn WindowId(&self) -> windows_core::Result<super::WindowId> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).WindowId)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    #[cfg(feature = "UI_Composition")]
    pub fn Connect<P0>(&self, content: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<ContentIsland>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).Connect)(
                windows_core::Interface::as_raw(self),
                content.param().abi(),
            )
            .ok()
        }
    }
    #[cfg(feature = "UI_Dispatching")]
    pub fn CreateFromWindowId<P0>(
        queue: P0,
        windowid: super::WindowId,
    ) -> windows_core::Result<Self>
    where
        P0: windows_core::Param<super::Dispatching::DispatcherQueue>,
    {
        Self::IDesktopAttachedSiteBridgeStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateFromWindowId)(
                windows_core::Interface::as_raw(this),
                queue.param().abi(),
                windowid,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    #[cfg(feature = "UI_Dispatching")]
    fn IDesktopAttachedSiteBridgeStatics<
        R,
        F: FnOnce(&IDesktopAttachedSiteBridgeStatics) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            DesktopAttachedSiteBridge,
            IDesktopAttachedSiteBridgeStatics,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for DesktopAttachedSiteBridge {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IDesktopAttachedSiteBridge>();
}
unsafe impl windows_core::Interface for DesktopAttachedSiteBridge {
    type Vtable = <IDesktopAttachedSiteBridge as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IDesktopAttachedSiteBridge as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for DesktopAttachedSiteBridge {
    const NAME: &'static str = "Microsoft.UI.Content.DesktopAttachedSiteBridge";
}
unsafe impl Send for DesktopAttachedSiteBridge {}
unsafe impl Sync for DesktopAttachedSiteBridge {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DesktopChildSiteBridge(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    DesktopChildSiteBridge,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(
    DesktopChildSiteBridge,
    super::super::super::Windows::Foundation::IClosable,
    super::IClosableNotifier,
    IContentSiteBridge,
    DesktopSiteBridge
);
impl DesktopChildSiteBridge {
    pub fn Close(&self) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<
            super::super::super::Windows::Foundation::IClosable,
        >(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).Close)(windows_core::Interface::as_raw(this))
                .ok()
        }
    }
    pub fn IsClosed(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<super::IClosableNotifier>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).IsClosed)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Closed<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn() + Send + Sync + 'static,
    {
        let this = &windows_core::Interface::cast::<super::IClosableNotifier>(self)?;
        let handler = <super::ClosableNotifierHandler>::new(move || {
            handler();
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).Closed)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveClosed,
            ))
        }
    }
    pub fn FrameworkClosed<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn() + Send + Sync + 'static,
    {
        let this = &windows_core::Interface::cast::<super::IClosableNotifier>(self)?;
        let handler = <super::ClosableNotifierHandler>::new(move || {
            handler();
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).FrameworkClosed)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveFrameworkClosed,
            ))
        }
    }
    #[cfg(feature = "UI_Dispatching")]
    pub fn DispatcherQueue(&self) -> windows_core::Result<super::Dispatching::DispatcherQueue> {
        let this = &windows_core::Interface::cast::<IContentSiteBridge>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).DispatcherQueue)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn LayoutDirectionOverride(&self) -> windows_core::Result<ContentLayoutDirection> {
        let this = &windows_core::Interface::cast::<IContentSiteBridge>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).LayoutDirectionOverride)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
            .and_then(|r__: windows_reference::IReference<ContentLayoutDirection>| r__.Value())
        }
    }
    pub fn SetLayoutDirectionOverride(
        &self,
        value: Option<ContentLayoutDirection>,
    ) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<IContentSiteBridge>(self)?;
        let value__ =
            value.map(<windows_reference::IReference<ContentLayoutDirection> as From<_>>::from);
        unsafe {
            (windows_core::Interface::vtable(this).SetLayoutDirectionOverride)(
                windows_core::Interface::as_raw(this),
                windows_core::Param::param(value__.as_ref()).abi(),
            )
            .ok()
        }
    }
    pub fn OverrideScale(&self) -> windows_core::Result<f32> {
        let this = &windows_core::Interface::cast::<IContentSiteBridge>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).OverrideScale)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetOverrideScale(&self, value: f32) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<IContentSiteBridge>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetOverrideScale)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    pub fn ResizePolicy(&self) -> windows_core::Result<ContentSizePolicy> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ResizePolicy)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetResizePolicy(&self, value: ContentSizePolicy) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetResizePolicy)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn SiteView(&self) -> windows_core::Result<ContentSiteView> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).SiteView)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    #[cfg(feature = "UI_Composition")]
    pub fn Create<P0>(compositor: P0, parentwindowid: super::WindowId) -> windows_core::Result<Self>
    where
        P0: windows_core::Param<super::Composition::Compositor>,
    {
        Self::IDesktopChildSiteBridgeStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Create)(
                windows_core::Interface::as_raw(this),
                compositor.param().abi(),
                parentwindowid,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    #[cfg(feature = "UI_Dispatching")]
    pub fn CreateWithDispatcherQueue<P0>(
        queue: P0,
        parentwindowid: super::WindowId,
    ) -> windows_core::Result<Self>
    where
        P0: windows_core::Param<super::Dispatching::DispatcherQueue>,
    {
        Self::IDesktopChildSiteBridgeStatics2(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateWithDispatcherQueue)(
                windows_core::Interface::as_raw(this),
                queue.param().abi(),
                parentwindowid,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub fn IsEnabled(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<IDesktopSiteBridge>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).IsEnabled)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn IsVisible(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<IDesktopSiteBridge>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).IsVisible)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn WindowId(&self) -> windows_core::Result<super::WindowId> {
        let this = &windows_core::Interface::cast::<IDesktopSiteBridge>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).WindowId)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    #[cfg(feature = "UI_Composition")]
    pub fn Connect<P0>(&self, content: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<ContentIsland>,
    {
        let this = &windows_core::Interface::cast::<IDesktopSiteBridge>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).Connect)(
                windows_core::Interface::as_raw(this),
                content.param().abi(),
            )
            .ok()
        }
    }
    pub fn Disable(&self) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<IDesktopSiteBridge>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).Disable)(windows_core::Interface::as_raw(this))
                .ok()
        }
    }
    pub fn Enable(&self) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<IDesktopSiteBridge>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).Enable)(windows_core::Interface::as_raw(this))
                .ok()
        }
    }
    pub fn Hide(&self) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<IDesktopSiteBridge>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).Hide)(windows_core::Interface::as_raw(this)).ok()
        }
    }
    #[cfg(feature = "Graphics")]
    pub fn MoveAndResize(
        &self,
        rect: super::super::super::Windows::Graphics::RectInt32,
    ) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<IDesktopSiteBridge>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).MoveAndResize)(
                windows_core::Interface::as_raw(this),
                rect,
            )
            .ok()
        }
    }
    pub fn MoveInZOrderAtBottom(&self) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<IDesktopSiteBridge>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).MoveInZOrderAtBottom)(
                windows_core::Interface::as_raw(this),
            )
            .ok()
        }
    }
    pub fn MoveInZOrderAtTop(&self) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<IDesktopSiteBridge>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).MoveInZOrderAtTop)(
                windows_core::Interface::as_raw(this),
            )
            .ok()
        }
    }
    pub fn MoveInZOrderBelow(&self, windowid: super::WindowId) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<IDesktopSiteBridge>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).MoveInZOrderBelow)(
                windows_core::Interface::as_raw(this),
                windowid,
            )
            .ok()
        }
    }
    pub fn Show(&self) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<IDesktopSiteBridge>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).Show)(windows_core::Interface::as_raw(this)).ok()
        }
    }
    #[cfg(feature = "UI_Composition")]
    fn IDesktopChildSiteBridgeStatics<
        R,
        F: FnOnce(&IDesktopChildSiteBridgeStatics) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            DesktopChildSiteBridge,
            IDesktopChildSiteBridgeStatics,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    #[cfg(feature = "UI_Dispatching")]
    fn IDesktopChildSiteBridgeStatics2<
        R,
        F: FnOnce(&IDesktopChildSiteBridgeStatics2) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            DesktopChildSiteBridge,
            IDesktopChildSiteBridgeStatics2,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for DesktopChildSiteBridge {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IDesktopChildSiteBridge>();
}
unsafe impl windows_core::Interface for DesktopChildSiteBridge {
    type Vtable = <IDesktopChildSiteBridge as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IDesktopChildSiteBridge as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for DesktopChildSiteBridge {
    const NAME: &'static str = "Microsoft.UI.Content.DesktopChildSiteBridge";
}
unsafe impl Send for DesktopChildSiteBridge {}
unsafe impl Sync for DesktopChildSiteBridge {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DesktopPopupSiteBridge(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    DesktopPopupSiteBridge,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(
    DesktopPopupSiteBridge,
    super::super::super::Windows::Foundation::IClosable,
    super::IClosableNotifier,
    IContentSiteAutomation,
    IContentSiteBridge,
    IContentSiteLink
);
impl DesktopPopupSiteBridge {
    pub fn Close(&self) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<
            super::super::super::Windows::Foundation::IClosable,
        >(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).Close)(windows_core::Interface::as_raw(this))
                .ok()
        }
    }
    pub fn IsClosed(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<super::IClosableNotifier>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).IsClosed)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Closed<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn() + Send + Sync + 'static,
    {
        let this = &windows_core::Interface::cast::<super::IClosableNotifier>(self)?;
        let handler = <super::ClosableNotifierHandler>::new(move || {
            handler();
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).Closed)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveClosed,
            ))
        }
    }
    pub fn FrameworkClosed<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn() + Send + Sync + 'static,
    {
        let this = &windows_core::Interface::cast::<super::IClosableNotifier>(self)?;
        let handler = <super::ClosableNotifierHandler>::new(move || {
            handler();
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).FrameworkClosed)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveFrameworkClosed,
            ))
        }
    }
    pub fn AutomationOption(&self) -> windows_core::Result<ContentAutomationOptions> {
        let this = &windows_core::Interface::cast::<IContentSiteAutomation>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).AutomationOption)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetAutomationOption(&self, value: ContentAutomationOptions) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<IContentSiteAutomation>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetAutomationOption)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    pub fn AutomationProvider(&self) -> windows_core::Result<windows_core::IInspectable> {
        let this = &windows_core::Interface::cast::<IContentSiteAutomation>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).AutomationProvider)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn FragmentRootAutomationProviderRequested<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<IContentSiteAutomation>,
                windows_core::Ref<ContentSiteAutomationProviderRequestedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<IContentSiteAutomation>(self)?;
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            IContentSiteAutomation,
            ContentSiteAutomationProviderRequestedEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this)
                .FragmentRootAutomationProviderRequested)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveFragmentRootAutomationProviderRequested,
            ))
        }
    }
    pub fn NextSiblingAutomationProviderRequested<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<IContentSiteAutomation>,
                windows_core::Ref<ContentSiteAutomationProviderRequestedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<IContentSiteAutomation>(self)?;
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            IContentSiteAutomation,
            ContentSiteAutomationProviderRequestedEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this)
                .NextSiblingAutomationProviderRequested)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveNextSiblingAutomationProviderRequested,
            ))
        }
    }
    pub fn ParentAutomationProviderRequested<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<IContentSiteAutomation>,
                windows_core::Ref<ContentSiteAutomationProviderRequestedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<IContentSiteAutomation>(self)?;
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            IContentSiteAutomation,
            ContentSiteAutomationProviderRequestedEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ =
                (windows_core::Interface::vtable(this).ParentAutomationProviderRequested)(
                    windows_core::Interface::as_raw(this),
                    windows_core::Interface::as_raw(&handler),
                    &mut result__,
                )
                .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveParentAutomationProviderRequested,
            ))
        }
    }
    pub fn PreviousSiblingAutomationProviderRequested<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<IContentSiteAutomation>,
                windows_core::Ref<ContentSiteAutomationProviderRequestedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<IContentSiteAutomation>(self)?;
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            IContentSiteAutomation,
            ContentSiteAutomationProviderRequestedEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this)
                .PreviousSiblingAutomationProviderRequested)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this)
                    .RemovePreviousSiblingAutomationProviderRequested,
            ))
        }
    }
    #[cfg(feature = "UI_Dispatching")]
    pub fn DispatcherQueue(&self) -> windows_core::Result<super::Dispatching::DispatcherQueue> {
        let this = &windows_core::Interface::cast::<IContentSiteBridge>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).DispatcherQueue)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn LayoutDirectionOverride(&self) -> windows_core::Result<ContentLayoutDirection> {
        let this = &windows_core::Interface::cast::<IContentSiteBridge>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).LayoutDirectionOverride)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
            .and_then(|r__: windows_reference::IReference<ContentLayoutDirection>| r__.Value())
        }
    }
    pub fn SetLayoutDirectionOverride(
        &self,
        value: Option<ContentLayoutDirection>,
    ) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<IContentSiteBridge>(self)?;
        let value__ =
            value.map(<windows_reference::IReference<ContentLayoutDirection> as From<_>>::from);
        unsafe {
            (windows_core::Interface::vtable(this).SetLayoutDirectionOverride)(
                windows_core::Interface::as_raw(this),
                windows_core::Param::param(value__.as_ref()).abi(),
            )
            .ok()
        }
    }
    pub fn OverrideScale(&self) -> windows_core::Result<f32> {
        let this = &windows_core::Interface::cast::<IContentSiteBridge>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).OverrideScale)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetOverrideScale(&self, value: f32) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<IContentSiteBridge>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetOverrideScale)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    #[cfg(feature = "UI_Composition")]
    pub fn Parent(&self) -> windows_core::Result<ContentIsland> {
        let this = &windows_core::Interface::cast::<IContentSiteLink>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Parent)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn IsEnabled(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsEnabled)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn IsVisible(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsVisible)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SiteView(&self) -> windows_core::Result<ContentSiteView> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).SiteView)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn WindowId(&self) -> windows_core::Result<super::WindowId> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).WindowId)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    #[cfg(feature = "UI_Composition")]
    pub fn Connect<P0>(&self, content: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<ContentIsland>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).Connect)(
                windows_core::Interface::as_raw(self),
                content.param().abi(),
            )
            .ok()
        }
    }
    pub fn Disable(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).Disable)(windows_core::Interface::as_raw(self))
                .ok()
        }
    }
    pub fn Enable(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).Enable)(windows_core::Interface::as_raw(self))
                .ok()
        }
    }
    pub fn Hide(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).Hide)(windows_core::Interface::as_raw(self)).ok()
        }
    }
    #[cfg(feature = "Graphics")]
    pub fn MoveAndResize(
        &self,
        rect: super::super::super::Windows::Graphics::RectInt32,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).MoveAndResize)(
                windows_core::Interface::as_raw(self),
                rect,
            )
            .ok()
        }
    }
    pub fn MoveInZOrderAtBottom(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).MoveInZOrderAtBottom)(
                windows_core::Interface::as_raw(self),
            )
            .ok()
        }
    }
    pub fn MoveInZOrderAtTop(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).MoveInZOrderAtTop)(
                windows_core::Interface::as_raw(self),
            )
            .ok()
        }
    }
    pub fn MoveInZOrderBelow(&self, windowid: super::WindowId) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).MoveInZOrderBelow)(
                windows_core::Interface::as_raw(self),
                windowid,
            )
            .ok()
        }
    }
    pub fn Show(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).Show)(windows_core::Interface::as_raw(self)).ok()
        }
    }
    #[cfg(feature = "UI_Composition")]
    pub fn Create<P0>(parent: P0) -> windows_core::Result<Self>
    where
        P0: windows_core::Param<ContentIsland>,
    {
        Self::IDesktopPopupSiteBridgeStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Create)(
                windows_core::Interface::as_raw(this),
                parent.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    #[cfg(feature = "UI_Composition")]
    fn IDesktopPopupSiteBridgeStatics<
        R,
        F: FnOnce(&IDesktopPopupSiteBridgeStatics) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            DesktopPopupSiteBridge,
            IDesktopPopupSiteBridgeStatics,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for DesktopPopupSiteBridge {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IDesktopPopupSiteBridge>();
}
unsafe impl windows_core::Interface for DesktopPopupSiteBridge {
    type Vtable = <IDesktopPopupSiteBridge as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IDesktopPopupSiteBridge as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for DesktopPopupSiteBridge {
    const NAME: &'static str = "Microsoft.UI.Content.DesktopPopupSiteBridge";
}
unsafe impl Send for DesktopPopupSiteBridge {}
unsafe impl Sync for DesktopPopupSiteBridge {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DesktopSiteBridge(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    DesktopSiteBridge,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(
    DesktopSiteBridge,
    super::super::super::Windows::Foundation::IClosable,
    super::IClosableNotifier,
    IContentSiteBridge
);
impl DesktopSiteBridge {
    pub fn Close(&self) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<
            super::super::super::Windows::Foundation::IClosable,
        >(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).Close)(windows_core::Interface::as_raw(this))
                .ok()
        }
    }
    pub fn IsClosed(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<super::IClosableNotifier>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).IsClosed)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Closed<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn() + Send + Sync + 'static,
    {
        let this = &windows_core::Interface::cast::<super::IClosableNotifier>(self)?;
        let handler = <super::ClosableNotifierHandler>::new(move || {
            handler();
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).Closed)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveClosed,
            ))
        }
    }
    pub fn FrameworkClosed<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn() + Send + Sync + 'static,
    {
        let this = &windows_core::Interface::cast::<super::IClosableNotifier>(self)?;
        let handler = <super::ClosableNotifierHandler>::new(move || {
            handler();
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).FrameworkClosed)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveFrameworkClosed,
            ))
        }
    }
    #[cfg(feature = "UI_Dispatching")]
    pub fn DispatcherQueue(&self) -> windows_core::Result<super::Dispatching::DispatcherQueue> {
        let this = &windows_core::Interface::cast::<IContentSiteBridge>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).DispatcherQueue)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn LayoutDirectionOverride(&self) -> windows_core::Result<ContentLayoutDirection> {
        let this = &windows_core::Interface::cast::<IContentSiteBridge>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).LayoutDirectionOverride)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
            .and_then(|r__: windows_reference::IReference<ContentLayoutDirection>| r__.Value())
        }
    }
    pub fn SetLayoutDirectionOverride(
        &self,
        value: Option<ContentLayoutDirection>,
    ) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<IContentSiteBridge>(self)?;
        let value__ =
            value.map(<windows_reference::IReference<ContentLayoutDirection> as From<_>>::from);
        unsafe {
            (windows_core::Interface::vtable(this).SetLayoutDirectionOverride)(
                windows_core::Interface::as_raw(this),
                windows_core::Param::param(value__.as_ref()).abi(),
            )
            .ok()
        }
    }
    pub fn OverrideScale(&self) -> windows_core::Result<f32> {
        let this = &windows_core::Interface::cast::<IContentSiteBridge>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).OverrideScale)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetOverrideScale(&self, value: f32) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<IContentSiteBridge>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetOverrideScale)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    pub fn IsEnabled(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsEnabled)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn IsVisible(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsVisible)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn WindowId(&self) -> windows_core::Result<super::WindowId> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).WindowId)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    #[cfg(feature = "UI_Composition")]
    pub fn Connect<P0>(&self, content: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<ContentIsland>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).Connect)(
                windows_core::Interface::as_raw(self),
                content.param().abi(),
            )
            .ok()
        }
    }
    pub fn Disable(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).Disable)(windows_core::Interface::as_raw(self))
                .ok()
        }
    }
    pub fn Enable(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).Enable)(windows_core::Interface::as_raw(self))
                .ok()
        }
    }
    pub fn Hide(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).Hide)(windows_core::Interface::as_raw(self)).ok()
        }
    }
    #[cfg(feature = "Graphics")]
    pub fn MoveAndResize(
        &self,
        rect: super::super::super::Windows::Graphics::RectInt32,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).MoveAndResize)(
                windows_core::Interface::as_raw(self),
                rect,
            )
            .ok()
        }
    }
    pub fn MoveInZOrderAtBottom(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).MoveInZOrderAtBottom)(
                windows_core::Interface::as_raw(self),
            )
            .ok()
        }
    }
    pub fn MoveInZOrderAtTop(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).MoveInZOrderAtTop)(
                windows_core::Interface::as_raw(self),
            )
            .ok()
        }
    }
    pub fn MoveInZOrderBelow(&self, windowid: super::WindowId) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).MoveInZOrderBelow)(
                windows_core::Interface::as_raw(self),
                windowid,
            )
            .ok()
        }
    }
    pub fn Show(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).Show)(windows_core::Interface::as_raw(self)).ok()
        }
    }
    pub fn IsSupported() -> windows_core::Result<bool> {
        Self::IDesktopSiteBridgeStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).IsSupported)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    fn IDesktopSiteBridgeStatics<
        R,
        F: FnOnce(&IDesktopSiteBridgeStatics) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            DesktopSiteBridge,
            IDesktopSiteBridgeStatics,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for DesktopSiteBridge {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IDesktopSiteBridge>();
}
unsafe impl windows_core::Interface for DesktopSiteBridge {
    type Vtable = <IDesktopSiteBridge as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IDesktopSiteBridge as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for DesktopSiteBridge {
    const NAME: &'static str = "Microsoft.UI.Content.DesktopSiteBridge";
}
unsafe impl Send for DesktopSiteBridge {}
unsafe impl Sync for DesktopSiteBridge {}
windows_core::imp::define_winrt_interface!(
    IChildSiteLink,
    IChildSiteLink_Vtbl,
    0xb5a64814_608b_5fb7_a7cb_eb628fd588cd,
    b"Microsoft.UI.Content.IChildSiteLink"
);
#[repr(C)]
#[doc(hidden)]
pub struct IChildSiteLink_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub ActualSize: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut windows_numerics::Vector2,
    ) -> windows_core::HRESULT,
    pub SetActualSize: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        windows_numerics::Vector2,
    ) -> windows_core::HRESULT,
    #[cfg(feature = "UI_Dispatching")]
    pub DispatcherQueue: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI_Dispatching"))]
    DispatcherQueue: usize,
    pub LocalToParentTransformMatrix: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut windows_numerics::Matrix4x4,
    ) -> windows_core::HRESULT,
    pub SetLocalToParentTransformMatrix: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        windows_numerics::Matrix4x4,
    ) -> windows_core::HRESULT,
    pub SiteView: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(feature = "UI_Composition")]
    pub Connect: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI_Composition"))]
    Connect: usize,
}
windows_core::imp::define_winrt_interface!(
    IChildSiteLinkStatics,
    IChildSiteLinkStatics_Vtbl,
    0x28edc98a_4f94_50b1_8a87_9e7169ebf4b7,
    b"Microsoft.UI.Content.IChildSiteLinkStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct IChildSiteLinkStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    #[cfg(feature = "UI_Composition")]
    pub Create: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI_Composition"))]
    Create: usize,
    #[cfg(feature = "UI_Composition")]
    pub CreateForSystemVisual: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI_Composition"))]
    CreateForSystemVisual: usize,
}
windows_core::imp::define_winrt_interface!(
    IContentCoordinateConverter,
    IContentCoordinateConverter_Vtbl,
    0x10a11230_5eb4_5840_a346_570f4a49040f,
    b"Microsoft.UI.Content.IContentCoordinateConverter"
);
#[repr(C)]
#[doc(hidden)]
pub struct IContentCoordinateConverter_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    #[cfg(feature = "Graphics")]
    pub ConvertLocalToScreenWithPoint: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        super::super::super::Windows::Foundation::Point,
        *mut super::super::super::Windows::Graphics::PointInt32,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Graphics"))]
    ConvertLocalToScreenWithPoint: usize,
    #[cfg(feature = "Graphics")]
    pub ConvertLocalToScreenWithPoints: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        u32,
        *const super::super::super::Windows::Foundation::Point,
        *mut u32,
        *mut *mut super::super::super::Windows::Graphics::PointInt32,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Graphics"))]
    ConvertLocalToScreenWithPoints: usize,
    #[cfg(feature = "Graphics")]
    pub ConvertLocalToScreenWithPointsAndRoundingMode:
        unsafe extern "system" fn(
            *mut core::ffi::c_void,
            u32,
            *const super::super::super::Windows::Foundation::Point,
            ContentCoordinateRoundingMode,
            *mut u32,
            *mut *mut super::super::super::Windows::Graphics::PointInt32,
        ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Graphics"))]
    ConvertLocalToScreenWithPointsAndRoundingMode: usize,
    #[cfg(feature = "Graphics")]
    pub ConvertLocalToScreenWithRect: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        super::super::super::Windows::Foundation::Rect,
        *mut super::super::super::Windows::Graphics::RectInt32,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Graphics"))]
    ConvertLocalToScreenWithRect: usize,
    #[cfg(feature = "Graphics")]
    pub ConvertScreenToLocalWithPoint: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        super::super::super::Windows::Graphics::PointInt32,
        *mut super::super::super::Windows::Foundation::Point,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Graphics"))]
    ConvertScreenToLocalWithPoint: usize,
    #[cfg(feature = "Graphics")]
    pub ConvertScreenToLocalWithPoints: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        u32,
        *const super::super::super::Windows::Graphics::PointInt32,
        *mut u32,
        *mut *mut super::super::super::Windows::Foundation::Point,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Graphics"))]
    ConvertScreenToLocalWithPoints: usize,
    #[cfg(feature = "Graphics")]
    pub ConvertScreenToLocalWithRect: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        super::super::super::Windows::Graphics::RectInt32,
        *mut super::super::super::Windows::Foundation::Rect,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Graphics"))]
    ConvertScreenToLocalWithRect: usize,
}
windows_core::imp::define_winrt_interface!(
    IContentCoordinateConverterFactory,
    IContentCoordinateConverterFactory_Vtbl,
    0xa4b216ee_0e26_56bd_9209_a75cf9d80f27,
    b"Microsoft.UI.Content.IContentCoordinateConverterFactory"
);
#[repr(C)]
#[doc(hidden)]
pub struct IContentCoordinateConverterFactory_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IContentCoordinateConverterStatics,
    IContentCoordinateConverterStatics_Vtbl,
    0xf56374ce_b6df_5b42_a58f_4e3bb039e3a9,
    b"Microsoft.UI.Content.IContentCoordinateConverterStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct IContentCoordinateConverterStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CreateForWindowId: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        super::WindowId,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IContentDeferral,
    IContentDeferral_Vtbl,
    0x470529f5_cd93_599b_968e_f8a689bc3a07,
    b"Microsoft.UI.Content.IContentDeferral"
);
#[repr(C)]
#[doc(hidden)]
pub struct IContentDeferral_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Complete: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IContentEnvironmentSettingChangedEventArgs,
    IContentEnvironmentSettingChangedEventArgs_Vtbl,
    0x76478051_fc80_5eec_a3f3_62606abe06b7,
    b"Microsoft.UI.Content.IContentEnvironmentSettingChangedEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct IContentEnvironmentSettingChangedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub SettingName: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IContentEnvironmentStateChangedEventArgs,
    IContentEnvironmentStateChangedEventArgs_Vtbl,
    0x8970fa4f_10ba_5f67_970b_8c72bc009b67,
    b"Microsoft.UI.Content.IContentEnvironmentStateChangedEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct IContentEnvironmentStateChangedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub DidAppWindowIdChange:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub DidDisplayIdChange:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IContentEnvironmentStateChangedEventArgs2,
    IContentEnvironmentStateChangedEventArgs2_Vtbl,
    0xcec0497d_76c7_544b_bf6e_816c9b16c99f,
    b"Microsoft.UI.Content.IContentEnvironmentStateChangedEventArgs2"
);
#[repr(C)]
#[doc(hidden)]
pub struct IContentEnvironmentStateChangedEventArgs2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub DidDisplayScaleChange:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IContentIsland,
    IContentIsland_Vtbl,
    0x5b2504ba_361c_50aa_bd6e_4122c6d93889,
    b"Microsoft.UI.Content.IContentIsland"
);
#[repr(C)]
#[doc(hidden)]
pub struct IContentIsland_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub ActualSize: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut windows_numerics::Vector2,
    ) -> windows_core::HRESULT,
    pub AppData: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetAppData: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CoordinateConverter: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(feature = "Foundation_Collections")]
    pub CustomProperties: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Foundation_Collections"))]
    CustomProperties: usize,
    #[cfg(feature = "UI_Dispatching")]
    pub DispatcherQueue: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI_Dispatching"))]
    DispatcherQueue: usize,
    pub Environment: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Id: unsafe extern "system" fn(*mut core::ffi::c_void, *mut u64) -> windows_core::HRESULT,
    pub IsConnected:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub IsHitTestVisibleWhenTransparent:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetIsHitTestVisibleWhenTransparent:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub IsIslandEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetIsIslandEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub IsIslandVisible:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetIsIslandVisible:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub IsSiteEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub IsSiteVisible:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub LayoutDirection: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut ContentLayoutDirection,
    ) -> windows_core::HRESULT,
    pub RasterizationScale:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut f32) -> windows_core::HRESULT,
    pub GetAutomationHostProvider: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetStateChangeDeferral: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub RequestSize: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        windows_numerics::Vector2,
    ) -> windows_core::HRESULT,
    #[cfg(feature = "UI_Composition")]
    pub AutomationProviderRequested: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI_Composition"))]
    AutomationProviderRequested: usize,
    pub RemoveAutomationProviderRequested:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    #[cfg(feature = "UI_Composition")]
    pub StateChanged: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI_Composition"))]
    StateChanged: usize,
    pub RemoveStateChanged:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IContentIsland2,
    IContentIsland2_Vtbl,
    0x9f891825_4f83_5ada_9ebd_9d329460aede,
    b"Microsoft.UI.Content.IContentIsland2"
);
#[repr(C)]
#[doc(hidden)]
pub struct IContentIsland2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Children: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub LocalToClientTransformMatrix: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut windows_numerics::Matrix4x4,
    ) -> windows_core::HRESULT,
    pub LocalToParentTransformMatrix: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut windows_numerics::Matrix4x4,
    ) -> windows_core::HRESULT,
    pub Popups: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ProcessesKeyboardInput:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub ProcessesPointerInput:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IContentIslandAutomation,
    IContentIslandAutomation_Vtbl,
    0x8752c11e_1896_565a_bfb0_2b0770030e97,
    b"Microsoft.UI.Content.IContentIslandAutomation"
);
#[repr(C)]
#[doc(hidden)]
pub struct IContentIslandAutomation_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub AutomationOption: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut ContentAutomationOptions,
    ) -> windows_core::HRESULT,
    pub FragmentRootAutomationProvider: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub NextSiblingAutomationProvider: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ParentAutomationProvider: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub PreviousSiblingAutomationProvider: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IContentIslandAutomationProviderRequestedEventArgs,
    IContentIslandAutomationProviderRequestedEventArgs_Vtbl,
    0x9fe24bed_2b9c_5137_887f_403c94841824,
    b"Microsoft.UI.Content.IContentIslandAutomationProviderRequestedEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct IContentIslandAutomationProviderRequestedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub AutomationProvider: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetAutomationProvider: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Handled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetHandled:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IContentIslandEnvironment,
    IContentIslandEnvironment_Vtbl,
    0xc334236d_da88_566d_811d_74aef2eba978,
    b"Microsoft.UI.Content.IContentIslandEnvironment"
);
#[repr(C)]
#[doc(hidden)]
pub struct IContentIslandEnvironment_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub AppWindowId: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::WindowId,
    ) -> windows_core::HRESULT,
    pub DisplayId: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::DisplayId,
    ) -> windows_core::HRESULT,
    pub SettingChanged: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveSettingChanged:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub StateChanged: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveStateChanged:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IContentIslandEnvironment2,
    IContentIslandEnvironment2_Vtbl,
    0x6bf81a71_c1e4_54d6_ac0d_02bcff5297e7,
    b"Microsoft.UI.Content.IContentIslandEnvironment2"
);
#[repr(C)]
#[doc(hidden)]
pub struct IContentIslandEnvironment2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub DisplayScale:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut f32) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IContentIslandEnvironmentFactory,
    IContentIslandEnvironmentFactory_Vtbl,
    0x47a782d6_b177_5c1e_bf87_90437dd809d0,
    b"Microsoft.UI.Content.IContentIslandEnvironmentFactory"
);
#[repr(C)]
#[doc(hidden)]
pub struct IContentIslandEnvironmentFactory_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IContentIslandFactory,
    IContentIslandFactory_Vtbl,
    0x82383f52_e81a_5ec9_a954_bac8a931ba7d,
    b"Microsoft.UI.Content.IContentIslandFactory"
);
#[repr(C)]
#[doc(hidden)]
pub struct IContentIslandFactory_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IContentIslandStateChangedEventArgs,
    IContentIslandStateChangedEventArgs_Vtbl,
    0xc828eeb2_0c62_5b40_9d48_77c06083c278,
    b"Microsoft.UI.Content.IContentIslandStateChangedEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct IContentIslandStateChangedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub DidActualSizeChange:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub DidSiteEnabledChange:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub DidSiteVisibleChange:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub DidLayoutDirectionChange:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub DidRasterizationScaleChange:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IContentIslandStateChangedEventArgs2,
    IContentIslandStateChangedEventArgs2_Vtbl,
    0x8ad25be1_a89a_5872_896e_8298dd20eb0d,
    b"Microsoft.UI.Content.IContentIslandStateChangedEventArgs2"
);
#[repr(C)]
#[doc(hidden)]
pub struct IContentIslandStateChangedEventArgs2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub DidLocalToClientTransformMatrixChange:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub DidLocalToParentTransformMatrixChange:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IContentIslandStatics,
    IContentIslandStatics_Vtbl,
    0x7b9eb7cc_8c43_5e0a_ab23_ab48628fd223,
    b"Microsoft.UI.Content.IContentIslandStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct IContentIslandStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    #[cfg(feature = "UI_Composition")]
    pub Create: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI_Composition"))]
    Create: usize,
    #[cfg(feature = "UI_Composition")]
    pub FindAllForCompositor: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut u32,
        *mut *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI_Composition"))]
    FindAllForCompositor: usize,
    #[cfg(feature = "UI_Composition")]
    pub FindAllForCurrentThread: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut u32,
        *mut *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI_Composition"))]
    FindAllForCurrentThread: usize,
    #[cfg(feature = "UI_Composition")]
    pub GetByVisual: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI_Composition"))]
    GetByVisual: usize,
    #[cfg(feature = "UI_Composition")]
    pub GetFromId: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        u64,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI_Composition"))]
    GetFromId: usize,
}
windows_core::imp::define_winrt_interface!(
    IContentIslandStatics2,
    IContentIslandStatics2_Vtbl,
    0xb2c6fa77_13c9_5064_bb1d_f878d86acc65,
    b"Microsoft.UI.Content.IContentIslandStatics2"
);
#[repr(C)]
#[doc(hidden)]
pub struct IContentIslandStatics2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    #[cfg(all(feature = "UI_Composition", feature = "UI_Dispatching"))]
    pub CreateForSystemVisual: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(all(feature = "UI_Composition", feature = "UI_Dispatching")))]
    CreateForSystemVisual: usize,
    #[cfg(feature = "UI_Composition")]
    pub FindAllForSystemCompositor: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut u32,
        *mut *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI_Composition"))]
    FindAllForSystemCompositor: usize,
    #[cfg(feature = "UI_Composition")]
    pub GetBySystemVisual: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI_Composition"))]
    GetBySystemVisual: usize,
}
windows_core::imp::define_winrt_interface!(
    IContentSite,
    IContentSite_Vtbl,
    0x996c60c4_02b2_5eef_93b0_dd6b1ec2fd7b,
    b"Microsoft.UI.Content.IContentSite"
);
#[repr(C)]
#[doc(hidden)]
pub struct IContentSite_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub ActualSize: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut windows_numerics::Vector2,
    ) -> windows_core::HRESULT,
    pub SetActualSize: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        windows_numerics::Vector2,
    ) -> windows_core::HRESULT,
    #[cfg(feature = "Graphics")]
    pub ClientSize: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::super::Windows::Graphics::SizeInt32,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Graphics"))]
    ClientSize: usize,
    #[cfg(feature = "Graphics")]
    pub SetClientSize: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        super::super::super::Windows::Graphics::SizeInt32,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Graphics"))]
    SetClientSize: usize,
    pub CoordinateConverter: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(feature = "UI_Dispatching")]
    pub DispatcherQueue: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI_Dispatching"))]
    DispatcherQueue: usize,
    pub Environment: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub IsConnected:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub IsSiteEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetIsSiteEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub IsSiteVisible:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetIsSiteVisible:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub LayoutDirection: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut ContentLayoutDirection,
    ) -> windows_core::HRESULT,
    pub SetLayoutDirection: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        ContentLayoutDirection,
    ) -> windows_core::HRESULT,
    pub OverrideScale:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut f32) -> windows_core::HRESULT,
    pub SetOverrideScale:
        unsafe extern "system" fn(*mut core::ffi::c_void, f32) -> windows_core::HRESULT,
    pub ParentScale:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut f32) -> windows_core::HRESULT,
    pub SetParentScale:
        unsafe extern "system" fn(*mut core::ffi::c_void, f32) -> windows_core::HRESULT,
    pub RasterizationScale:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut f32) -> windows_core::HRESULT,
    pub RequestedSize: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut windows_numerics::Vector2,
    ) -> windows_core::HRESULT,
    pub ShouldApplyRasterizationScale:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetShouldApplyRasterizationScale:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub View: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetIslandStateChangeDeferral: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub RequestedStateChanged: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveRequestedStateChanged:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IContentSite2,
    IContentSite2_Vtbl,
    0xc3f0149e_3f8c_5961_9d04_cd6c8a7f6026,
    b"Microsoft.UI.Content.IContentSite2"
);
#[repr(C)]
#[doc(hidden)]
pub struct IContentSite2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub LocalToClientTransformMatrix: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut windows_numerics::Matrix4x4,
    ) -> windows_core::HRESULT,
    pub LocalToParentTransformMatrix: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut windows_numerics::Matrix4x4,
    ) -> windows_core::HRESULT,
    pub SetLocalToParentTransformMatrix: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        windows_numerics::Matrix4x4,
    ) -> windows_core::HRESULT,
    pub ProcessesKeyboardInput:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetProcessesKeyboardInput:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub ProcessesPointerInput:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetProcessesPointerInput:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IContentSiteAutomation,
    IContentSiteAutomation_Vtbl,
    0xdb4f4683_cd76_50d0_9ae1_044ceb3d3c7a,
    b"Microsoft.UI.Content.IContentSiteAutomation"
);
windows_core::imp::interface_hierarchy!(
    IContentSiteAutomation,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl IContentSiteAutomation {
    pub fn AutomationOption(&self) -> windows_core::Result<ContentAutomationOptions> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AutomationOption)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetAutomationOption(&self, value: ContentAutomationOptions) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetAutomationOption)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn AutomationProvider(&self) -> windows_core::Result<windows_core::IInspectable> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AutomationProvider)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn FragmentRootAutomationProviderRequested<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<Self>,
                windows_core::Ref<ContentSiteAutomationProviderRequestedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            ContentSiteAutomationProviderRequestedEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self)
                .FragmentRootAutomationProviderRequested)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveFragmentRootAutomationProviderRequested,
            ))
        }
    }
    pub fn NextSiblingAutomationProviderRequested<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<Self>,
                windows_core::Ref<ContentSiteAutomationProviderRequestedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            ContentSiteAutomationProviderRequestedEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self)
                .NextSiblingAutomationProviderRequested)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveNextSiblingAutomationProviderRequested,
            ))
        }
    }
    pub fn ParentAutomationProviderRequested<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<Self>,
                windows_core::Ref<ContentSiteAutomationProviderRequestedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            ContentSiteAutomationProviderRequestedEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ =
                (windows_core::Interface::vtable(self).ParentAutomationProviderRequested)(
                    windows_core::Interface::as_raw(self),
                    windows_core::Interface::as_raw(&handler),
                    &mut result__,
                )
                .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveParentAutomationProviderRequested,
            ))
        }
    }
    pub fn PreviousSiblingAutomationProviderRequested<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<Self>,
                windows_core::Ref<ContentSiteAutomationProviderRequestedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            ContentSiteAutomationProviderRequestedEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self)
                .PreviousSiblingAutomationProviderRequested)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self)
                    .RemovePreviousSiblingAutomationProviderRequested,
            ))
        }
    }
}
impl windows_core::RuntimeName for IContentSiteAutomation {
    const NAME: &'static str = "Microsoft.UI.Content.IContentSiteAutomation";
}
pub trait IContentSiteAutomation_Impl: windows_core::IUnknownImpl {
    fn AutomationOption(&self) -> windows_core::Result<ContentAutomationOptions>;
    fn SetAutomationOption(&self, value: ContentAutomationOptions) -> windows_core::Result<()>;
    fn AutomationProvider(&self) -> windows_core::Result<windows_core::IInspectable>;
    fn FragmentRootAutomationProviderRequested(
        &self,
        handler: windows_core::Ref<
            super::super::super::Windows::Foundation::TypedEventHandler<
                IContentSiteAutomation,
                ContentSiteAutomationProviderRequestedEventArgs,
            >,
        >,
    ) -> windows_core::Result<i64>;
    fn RemoveFragmentRootAutomationProviderRequested(&self, token: i64)
    -> windows_core::Result<()>;
    fn NextSiblingAutomationProviderRequested(
        &self,
        handler: windows_core::Ref<
            super::super::super::Windows::Foundation::TypedEventHandler<
                IContentSiteAutomation,
                ContentSiteAutomationProviderRequestedEventArgs,
            >,
        >,
    ) -> windows_core::Result<i64>;
    fn RemoveNextSiblingAutomationProviderRequested(&self, token: i64) -> windows_core::Result<()>;
    fn ParentAutomationProviderRequested(
        &self,
        handler: windows_core::Ref<
            super::super::super::Windows::Foundation::TypedEventHandler<
                IContentSiteAutomation,
                ContentSiteAutomationProviderRequestedEventArgs,
            >,
        >,
    ) -> windows_core::Result<i64>;
    fn RemoveParentAutomationProviderRequested(&self, token: i64) -> windows_core::Result<()>;
    fn PreviousSiblingAutomationProviderRequested(
        &self,
        handler: windows_core::Ref<
            super::super::super::Windows::Foundation::TypedEventHandler<
                IContentSiteAutomation,
                ContentSiteAutomationProviderRequestedEventArgs,
            >,
        >,
    ) -> windows_core::Result<i64>;
    fn RemovePreviousSiblingAutomationProviderRequested(
        &self,
        token: i64,
    ) -> windows_core::Result<()>;
}
impl IContentSiteAutomation_Vtbl {
    pub const fn new<Identity: IContentSiteAutomation_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn AutomationOption<
            Identity: IContentSiteAutomation_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            result__: *mut ContentAutomationOptions,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IContentSiteAutomation_Impl::AutomationOption(this) {
                    Ok(ok__) => {
                        result__.write(ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn SetAutomationOption<
            Identity: IContentSiteAutomation_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            value: ContentAutomationOptions,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                IContentSiteAutomation_Impl::SetAutomationOption(this, value).into()
            }
        }
        unsafe extern "system" fn AutomationProvider<
            Identity: IContentSiteAutomation_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IContentSiteAutomation_Impl::AutomationProvider(this) {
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
        unsafe extern "system" fn FragmentRootAutomationProviderRequested<
            Identity: IContentSiteAutomation_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            handler: *mut core::ffi::c_void,
            result__: *mut i64,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IContentSiteAutomation_Impl::FragmentRootAutomationProviderRequested(
                    this,
                    core::mem::transmute_copy(&handler),
                ) {
                    Ok(ok__) => {
                        result__.write(ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn RemoveFragmentRootAutomationProviderRequested<
            Identity: IContentSiteAutomation_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            token: i64,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                IContentSiteAutomation_Impl::RemoveFragmentRootAutomationProviderRequested(
                    this, token,
                )
                .into()
            }
        }
        unsafe extern "system" fn NextSiblingAutomationProviderRequested<
            Identity: IContentSiteAutomation_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            handler: *mut core::ffi::c_void,
            result__: *mut i64,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IContentSiteAutomation_Impl::NextSiblingAutomationProviderRequested(
                    this,
                    core::mem::transmute_copy(&handler),
                ) {
                    Ok(ok__) => {
                        result__.write(ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn RemoveNextSiblingAutomationProviderRequested<
            Identity: IContentSiteAutomation_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            token: i64,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                IContentSiteAutomation_Impl::RemoveNextSiblingAutomationProviderRequested(
                    this, token,
                )
                .into()
            }
        }
        unsafe extern "system" fn ParentAutomationProviderRequested<
            Identity: IContentSiteAutomation_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            handler: *mut core::ffi::c_void,
            result__: *mut i64,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IContentSiteAutomation_Impl::ParentAutomationProviderRequested(
                    this,
                    core::mem::transmute_copy(&handler),
                ) {
                    Ok(ok__) => {
                        result__.write(ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn RemoveParentAutomationProviderRequested<
            Identity: IContentSiteAutomation_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            token: i64,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                IContentSiteAutomation_Impl::RemoveParentAutomationProviderRequested(this, token)
                    .into()
            }
        }
        unsafe extern "system" fn PreviousSiblingAutomationProviderRequested<
            Identity: IContentSiteAutomation_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            handler: *mut core::ffi::c_void,
            result__: *mut i64,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IContentSiteAutomation_Impl::PreviousSiblingAutomationProviderRequested(
                    this,
                    core::mem::transmute_copy(&handler),
                ) {
                    Ok(ok__) => {
                        result__.write(ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn RemovePreviousSiblingAutomationProviderRequested<
            Identity: IContentSiteAutomation_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            token: i64,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                IContentSiteAutomation_Impl::RemovePreviousSiblingAutomationProviderRequested(
                    this, token,
                )
                .into()
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            AutomationOption: AutomationOption::<Identity, OFFSET>,
            SetAutomationOption: SetAutomationOption::<Identity, OFFSET>,
            AutomationProvider: AutomationProvider::<Identity, OFFSET>,
            FragmentRootAutomationProviderRequested: FragmentRootAutomationProviderRequested::<
                Identity,
                OFFSET,
            >,
            RemoveFragmentRootAutomationProviderRequested:
                RemoveFragmentRootAutomationProviderRequested::<Identity, OFFSET>,
            NextSiblingAutomationProviderRequested: NextSiblingAutomationProviderRequested::<
                Identity,
                OFFSET,
            >,
            RemoveNextSiblingAutomationProviderRequested:
                RemoveNextSiblingAutomationProviderRequested::<Identity, OFFSET>,
            ParentAutomationProviderRequested: ParentAutomationProviderRequested::<Identity, OFFSET>,
            RemoveParentAutomationProviderRequested: RemoveParentAutomationProviderRequested::<
                Identity,
                OFFSET,
            >,
            PreviousSiblingAutomationProviderRequested: PreviousSiblingAutomationProviderRequested::<
                Identity,
                OFFSET,
            >,
            RemovePreviousSiblingAutomationProviderRequested:
                RemovePreviousSiblingAutomationProviderRequested::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IContentSiteAutomation as windows_core::Interface>::IID
    }
}
#[repr(C)]
#[doc(hidden)]
pub struct IContentSiteAutomation_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub AutomationOption: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut ContentAutomationOptions,
    ) -> windows_core::HRESULT,
    pub SetAutomationOption: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        ContentAutomationOptions,
    ) -> windows_core::HRESULT,
    pub AutomationProvider: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub FragmentRootAutomationProviderRequested: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    )
        -> windows_core::HRESULT,
    pub RemoveFragmentRootAutomationProviderRequested:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub NextSiblingAutomationProviderRequested: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    )
        -> windows_core::HRESULT,
    pub RemoveNextSiblingAutomationProviderRequested:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub ParentAutomationProviderRequested: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveParentAutomationProviderRequested:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub PreviousSiblingAutomationProviderRequested:
        unsafe extern "system" fn(
            *mut core::ffi::c_void,
            *mut core::ffi::c_void,
            *mut i64,
        ) -> windows_core::HRESULT,
    pub RemovePreviousSiblingAutomationProviderRequested:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IContentSiteAutomationProviderRequestedEventArgs,
    IContentSiteAutomationProviderRequestedEventArgs_Vtbl,
    0x73a093b9_55d4_5598_b70e_6250b732f821,
    b"Microsoft.UI.Content.IContentSiteAutomationProviderRequestedEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct IContentSiteAutomationProviderRequestedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub AutomationProvider: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetAutomationProvider: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Handled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetHandled:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IContentSiteBridge,
    IContentSiteBridge_Vtbl,
    0xfaaab99e_a42b_549c_92df_3b6d6e1e368b,
    b"Microsoft.UI.Content.IContentSiteBridge"
);
windows_core::imp::interface_hierarchy!(
    IContentSiteBridge,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(
    IContentSiteBridge,
    super::super::super::Windows::Foundation::IClosable
);
impl IContentSiteBridge {
    #[cfg(feature = "UI_Dispatching")]
    pub fn DispatcherQueue(&self) -> windows_core::Result<super::Dispatching::DispatcherQueue> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DispatcherQueue)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn LayoutDirectionOverride(&self) -> windows_core::Result<ContentLayoutDirection> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).LayoutDirectionOverride)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
            .and_then(|r__: windows_reference::IReference<ContentLayoutDirection>| r__.Value())
        }
    }
    pub fn SetLayoutDirectionOverride(
        &self,
        value: Option<ContentLayoutDirection>,
    ) -> windows_core::Result<()> {
        let value__ =
            value.map(<windows_reference::IReference<ContentLayoutDirection> as From<_>>::from);
        unsafe {
            (windows_core::Interface::vtable(self).SetLayoutDirectionOverride)(
                windows_core::Interface::as_raw(self),
                windows_core::Param::param(value__.as_ref()).abi(),
            )
            .ok()
        }
    }
    pub fn OverrideScale(&self) -> windows_core::Result<f32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).OverrideScale)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetOverrideScale(&self, value: f32) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetOverrideScale)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn Close(&self) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<
            super::super::super::Windows::Foundation::IClosable,
        >(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).Close)(windows_core::Interface::as_raw(this))
                .ok()
        }
    }
}
#[cfg(feature = "UI_Dispatching")]
impl windows_core::RuntimeName for IContentSiteBridge {
    const NAME: &'static str = "Microsoft.UI.Content.IContentSiteBridge";
}
#[cfg(feature = "UI_Dispatching")]
pub trait IContentSiteBridge_Impl:
    super::super::super::Windows::Foundation::IClosable_Impl
{
    fn DispatcherQueue(&self) -> windows_core::Result<super::Dispatching::DispatcherQueue>;
    fn LayoutDirectionOverride(
        &self,
    ) -> windows_core::Result<windows_reference::IReference<ContentLayoutDirection>>;
    fn SetLayoutDirectionOverride(
        &self,
        value: windows_core::Ref<windows_reference::IReference<ContentLayoutDirection>>,
    ) -> windows_core::Result<()>;
    fn OverrideScale(&self) -> windows_core::Result<f32>;
    fn SetOverrideScale(&self, value: f32) -> windows_core::Result<()>;
}
#[cfg(feature = "UI_Dispatching")]
impl IContentSiteBridge_Vtbl {
    pub const fn new<Identity: IContentSiteBridge_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn DispatcherQueue<
            Identity: IContentSiteBridge_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IContentSiteBridge_Impl::DispatcherQueue(this) {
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
        unsafe extern "system" fn LayoutDirectionOverride<
            Identity: IContentSiteBridge_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IContentSiteBridge_Impl::LayoutDirectionOverride(this) {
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
        unsafe extern "system" fn SetLayoutDirectionOverride<
            Identity: IContentSiteBridge_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            value: *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                IContentSiteBridge_Impl::SetLayoutDirectionOverride(
                    this,
                    core::mem::transmute_copy(&value),
                )
                .into()
            }
        }
        unsafe extern "system" fn OverrideScale<
            Identity: IContentSiteBridge_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            result__: *mut f32,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IContentSiteBridge_Impl::OverrideScale(this) {
                    Ok(ok__) => {
                        result__.write(ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn SetOverrideScale<
            Identity: IContentSiteBridge_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            value: f32,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                IContentSiteBridge_Impl::SetOverrideScale(this, value).into()
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            DispatcherQueue: DispatcherQueue::<Identity, OFFSET>,
            LayoutDirectionOverride: LayoutDirectionOverride::<Identity, OFFSET>,
            SetLayoutDirectionOverride: SetLayoutDirectionOverride::<Identity, OFFSET>,
            OverrideScale: OverrideScale::<Identity, OFFSET>,
            SetOverrideScale: SetOverrideScale::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IContentSiteBridge as windows_core::Interface>::IID
    }
}
#[repr(C)]
#[doc(hidden)]
pub struct IContentSiteBridge_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    #[cfg(feature = "UI_Dispatching")]
    pub DispatcherQueue: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI_Dispatching"))]
    DispatcherQueue: usize,
    pub LayoutDirectionOverride: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetLayoutDirectionOverride: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub OverrideScale:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut f32) -> windows_core::HRESULT,
    pub SetOverrideScale:
        unsafe extern "system" fn(*mut core::ffi::c_void, f32) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IContentSiteEnvironment,
    IContentSiteEnvironment_Vtbl,
    0x685d085d_be53_55d1_aec4_ba2273d5468b,
    b"Microsoft.UI.Content.IContentSiteEnvironment"
);
#[repr(C)]
#[doc(hidden)]
pub struct IContentSiteEnvironment_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub AppWindowId: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::WindowId,
    ) -> windows_core::HRESULT,
    pub SetAppWindowId:
        unsafe extern "system" fn(*mut core::ffi::c_void, super::WindowId) -> windows_core::HRESULT,
    pub DisplayId: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::DisplayId,
    ) -> windows_core::HRESULT,
    pub SetDisplayId: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        super::DisplayId,
    ) -> windows_core::HRESULT,
    pub View: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub NotifySettingChanged: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IContentSiteEnvironment2,
    IContentSiteEnvironment2_Vtbl,
    0x381ae3cd_c780_5a69_ba6a_0ead8560a31f,
    b"Microsoft.UI.Content.IContentSiteEnvironment2"
);
#[repr(C)]
#[doc(hidden)]
pub struct IContentSiteEnvironment2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub DisplayScale:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut f32) -> windows_core::HRESULT,
    pub SetDisplayScale:
        unsafe extern "system" fn(*mut core::ffi::c_void, f32) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IContentSiteEnvironmentFactory,
    IContentSiteEnvironmentFactory_Vtbl,
    0x0befa998_cb15_5f16_a4a5_c0ed1674e186,
    b"Microsoft.UI.Content.IContentSiteEnvironmentFactory"
);
#[repr(C)]
#[doc(hidden)]
pub struct IContentSiteEnvironmentFactory_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IContentSiteEnvironmentView,
    IContentSiteEnvironmentView_Vtbl,
    0x5b6fe420_0bb3_54dd_8589_786cf02e38f1,
    b"Microsoft.UI.Content.IContentSiteEnvironmentView"
);
#[repr(C)]
#[doc(hidden)]
pub struct IContentSiteEnvironmentView_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub AppWindowId: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::WindowId,
    ) -> windows_core::HRESULT,
    pub DisplayId: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::DisplayId,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IContentSiteEnvironmentView2,
    IContentSiteEnvironmentView2_Vtbl,
    0x0b43c89a_9196_5a64_a078_eb150acae527,
    b"Microsoft.UI.Content.IContentSiteEnvironmentView2"
);
#[repr(C)]
#[doc(hidden)]
pub struct IContentSiteEnvironmentView2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub DisplayScale:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut f32) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IContentSiteEnvironmentViewFactory,
    IContentSiteEnvironmentViewFactory_Vtbl,
    0xc901edf2_f184_5a64_8d58_8cf8efa8b678,
    b"Microsoft.UI.Content.IContentSiteEnvironmentViewFactory"
);
#[repr(C)]
#[doc(hidden)]
pub struct IContentSiteEnvironmentViewFactory_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IContentSiteFactory,
    IContentSiteFactory_Vtbl,
    0x72fb98d5_b28a_57f1_91fa_24c014a342c1,
    b"Microsoft.UI.Content.IContentSiteFactory"
);
#[repr(C)]
#[doc(hidden)]
pub struct IContentSiteFactory_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IContentSiteInput,
    IContentSiteInput_Vtbl,
    0x0ead8189_10d3_550d_b747_8847bd7c9d21,
    b"Microsoft.UI.Content.IContentSiteInput"
);
windows_core::imp::interface_hierarchy!(
    IContentSiteInput,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl IContentSiteInput {
    pub fn ProcessesKeyboardInput(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ProcessesKeyboardInput)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetProcessesKeyboardInput(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetProcessesKeyboardInput)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn ProcessesPointerInput(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ProcessesPointerInput)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetProcessesPointerInput(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetProcessesPointerInput)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
}
impl windows_core::RuntimeName for IContentSiteInput {
    const NAME: &'static str = "Microsoft.UI.Content.IContentSiteInput";
}
pub trait IContentSiteInput_Impl: windows_core::IUnknownImpl {
    fn ProcessesKeyboardInput(&self) -> windows_core::Result<bool>;
    fn SetProcessesKeyboardInput(&self, value: bool) -> windows_core::Result<()>;
    fn ProcessesPointerInput(&self) -> windows_core::Result<bool>;
    fn SetProcessesPointerInput(&self, value: bool) -> windows_core::Result<()>;
}
impl IContentSiteInput_Vtbl {
    pub const fn new<Identity: IContentSiteInput_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn ProcessesKeyboardInput<
            Identity: IContentSiteInput_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            result__: *mut bool,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IContentSiteInput_Impl::ProcessesKeyboardInput(this) {
                    Ok(ok__) => {
                        result__.write(ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn SetProcessesKeyboardInput<
            Identity: IContentSiteInput_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            value: bool,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                IContentSiteInput_Impl::SetProcessesKeyboardInput(this, value).into()
            }
        }
        unsafe extern "system" fn ProcessesPointerInput<
            Identity: IContentSiteInput_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            result__: *mut bool,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IContentSiteInput_Impl::ProcessesPointerInput(this) {
                    Ok(ok__) => {
                        result__.write(ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn SetProcessesPointerInput<
            Identity: IContentSiteInput_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            value: bool,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                IContentSiteInput_Impl::SetProcessesPointerInput(this, value).into()
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            ProcessesKeyboardInput: ProcessesKeyboardInput::<Identity, OFFSET>,
            SetProcessesKeyboardInput: SetProcessesKeyboardInput::<Identity, OFFSET>,
            ProcessesPointerInput: ProcessesPointerInput::<Identity, OFFSET>,
            SetProcessesPointerInput: SetProcessesPointerInput::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IContentSiteInput as windows_core::Interface>::IID
    }
}
#[repr(C)]
#[doc(hidden)]
pub struct IContentSiteInput_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub ProcessesKeyboardInput:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetProcessesKeyboardInput:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub ProcessesPointerInput:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetProcessesPointerInput:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IContentSiteLink,
    IContentSiteLink_Vtbl,
    0xd9247341_f5d0_5084_af66_f5df5f314fc0,
    b"Microsoft.UI.Content.IContentSiteLink"
);
windows_core::imp::interface_hierarchy!(
    IContentSiteLink,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl IContentSiteLink {
    #[cfg(feature = "UI_Composition")]
    pub fn Parent(&self) -> windows_core::Result<ContentIsland> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Parent)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[cfg(feature = "UI_Composition")]
impl windows_core::RuntimeName for IContentSiteLink {
    const NAME: &'static str = "Microsoft.UI.Content.IContentSiteLink";
}
#[cfg(feature = "UI_Composition")]
pub trait IContentSiteLink_Impl: windows_core::IUnknownImpl {
    fn Parent(&self) -> windows_core::Result<ContentIsland>;
}
#[cfg(feature = "UI_Composition")]
impl IContentSiteLink_Vtbl {
    pub const fn new<Identity: IContentSiteLink_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn Parent<Identity: IContentSiteLink_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IContentSiteLink_Impl::Parent(this) {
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
            Parent: Parent::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IContentSiteLink as windows_core::Interface>::IID
    }
}
#[repr(C)]
#[doc(hidden)]
pub struct IContentSiteLink_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    #[cfg(feature = "UI_Composition")]
    pub Parent: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI_Composition"))]
    Parent: usize,
}
windows_core::imp::define_winrt_interface!(
    IContentSiteRequestedStateChangedEventArgs,
    IContentSiteRequestedStateChangedEventArgs_Vtbl,
    0x1b55fd1d_7292_562b_b4a1_d4de7972e684,
    b"Microsoft.UI.Content.IContentSiteRequestedStateChangedEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct IContentSiteRequestedStateChangedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub DidRequestedSizeChange:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IContentSiteView,
    IContentSiteView_Vtbl,
    0x2d5d8dd5_358e_5b05_993b_b2666d1786b3,
    b"Microsoft.UI.Content.IContentSiteView"
);
#[repr(C)]
#[doc(hidden)]
pub struct IContentSiteView_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub ActualSize: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut windows_numerics::Vector2,
    ) -> windows_core::HRESULT,
    #[cfg(feature = "Graphics")]
    pub ClientSize: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::super::Windows::Graphics::SizeInt32,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Graphics"))]
    ClientSize: usize,
    pub CoordinateConverter: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(feature = "UI_Dispatching")]
    pub DispatcherQueue: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI_Dispatching"))]
    DispatcherQueue: usize,
    pub EnvironmentView: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub IsConnected:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub IsSiteEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub IsSiteVisible:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub LayoutDirection: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut ContentLayoutDirection,
    ) -> windows_core::HRESULT,
    pub OverrideScale:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut f32) -> windows_core::HRESULT,
    pub ParentScale:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut f32) -> windows_core::HRESULT,
    pub RasterizationScale:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut f32) -> windows_core::HRESULT,
    pub RequestedSize: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut windows_numerics::Vector2,
    ) -> windows_core::HRESULT,
    pub ShouldApplyRasterizationScale:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IContentSiteView2,
    IContentSiteView2_Vtbl,
    0x628adce3_820f_57de_bdc8_3720ff73014b,
    b"Microsoft.UI.Content.IContentSiteView2"
);
#[repr(C)]
#[doc(hidden)]
pub struct IContentSiteView2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub LocalToClientTransformMatrix: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut windows_numerics::Matrix4x4,
    ) -> windows_core::HRESULT,
    pub LocalToParentTransformMatrix: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut windows_numerics::Matrix4x4,
    ) -> windows_core::HRESULT,
    pub ProcessesKeyboardInput:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub ProcessesPointerInput:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IContentSiteViewAutomation,
    IContentSiteViewAutomation_Vtbl,
    0xf9d1d5ff_9669_5553_a875_aee03e11edd8,
    b"Microsoft.UI.Content.IContentSiteViewAutomation"
);
#[repr(C)]
#[doc(hidden)]
pub struct IContentSiteViewAutomation_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub AutomationOption: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut ContentAutomationOptions,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IContentSiteViewFactory,
    IContentSiteViewFactory_Vtbl,
    0x9efd72f0_63ef_5b6a_a50c_5685bd8100f1,
    b"Microsoft.UI.Content.IContentSiteViewFactory"
);
#[repr(C)]
#[doc(hidden)]
pub struct IContentSiteViewFactory_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IDesktopAttachedSiteBridge,
    IDesktopAttachedSiteBridge_Vtbl,
    0xc8ad3758_c8d3_5ea5_a274_ce12d9cf6845,
    b"Microsoft.UI.Content.IDesktopAttachedSiteBridge"
);
#[repr(C)]
#[doc(hidden)]
pub struct IDesktopAttachedSiteBridge_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub SiteView: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub WindowId: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::WindowId,
    ) -> windows_core::HRESULT,
    #[cfg(feature = "UI_Composition")]
    pub Connect: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI_Composition"))]
    Connect: usize,
}
windows_core::imp::define_winrt_interface!(
    IDesktopAttachedSiteBridgeStatics,
    IDesktopAttachedSiteBridgeStatics_Vtbl,
    0x41f6930f_310e_5680_812c_6dac16dfff44,
    b"Microsoft.UI.Content.IDesktopAttachedSiteBridgeStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct IDesktopAttachedSiteBridgeStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    #[cfg(feature = "UI_Dispatching")]
    pub CreateFromWindowId: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        super::WindowId,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI_Dispatching"))]
    CreateFromWindowId: usize,
}
windows_core::imp::define_winrt_interface!(
    IDesktopChildSiteBridge,
    IDesktopChildSiteBridge_Vtbl,
    0xb2f2ff7b_1825_51b0_b80b_7599889c569f,
    b"Microsoft.UI.Content.IDesktopChildSiteBridge"
);
#[repr(C)]
#[doc(hidden)]
pub struct IDesktopChildSiteBridge_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub ResizePolicy: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut ContentSizePolicy,
    ) -> windows_core::HRESULT,
    pub SetResizePolicy: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        ContentSizePolicy,
    ) -> windows_core::HRESULT,
    pub SiteView: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IDesktopChildSiteBridgeStatics,
    IDesktopChildSiteBridgeStatics_Vtbl,
    0xab6b82de_6a47_5de3_a860_613c8db679ab,
    b"Microsoft.UI.Content.IDesktopChildSiteBridgeStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct IDesktopChildSiteBridgeStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    #[cfg(feature = "UI_Composition")]
    pub Create: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        super::WindowId,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI_Composition"))]
    Create: usize,
}
windows_core::imp::define_winrt_interface!(
    IDesktopChildSiteBridgeStatics2,
    IDesktopChildSiteBridgeStatics2_Vtbl,
    0xaae99407_e378_5c53_9aff_5a3b53e194a8,
    b"Microsoft.UI.Content.IDesktopChildSiteBridgeStatics2"
);
#[repr(C)]
#[doc(hidden)]
pub struct IDesktopChildSiteBridgeStatics2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    #[cfg(feature = "UI_Dispatching")]
    pub CreateWithDispatcherQueue: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        super::WindowId,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI_Dispatching"))]
    CreateWithDispatcherQueue: usize,
}
windows_core::imp::define_winrt_interface!(
    IDesktopPopupSiteBridge,
    IDesktopPopupSiteBridge_Vtbl,
    0x84eaab23_f716_5ad8_ac00_3d77c01d42cc,
    b"Microsoft.UI.Content.IDesktopPopupSiteBridge"
);
#[repr(C)]
#[doc(hidden)]
pub struct IDesktopPopupSiteBridge_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub IsEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub IsVisible:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SiteView: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub WindowId: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::WindowId,
    ) -> windows_core::HRESULT,
    #[cfg(feature = "UI_Composition")]
    pub Connect: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI_Composition"))]
    Connect: usize,
    pub Disable: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    pub Enable: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    pub Hide: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    #[cfg(feature = "Graphics")]
    pub MoveAndResize: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        super::super::super::Windows::Graphics::RectInt32,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Graphics"))]
    MoveAndResize: usize,
    pub MoveInZOrderAtBottom:
        unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    pub MoveInZOrderAtTop:
        unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    pub MoveInZOrderBelow:
        unsafe extern "system" fn(*mut core::ffi::c_void, super::WindowId) -> windows_core::HRESULT,
    pub Show: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IDesktopPopupSiteBridgeStatics,
    IDesktopPopupSiteBridgeStatics_Vtbl,
    0x4ea2b77b_3177_5e5b_8d0d_a76e15c6d080,
    b"Microsoft.UI.Content.IDesktopPopupSiteBridgeStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct IDesktopPopupSiteBridgeStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    #[cfg(feature = "UI_Composition")]
    pub Create: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI_Composition"))]
    Create: usize,
}
windows_core::imp::define_winrt_interface!(
    IDesktopSiteBridge,
    IDesktopSiteBridge_Vtbl,
    0xf0ae8750_905c_50a2_8a12_4545c6245bb4,
    b"Microsoft.UI.Content.IDesktopSiteBridge"
);
#[repr(C)]
#[doc(hidden)]
pub struct IDesktopSiteBridge_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub IsEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub IsVisible:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub WindowId: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::WindowId,
    ) -> windows_core::HRESULT,
    #[cfg(feature = "UI_Composition")]
    pub Connect: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI_Composition"))]
    Connect: usize,
    pub Disable: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    pub Enable: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    pub Hide: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    #[cfg(feature = "Graphics")]
    pub MoveAndResize: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        super::super::super::Windows::Graphics::RectInt32,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Graphics"))]
    MoveAndResize: usize,
    pub MoveInZOrderAtBottom:
        unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    pub MoveInZOrderAtTop:
        unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    pub MoveInZOrderBelow:
        unsafe extern "system" fn(*mut core::ffi::c_void, super::WindowId) -> windows_core::HRESULT,
    pub Show: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IDesktopSiteBridgeFactory,
    IDesktopSiteBridgeFactory_Vtbl,
    0xd94ee1ff_3af1_54d0_9311_652b29c57c5b,
    b"Microsoft.UI.Content.IDesktopSiteBridgeFactory"
);
#[repr(C)]
#[doc(hidden)]
pub struct IDesktopSiteBridgeFactory_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IDesktopSiteBridgeStatics,
    IDesktopSiteBridgeStatics_Vtbl,
    0xe0b38daf_9cd4_50c5_83ee_c76e3cf34eba,
    b"Microsoft.UI.Content.IDesktopSiteBridgeStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct IDesktopSiteBridgeStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub IsSupported:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
}
