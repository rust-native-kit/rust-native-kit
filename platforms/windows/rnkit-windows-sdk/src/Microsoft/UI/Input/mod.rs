#[cfg(feature = "UI_Input_DragDrop")]
pub mod DragDrop;
#[cfg(feature = "UI_Input_Interop")]
pub mod Interop;
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CharacterReceivedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CharacterReceivedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CharacterReceivedEventArgs {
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
    pub fn KeyCode(&self) -> windows_core::Result<u32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).KeyCode)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn KeyStatus(&self) -> windows_core::Result<PhysicalKeyStatus> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).KeyStatus)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
impl windows_core::RuntimeType for CharacterReceivedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICharacterReceivedEventArgs>();
}
unsafe impl windows_core::Interface for CharacterReceivedEventArgs {
    type Vtable = <ICharacterReceivedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ICharacterReceivedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CharacterReceivedEventArgs {
    const NAME: &'static str = "Microsoft.UI.Input.CharacterReceivedEventArgs";
}
unsafe impl Send for CharacterReceivedEventArgs {}
unsafe impl Sync for CharacterReceivedEventArgs {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContextMenuKeyEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    ContextMenuKeyEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl ContextMenuKeyEventArgs {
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
impl windows_core::RuntimeType for ContextMenuKeyEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IContextMenuKeyEventArgs>();
}
unsafe impl windows_core::Interface for ContextMenuKeyEventArgs {
    type Vtable = <IContextMenuKeyEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IContextMenuKeyEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for ContextMenuKeyEventArgs {
    const NAME: &'static str = "Microsoft.UI.Input.ContextMenuKeyEventArgs";
}
unsafe impl Send for ContextMenuKeyEventArgs {}
unsafe impl Sync for ContextMenuKeyEventArgs {}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CrossSlideThresholds {
    pub SelectionStart: f32,
    pub SpeedBumpStart: f32,
    pub SpeedBumpEnd: f32,
    pub RearrangeStart: f32,
}
impl windows_core::imp::TypeKind for CrossSlideThresholds {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CrossSlideThresholds {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"struct(Microsoft.UI.Input.CrossSlideThresholds;f4;f4;f4;f4)",
    );
    const NAME: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"Microsoft.UI.Input.CrossSlideThresholds");
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CrossSlidingEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CrossSlidingEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CrossSlidingEventArgs {
    pub fn CrossSlidingState(&self) -> windows_core::Result<CrossSlidingState> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CrossSlidingState)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn PointerDeviceType(&self) -> windows_core::Result<PointerDeviceType> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PointerDeviceType)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Position(
        &self,
    ) -> windows_core::Result<super::super::super::Windows::Foundation::Point> {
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
impl windows_core::RuntimeType for CrossSlidingEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICrossSlidingEventArgs>();
}
unsafe impl windows_core::Interface for CrossSlidingEventArgs {
    type Vtable = <ICrossSlidingEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ICrossSlidingEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CrossSlidingEventArgs {
    const NAME: &'static str = "Microsoft.UI.Input.CrossSlidingEventArgs";
}
unsafe impl Send for CrossSlidingEventArgs {}
unsafe impl Sync for CrossSlidingEventArgs {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CrossSlidingState(pub i32);
impl CrossSlidingState {
    pub const Started: Self = Self(0);
    pub const Dragging: Self = Self(1);
    pub const Selecting: Self = Self(2);
    pub const SelectSpeedBumping: Self = Self(3);
    pub const SpeedBumping: Self = Self(4);
    pub const Rearranging: Self = Self(5);
    pub const Completed: Self = Self(6);
}
impl windows_core::imp::TypeKind for CrossSlidingState {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CrossSlidingState {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.UI.Input.CrossSlidingState;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"Microsoft.UI.Input.CrossSlidingState");
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DraggingEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    DraggingEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl DraggingEventArgs {
    pub fn DraggingState(&self) -> windows_core::Result<DraggingState> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DraggingState)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn PointerDeviceType(&self) -> windows_core::Result<PointerDeviceType> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PointerDeviceType)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Position(
        &self,
    ) -> windows_core::Result<super::super::super::Windows::Foundation::Point> {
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
impl windows_core::RuntimeType for DraggingEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IDraggingEventArgs>();
}
unsafe impl windows_core::Interface for DraggingEventArgs {
    type Vtable = <IDraggingEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IDraggingEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for DraggingEventArgs {
    const NAME: &'static str = "Microsoft.UI.Input.DraggingEventArgs";
}
unsafe impl Send for DraggingEventArgs {}
unsafe impl Sync for DraggingEventArgs {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct DraggingState(pub i32);
impl DraggingState {
    pub const Started: Self = Self(0);
    pub const Continuing: Self = Self(1);
    pub const Completed: Self = Self(2);
}
impl windows_core::imp::TypeKind for DraggingState {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for DraggingState {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"enum(Microsoft.UI.Input.DraggingState;i4)");
    const NAME: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"Microsoft.UI.Input.DraggingState");
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EnteredMoveSizeEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    EnteredMoveSizeEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl EnteredMoveSizeEventArgs {
    #[cfg(feature = "Graphics")]
    pub fn PointerScreenPoint(
        &self,
    ) -> windows_core::Result<super::super::super::Windows::Graphics::PointInt32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PointerScreenPoint)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn MoveSizeOperation(&self) -> windows_core::Result<MoveSizeOperation> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).MoveSizeOperation)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
impl windows_core::RuntimeType for EnteredMoveSizeEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IEnteredMoveSizeEventArgs>();
}
unsafe impl windows_core::Interface for EnteredMoveSizeEventArgs {
    type Vtable = <IEnteredMoveSizeEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IEnteredMoveSizeEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for EnteredMoveSizeEventArgs {
    const NAME: &'static str = "Microsoft.UI.Input.EnteredMoveSizeEventArgs";
}
unsafe impl Send for EnteredMoveSizeEventArgs {}
unsafe impl Sync for EnteredMoveSizeEventArgs {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EnteringMoveSizeEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    EnteringMoveSizeEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl EnteringMoveSizeEventArgs {
    #[cfg(feature = "Graphics")]
    pub fn PointerScreenPoint(
        &self,
    ) -> windows_core::Result<super::super::super::Windows::Graphics::PointInt32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PointerScreenPoint)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn MoveSizeOperation(&self) -> windows_core::Result<MoveSizeOperation> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).MoveSizeOperation)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn MoveSizeWindowId(&self) -> windows_core::Result<super::WindowId> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).MoveSizeWindowId)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetMoveSizeWindowId(&self, value: super::WindowId) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetMoveSizeWindowId)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
}
impl windows_core::RuntimeType for EnteringMoveSizeEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IEnteringMoveSizeEventArgs>();
}
unsafe impl windows_core::Interface for EnteringMoveSizeEventArgs {
    type Vtable = <IEnteringMoveSizeEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IEnteringMoveSizeEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for EnteringMoveSizeEventArgs {
    const NAME: &'static str = "Microsoft.UI.Input.EnteringMoveSizeEventArgs";
}
unsafe impl Send for EnteringMoveSizeEventArgs {}
unsafe impl Sync for EnteringMoveSizeEventArgs {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExitedMoveSizeEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    ExitedMoveSizeEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl ExitedMoveSizeEventArgs {
    #[cfg(feature = "Graphics")]
    pub fn PointerScreenPoint(
        &self,
    ) -> windows_core::Result<super::super::super::Windows::Graphics::PointInt32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PointerScreenPoint)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn MoveSizeOperation(&self) -> windows_core::Result<MoveSizeOperation> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).MoveSizeOperation)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
impl windows_core::RuntimeType for ExitedMoveSizeEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IExitedMoveSizeEventArgs>();
}
unsafe impl windows_core::Interface for ExitedMoveSizeEventArgs {
    type Vtable = <IExitedMoveSizeEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IExitedMoveSizeEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for ExitedMoveSizeEventArgs {
    const NAME: &'static str = "Microsoft.UI.Input.ExitedMoveSizeEventArgs";
}
unsafe impl Send for ExitedMoveSizeEventArgs {}
unsafe impl Sync for ExitedMoveSizeEventArgs {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FocusChangedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    FocusChangedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl FocusChangedEventArgs {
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
impl windows_core::RuntimeType for FocusChangedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IFocusChangedEventArgs>();
}
unsafe impl windows_core::Interface for FocusChangedEventArgs {
    type Vtable = <IFocusChangedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IFocusChangedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for FocusChangedEventArgs {
    const NAME: &'static str = "Microsoft.UI.Input.FocusChangedEventArgs";
}
unsafe impl Send for FocusChangedEventArgs {}
unsafe impl Sync for FocusChangedEventArgs {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct FocusNavigationReason(pub i32);
impl FocusNavigationReason {
    pub const Programmatic: Self = Self(0);
    pub const Restore: Self = Self(1);
    pub const First: Self = Self(2);
    pub const Last: Self = Self(3);
    pub const Left: Self = Self(4);
    pub const Up: Self = Self(5);
    pub const Right: Self = Self(6);
    pub const Down: Self = Self(7);
}
impl windows_core::imp::TypeKind for FocusNavigationReason {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for FocusNavigationReason {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.UI.Input.FocusNavigationReason;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"Microsoft.UI.Input.FocusNavigationReason");
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FocusNavigationRequest(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    FocusNavigationRequest,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl FocusNavigationRequest {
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
    pub fn HintRect(&self) -> windows_core::Result<super::super::super::Windows::Foundation::Rect> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).HintRect)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
            .and_then(
                |r__: windows_reference::IReference<
                    super::super::super::Windows::Foundation::Rect,
                >| r__.Value(),
            )
        }
    }
    pub fn Reason(&self) -> windows_core::Result<FocusNavigationReason> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Reason)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Create(reason: FocusNavigationReason) -> windows_core::Result<Self> {
        Self::IFocusNavigationRequestStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Create)(
                windows_core::Interface::as_raw(this),
                reason,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub fn CreateWithHintRect(
        reason: FocusNavigationReason,
        hintrect: super::super::super::Windows::Foundation::Rect,
    ) -> windows_core::Result<Self> {
        Self::IFocusNavigationRequestStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateWithHintRect)(
                windows_core::Interface::as_raw(this),
                reason,
                hintrect,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub fn CreateWithHintRectAndId(
        reason: FocusNavigationReason,
        hintrect: super::super::super::Windows::Foundation::Rect,
        correlationid: windows_core::GUID,
    ) -> windows_core::Result<Self> {
        Self::IFocusNavigationRequestStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateWithHintRectAndId)(
                windows_core::Interface::as_raw(this),
                reason,
                hintrect,
                correlationid,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    fn IFocusNavigationRequestStatics<
        R,
        F: FnOnce(&IFocusNavigationRequestStatics) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            FocusNavigationRequest,
            IFocusNavigationRequestStatics,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for FocusNavigationRequest {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IFocusNavigationRequest>();
}
unsafe impl windows_core::Interface for FocusNavigationRequest {
    type Vtable = <IFocusNavigationRequest as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IFocusNavigationRequest as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for FocusNavigationRequest {
    const NAME: &'static str = "Microsoft.UI.Input.FocusNavigationRequest";
}
unsafe impl Send for FocusNavigationRequest {}
unsafe impl Sync for FocusNavigationRequest {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FocusNavigationRequestEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    FocusNavigationRequestEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl FocusNavigationRequestEventArgs {
    pub fn Request(&self) -> windows_core::Result<FocusNavigationRequest> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Request)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Result(&self) -> windows_core::Result<FocusNavigationResult> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Result)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetResult(&self, value: FocusNavigationResult) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetResult)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
}
impl windows_core::RuntimeType for FocusNavigationRequestEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IFocusNavigationRequestEventArgs>();
}
unsafe impl windows_core::Interface for FocusNavigationRequestEventArgs {
    type Vtable = <IFocusNavigationRequestEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <IFocusNavigationRequestEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for FocusNavigationRequestEventArgs {
    const NAME: &'static str = "Microsoft.UI.Input.FocusNavigationRequestEventArgs";
}
unsafe impl Send for FocusNavigationRequestEventArgs {}
unsafe impl Sync for FocusNavigationRequestEventArgs {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct FocusNavigationResult(pub i32);
impl FocusNavigationResult {
    pub const NotMoved: Self = Self(0);
    pub const Moved: Self = Self(1);
    pub const NoFocusableElements: Self = Self(2);
}
impl windows_core::imp::TypeKind for FocusNavigationResult {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for FocusNavigationResult {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.UI.Input.FocusNavigationResult;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"Microsoft.UI.Input.FocusNavigationResult");
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GestureRecognizer(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    GestureRecognizer,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl GestureRecognizer {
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
            GestureRecognizer,
            windows_core::imp::IGenericFactory,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    pub fn AutoProcessInertia(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AutoProcessInertia)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetAutoProcessInertia(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetAutoProcessInertia)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn CrossSlideExact(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CrossSlideExact)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetCrossSlideExact(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetCrossSlideExact)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn CrossSlideHorizontally(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CrossSlideHorizontally)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetCrossSlideHorizontally(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetCrossSlideHorizontally)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn CrossSlideThresholds(&self) -> windows_core::Result<CrossSlideThresholds> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CrossSlideThresholds)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetCrossSlideThresholds(&self, value: CrossSlideThresholds) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetCrossSlideThresholds)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn GestureSettings(&self) -> windows_core::Result<GestureSettings> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GestureSettings)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetGestureSettings(&self, value: GestureSettings) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetGestureSettings)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn IsActive(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsActive)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn IsInertial(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsInertial)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn PivotCenter(
        &self,
    ) -> windows_core::Result<super::super::super::Windows::Foundation::Point> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PivotCenter)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetPivotCenter(
        &self,
        value: super::super::super::Windows::Foundation::Point,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetPivotCenter)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn PivotRadius(&self) -> windows_core::Result<f32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PivotRadius)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetPivotRadius(&self, value: f32) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetPivotRadius)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn InertiaExpansionDeceleration(&self) -> windows_core::Result<f32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).InertiaExpansionDeceleration)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetInertiaExpansionDeceleration(&self, value: f32) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetInertiaExpansionDeceleration)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn InertiaExpansion(&self) -> windows_core::Result<f32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).InertiaExpansion)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetInertiaExpansion(&self, value: f32) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetInertiaExpansion)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn InertiaRotationAngle(&self) -> windows_core::Result<f32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).InertiaRotationAngle)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetInertiaRotationAngle(&self, value: f32) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetInertiaRotationAngle)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn InertiaRotationDeceleration(&self) -> windows_core::Result<f32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).InertiaRotationDeceleration)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetInertiaRotationDeceleration(&self, value: f32) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetInertiaRotationDeceleration)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn InertiaTranslationDeceleration(&self) -> windows_core::Result<f32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).InertiaTranslationDeceleration)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetInertiaTranslationDeceleration(&self, value: f32) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetInertiaTranslationDeceleration)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn InertiaTranslationDisplacement(&self) -> windows_core::Result<f32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).InertiaTranslationDisplacement)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetInertiaTranslationDisplacement(&self, value: f32) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetInertiaTranslationDisplacement)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn ManipulationExact(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ManipulationExact)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetManipulationExact(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetManipulationExact)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn MouseWheelParameters(&self) -> windows_core::Result<MouseWheelParameters> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).MouseWheelParameters)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn ShowGestureFeedback(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ShowGestureFeedback)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetShowGestureFeedback(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetShowGestureFeedback)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn CanBeDoubleTap<P0>(&self, value: P0) -> windows_core::Result<bool>
    where
        P0: windows_core::Param<PointerPoint>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CanBeDoubleTap)(
                windows_core::Interface::as_raw(self),
                value.param().abi(),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn CompleteGesture(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).CompleteGesture)(
                windows_core::Interface::as_raw(self),
            )
            .ok()
        }
    }
    pub fn ProcessDownEvent<P0>(&self, value: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<PointerPoint>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).ProcessDownEvent)(
                windows_core::Interface::as_raw(self),
                value.param().abi(),
            )
            .ok()
        }
    }
    pub fn ProcessMoveEvents<P0>(&self, value: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<windows_collections::IVector<PointerPoint>>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).ProcessMoveEvents)(
                windows_core::Interface::as_raw(self),
                value.param().abi(),
            )
            .ok()
        }
    }
    pub fn ProcessMouseWheelEvent<P0>(
        &self,
        value: P0,
        isshiftkeydown: bool,
        iscontrolkeydown: bool,
    ) -> windows_core::Result<()>
    where
        P0: windows_core::Param<PointerPoint>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).ProcessMouseWheelEvent)(
                windows_core::Interface::as_raw(self),
                value.param().abi(),
                isshiftkeydown,
                iscontrolkeydown,
            )
            .ok()
        }
    }
    pub fn ProcessInertia(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).ProcessInertia)(windows_core::Interface::as_raw(
                self,
            ))
            .ok()
        }
    }
    pub fn ProcessUpEvent<P0>(&self, value: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<PointerPoint>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).ProcessUpEvent)(
                windows_core::Interface::as_raw(self),
                value.param().abi(),
            )
            .ok()
        }
    }
    pub fn Tapped<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<TappedEventArgs>) + Send + Sync + 'static,
    {
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            TappedEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).Tapped)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveTapped,
            ))
        }
    }
    pub fn RightTapped<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<RightTappedEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            RightTappedEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).RightTapped)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveRightTapped,
            ))
        }
    }
    pub fn Holding<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<HoldingEventArgs>) + Send + Sync + 'static,
    {
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            HoldingEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).Holding)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveHolding,
            ))
        }
    }
    pub fn Dragging<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<DraggingEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            DraggingEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).Dragging)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveDragging,
            ))
        }
    }
    pub fn ManipulationStarted<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<ManipulationStartedEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            ManipulationStartedEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).ManipulationStarted)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveManipulationStarted,
            ))
        }
    }
    pub fn ManipulationUpdated<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<ManipulationUpdatedEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            ManipulationUpdatedEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).ManipulationUpdated)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveManipulationUpdated,
            ))
        }
    }
    pub fn ManipulationInertiaStarting<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<ManipulationInertiaStartingEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            ManipulationInertiaStartingEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).ManipulationInertiaStarting)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveManipulationInertiaStarting,
            ))
        }
    }
    pub fn ManipulationCompleted<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<ManipulationCompletedEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            ManipulationCompletedEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).ManipulationCompleted)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveManipulationCompleted,
            ))
        }
    }
    pub fn CrossSliding<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<CrossSlidingEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            CrossSlidingEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).CrossSliding)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveCrossSliding,
            ))
        }
    }
}
impl windows_core::RuntimeType for GestureRecognizer {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IGestureRecognizer>();
}
unsafe impl windows_core::Interface for GestureRecognizer {
    type Vtable = <IGestureRecognizer as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IGestureRecognizer as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for GestureRecognizer {
    const NAME: &'static str = "Microsoft.UI.Input.GestureRecognizer";
}
unsafe impl Send for GestureRecognizer {}
unsafe impl Sync for GestureRecognizer {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct GestureSettings(pub u32);
impl GestureSettings {
    pub const None: Self = Self(0);
    pub const Tap: Self = Self(1);
    pub const DoubleTap: Self = Self(2);
    pub const Hold: Self = Self(4);
    pub const HoldWithMouse: Self = Self(8);
    pub const RightTap: Self = Self(16);
    pub const Drag: Self = Self(32);
    pub const ManipulationTranslateX: Self = Self(64);
    pub const ManipulationTranslateY: Self = Self(128);
    pub const ManipulationTranslateRailsX: Self = Self(256);
    pub const ManipulationTranslateRailsY: Self = Self(512);
    pub const ManipulationRotate: Self = Self(1024);
    pub const ManipulationScale: Self = Self(2048);
    pub const ManipulationTranslateInertia: Self = Self(4096);
    pub const ManipulationRotateInertia: Self = Self(8192);
    pub const ManipulationScaleInertia: Self = Self(16384);
    pub const CrossSlide: Self = Self(32768);
    pub const ManipulationMultipleFingerPanning: Self = Self(65536);
}
impl windows_core::imp::TypeKind for GestureSettings {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for GestureSettings {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"enum(Microsoft.UI.Input.GestureSettings;u4)");
    const NAME: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"Microsoft.UI.Input.GestureSettings");
}
impl GestureSettings {
    pub const fn contains(&self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }
}
impl core::ops::BitOr for GestureSettings {
    type Output = Self;
    fn bitor(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}
impl core::ops::BitAnd for GestureSettings {
    type Output = Self;
    fn bitand(self, other: Self) -> Self {
        Self(self.0 & other.0)
    }
}
impl core::ops::BitOrAssign for GestureSettings {
    fn bitor_assign(&mut self, other: Self) {
        self.0.bitor_assign(other.0);
    }
}
impl core::ops::BitAndAssign for GestureSettings {
    fn bitand_assign(&mut self, other: Self) {
        self.0.bitand_assign(other.0);
    }
}
impl core::ops::Not for GestureSettings {
    type Output = Self;
    fn not(self) -> Self {
        Self(self.0.not())
    }
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HoldingEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    HoldingEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl HoldingEventArgs {
    pub fn HoldingState(&self) -> windows_core::Result<HoldingState> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).HoldingState)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn PointerDeviceType(&self) -> windows_core::Result<PointerDeviceType> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PointerDeviceType)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Position(
        &self,
    ) -> windows_core::Result<super::super::super::Windows::Foundation::Point> {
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
impl windows_core::RuntimeType for HoldingEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IHoldingEventArgs>();
}
unsafe impl windows_core::Interface for HoldingEventArgs {
    type Vtable = <IHoldingEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IHoldingEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for HoldingEventArgs {
    const NAME: &'static str = "Microsoft.UI.Input.HoldingEventArgs";
}
unsafe impl Send for HoldingEventArgs {}
unsafe impl Sync for HoldingEventArgs {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct HoldingState(pub i32);
impl HoldingState {
    pub const Started: Self = Self(0);
    pub const Completed: Self = Self(1);
    pub const Canceled: Self = Self(2);
}
impl windows_core::imp::TypeKind for HoldingState {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for HoldingState {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"enum(Microsoft.UI.Input.HoldingState;i4)");
    const NAME: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"Microsoft.UI.Input.HoldingState");
}
windows_core::imp::define_winrt_interface!(
    ICharacterReceivedEventArgs,
    ICharacterReceivedEventArgs_Vtbl,
    0x36122718_9263_592b_8d87_8f86543ffc95,
    b"Microsoft.UI.Input.ICharacterReceivedEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICharacterReceivedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Handled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetHandled:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub KeyCode:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
    pub KeyStatus: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut PhysicalKeyStatus,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IContextMenuKeyEventArgs,
    IContextMenuKeyEventArgs_Vtbl,
    0xf6025762_9426_541a_b647_037abdbecefc,
    b"Microsoft.UI.Input.IContextMenuKeyEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct IContextMenuKeyEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Handled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetHandled:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICrossSlidingEventArgs,
    ICrossSlidingEventArgs_Vtbl,
    0x7679641f_ba9f_543c_a7c8_6229a98f89ef,
    b"Microsoft.UI.Input.ICrossSlidingEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICrossSlidingEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CrossSlidingState: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CrossSlidingState,
    ) -> windows_core::HRESULT,
    pub PointerDeviceType: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut PointerDeviceType,
    ) -> windows_core::HRESULT,
    pub Position: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::super::Windows::Foundation::Point,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IDraggingEventArgs,
    IDraggingEventArgs_Vtbl,
    0x3efb1b75_3d3b_550e_963d_0828ca76128a,
    b"Microsoft.UI.Input.IDraggingEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct IDraggingEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub DraggingState: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut DraggingState,
    ) -> windows_core::HRESULT,
    pub PointerDeviceType: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut PointerDeviceType,
    ) -> windows_core::HRESULT,
    pub Position: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::super::Windows::Foundation::Point,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IEnteredMoveSizeEventArgs,
    IEnteredMoveSizeEventArgs_Vtbl,
    0x698d28fe_d325_59e0_9834_b10fc2f7ba67,
    b"Microsoft.UI.Input.IEnteredMoveSizeEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct IEnteredMoveSizeEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    #[cfg(feature = "Graphics")]
    pub PointerScreenPoint: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::super::Windows::Graphics::PointInt32,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Graphics"))]
    PointerScreenPoint: usize,
    pub MoveSizeOperation: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut MoveSizeOperation,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IEnteringMoveSizeEventArgs,
    IEnteringMoveSizeEventArgs_Vtbl,
    0x47c083b2_402b_51ec_8836_d48679fea695,
    b"Microsoft.UI.Input.IEnteringMoveSizeEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct IEnteringMoveSizeEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    #[cfg(feature = "Graphics")]
    pub PointerScreenPoint: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::super::Windows::Graphics::PointInt32,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Graphics"))]
    PointerScreenPoint: usize,
    pub MoveSizeOperation: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut MoveSizeOperation,
    ) -> windows_core::HRESULT,
    pub MoveSizeWindowId: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::WindowId,
    ) -> windows_core::HRESULT,
    pub SetMoveSizeWindowId:
        unsafe extern "system" fn(*mut core::ffi::c_void, super::WindowId) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IExitedMoveSizeEventArgs,
    IExitedMoveSizeEventArgs_Vtbl,
    0xdf12a46e_daee_5dac_a678_d7d5e4d0893a,
    b"Microsoft.UI.Input.IExitedMoveSizeEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct IExitedMoveSizeEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    #[cfg(feature = "Graphics")]
    pub PointerScreenPoint: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::super::Windows::Graphics::PointInt32,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Graphics"))]
    PointerScreenPoint: usize,
    pub MoveSizeOperation: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut MoveSizeOperation,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IFocusChangedEventArgs,
    IFocusChangedEventArgs_Vtbl,
    0xa039b115_dbdf_594c_9b86_da6aa05c9fa2,
    b"Microsoft.UI.Input.IFocusChangedEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct IFocusChangedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Handled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetHandled:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IFocusNavigationRequest,
    IFocusNavigationRequest_Vtbl,
    0x6d84bb83_9c84_5112_85e9_8919acf97262,
    b"Microsoft.UI.Input.IFocusNavigationRequest"
);
#[repr(C)]
#[doc(hidden)]
pub struct IFocusNavigationRequest_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CorrelationId: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut windows_core::GUID,
    ) -> windows_core::HRESULT,
    pub HintRect: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Reason: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut FocusNavigationReason,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IFocusNavigationRequestEventArgs,
    IFocusNavigationRequestEventArgs_Vtbl,
    0x35a63426_e271_59f9_a231_0d190314b415,
    b"Microsoft.UI.Input.IFocusNavigationRequestEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct IFocusNavigationRequestEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Request: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Result: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut FocusNavigationResult,
    ) -> windows_core::HRESULT,
    pub SetResult: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        FocusNavigationResult,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IFocusNavigationRequestStatics,
    IFocusNavigationRequestStatics_Vtbl,
    0x8c4d2ed8_3a63_519e_a827_f57e263bd1ff,
    b"Microsoft.UI.Input.IFocusNavigationRequestStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct IFocusNavigationRequestStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Create: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        FocusNavigationReason,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateWithHintRect: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        FocusNavigationReason,
        super::super::super::Windows::Foundation::Rect,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateWithHintRectAndId: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        FocusNavigationReason,
        super::super::super::Windows::Foundation::Rect,
        windows_core::GUID,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IGestureRecognizer,
    IGestureRecognizer_Vtbl,
    0xcda89afc_6bd0_595c_ba37_545fce5bf016,
    b"Microsoft.UI.Input.IGestureRecognizer"
);
#[repr(C)]
#[doc(hidden)]
pub struct IGestureRecognizer_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub AutoProcessInertia:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetAutoProcessInertia:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub CrossSlideExact:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetCrossSlideExact:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub CrossSlideHorizontally:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetCrossSlideHorizontally:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub CrossSlideThresholds: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CrossSlideThresholds,
    ) -> windows_core::HRESULT,
    pub SetCrossSlideThresholds: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        CrossSlideThresholds,
    ) -> windows_core::HRESULT,
    pub GestureSettings: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut GestureSettings,
    ) -> windows_core::HRESULT,
    pub SetGestureSettings:
        unsafe extern "system" fn(*mut core::ffi::c_void, GestureSettings) -> windows_core::HRESULT,
    pub IsActive:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub IsInertial:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub PivotCenter: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::super::Windows::Foundation::Point,
    ) -> windows_core::HRESULT,
    pub SetPivotCenter: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        super::super::super::Windows::Foundation::Point,
    ) -> windows_core::HRESULT,
    pub PivotRadius:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut f32) -> windows_core::HRESULT,
    pub SetPivotRadius:
        unsafe extern "system" fn(*mut core::ffi::c_void, f32) -> windows_core::HRESULT,
    pub InertiaExpansionDeceleration:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut f32) -> windows_core::HRESULT,
    pub SetInertiaExpansionDeceleration:
        unsafe extern "system" fn(*mut core::ffi::c_void, f32) -> windows_core::HRESULT,
    pub InertiaExpansion:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut f32) -> windows_core::HRESULT,
    pub SetInertiaExpansion:
        unsafe extern "system" fn(*mut core::ffi::c_void, f32) -> windows_core::HRESULT,
    pub InertiaRotationAngle:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut f32) -> windows_core::HRESULT,
    pub SetInertiaRotationAngle:
        unsafe extern "system" fn(*mut core::ffi::c_void, f32) -> windows_core::HRESULT,
    pub InertiaRotationDeceleration:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut f32) -> windows_core::HRESULT,
    pub SetInertiaRotationDeceleration:
        unsafe extern "system" fn(*mut core::ffi::c_void, f32) -> windows_core::HRESULT,
    pub InertiaTranslationDeceleration:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut f32) -> windows_core::HRESULT,
    pub SetInertiaTranslationDeceleration:
        unsafe extern "system" fn(*mut core::ffi::c_void, f32) -> windows_core::HRESULT,
    pub InertiaTranslationDisplacement:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut f32) -> windows_core::HRESULT,
    pub SetInertiaTranslationDisplacement:
        unsafe extern "system" fn(*mut core::ffi::c_void, f32) -> windows_core::HRESULT,
    pub ManipulationExact:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetManipulationExact:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub MouseWheelParameters: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ShowGestureFeedback:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetShowGestureFeedback:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub CanBeDoubleTap: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut bool,
    ) -> windows_core::HRESULT,
    pub CompleteGesture: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    pub ProcessDownEvent: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ProcessMoveEvents: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ProcessMouseWheelEvent: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        bool,
        bool,
    ) -> windows_core::HRESULT,
    pub ProcessInertia: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    pub ProcessUpEvent: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Tapped: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveTapped:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub RightTapped: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveRightTapped:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub Holding: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveHolding:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub Dragging: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveDragging:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub ManipulationStarted: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveManipulationStarted:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub ManipulationUpdated: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveManipulationUpdated:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub ManipulationInertiaStarting: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveManipulationInertiaStarting:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub ManipulationCompleted: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveManipulationCompleted:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub CrossSliding: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveCrossSliding:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IHoldingEventArgs,
    IHoldingEventArgs_Vtbl,
    0x8e449e85_d223_533c_b0b2_bf7c6d10c2db,
    b"Microsoft.UI.Input.IHoldingEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct IHoldingEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub HoldingState: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut HoldingState,
    ) -> windows_core::HRESULT,
    pub PointerDeviceType: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut PointerDeviceType,
    ) -> windows_core::HRESULT,
    pub Position: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::super::Windows::Foundation::Point,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IInputActivationListener,
    IInputActivationListener_Vtbl,
    0x3b818627_6ce7_5e0d_a0f5_6684fd1aec78,
    b"Microsoft.UI.Input.IInputActivationListener"
);
#[repr(C)]
#[doc(hidden)]
pub struct IInputActivationListener_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub State: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut InputActivationState,
    ) -> windows_core::HRESULT,
    pub InputActivationChanged: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveInputActivationChanged:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IInputActivationListenerActivationChangedEventArgs,
    IInputActivationListenerActivationChangedEventArgs_Vtbl,
    0x7978526b_00b6_5303_8f7d_55bef36da786,
    b"Microsoft.UI.Input.IInputActivationListenerActivationChangedEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct IInputActivationListenerActivationChangedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IInputActivationListenerStatics,
    IInputActivationListenerStatics_Vtbl,
    0xc4249843_f053_5c99_9d51_720ade94224d,
    b"Microsoft.UI.Input.IInputActivationListenerStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct IInputActivationListenerStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub GetForWindowId: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        super::WindowId,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IInputActivationListenerStatics2,
    IInputActivationListenerStatics2_Vtbl,
    0x7ea26120_9636_5292_a7b1_56544ac51a22,
    b"Microsoft.UI.Input.IInputActivationListenerStatics2"
);
#[repr(C)]
#[doc(hidden)]
pub struct IInputActivationListenerStatics2_Vtbl {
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
    IInputCursor,
    IInputCursor_Vtbl,
    0x359b15f9_19c2_5714_8432_75176826406b,
    b"Microsoft.UI.Input.IInputCursor"
);
#[repr(C)]
#[doc(hidden)]
pub struct IInputCursor_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IInputCursorFactory,
    IInputCursorFactory_Vtbl,
    0x2f47647b_4be0_53e9_be7e_c38d5459db6b,
    b"Microsoft.UI.Input.IInputCursorFactory"
);
#[repr(C)]
#[doc(hidden)]
pub struct IInputCursorFactory_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IInputCursorStatics,
    IInputCursorStatics_Vtbl,
    0x92f6a552_099f_55fb_8c31_e450284c9643,
    b"Microsoft.UI.Input.IInputCursorStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct IInputCursorStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    #[cfg(feature = "UI_Core")]
    pub CreateFromCoreCursor: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI_Core"))]
    CreateFromCoreCursor: usize,
}
windows_core::imp::define_winrt_interface!(
    IInputCustomCursor,
    IInputCustomCursor_Vtbl,
    0x5486f042_7e1a_5dc8_8041_e47b609a5ba1,
    b"Microsoft.UI.Input.IInputCustomCursor"
);
#[repr(C)]
#[doc(hidden)]
pub struct IInputCustomCursor_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IInputCustomCursorFactory,
    IInputCustomCursorFactory_Vtbl,
    0x6f402882_66e0_57d3_89d0_aa5e2ff917bc,
    b"Microsoft.UI.Input.IInputCustomCursorFactory"
);
#[repr(C)]
#[doc(hidden)]
pub struct IInputCustomCursorFactory_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IInputDesktopNamedResourceCursor,
    IInputDesktopNamedResourceCursor_Vtbl,
    0xf40ea93b_0ed7_5b3a_bfe2_14e2b5ad88a3,
    b"Microsoft.UI.Input.IInputDesktopNamedResourceCursor"
);
#[repr(C)]
#[doc(hidden)]
pub struct IInputDesktopNamedResourceCursor_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub ModuleName: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ResourceName: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IInputDesktopNamedResourceCursorStatics,
    IInputDesktopNamedResourceCursorStatics_Vtbl,
    0xe8b6d5aa_898b_5e69_b01f_383a0943e3e4,
    b"Microsoft.UI.Input.IInputDesktopNamedResourceCursorStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct IInputDesktopNamedResourceCursorStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Create: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateFromModule: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IInputDesktopResourceCursor,
    IInputDesktopResourceCursor_Vtbl,
    0x1df2777f_7c90_58fc_a7a3_d5736c6510fd,
    b"Microsoft.UI.Input.IInputDesktopResourceCursor"
);
#[repr(C)]
#[doc(hidden)]
pub struct IInputDesktopResourceCursor_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub ModuleName: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ResourceId:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IInputDesktopResourceCursorStatics,
    IInputDesktopResourceCursorStatics_Vtbl,
    0xf440dc37_a0b6_56eb_bcec_b024f2233d47,
    b"Microsoft.UI.Input.IInputDesktopResourceCursorStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct IInputDesktopResourceCursorStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Create: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        u32,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateFromModule: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        u32,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IInputFocusController,
    IInputFocusController_Vtbl,
    0x8dfdc26c_8b8d_515d_8ddd_4685b3a540e9,
    b"Microsoft.UI.Input.IInputFocusController"
);
#[repr(C)]
#[doc(hidden)]
pub struct IInputFocusController_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub HasFocus:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub TrySetFocus:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub GotFocus: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveGotFocus:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub LostFocus: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveLostFocus:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IInputFocusController2,
    IInputFocusController2_Vtbl,
    0x5165077c_cd4b_501d_b386_b50682360185,
    b"Microsoft.UI.Input.IInputFocusController2"
);
#[repr(C)]
#[doc(hidden)]
pub struct IInputFocusController2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub DepartFocus: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut FocusNavigationResult,
    ) -> windows_core::HRESULT,
    pub NavigateFocusRequested: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveNavigateFocusRequested:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IInputFocusControllerStatics,
    IInputFocusControllerStatics_Vtbl,
    0xaeb311da_da9b_5a1b_92f4_83ddde933e00,
    b"Microsoft.UI.Input.IInputFocusControllerStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct IInputFocusControllerStatics_Vtbl {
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
    IInputFocusNavigationHost,
    IInputFocusNavigationHost_Vtbl,
    0x53c2a147_932c_5486_a9c6_f6c5a9c65956,
    b"Microsoft.UI.Input.IInputFocusNavigationHost"
);
#[repr(C)]
#[doc(hidden)]
pub struct IInputFocusNavigationHost_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub ContainsFocus:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub NavigateFocus: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut FocusNavigationResult,
    ) -> windows_core::HRESULT,
    pub DepartFocusRequested: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveDepartFocusRequested:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IInputFocusNavigationHostStatics,
    IInputFocusNavigationHostStatics_Vtbl,
    0xc9c62cd1_73db_5aa9_b89d_143509db8f37,
    b"Microsoft.UI.Input.IInputFocusNavigationHostStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct IInputFocusNavigationHostStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    #[cfg(feature = "UI_Content")]
    pub GetForSiteBridge: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI_Content"))]
    GetForSiteBridge: usize,
}
windows_core::imp::define_winrt_interface!(
    IInputFocusNavigationHostStatics2,
    IInputFocusNavigationHostStatics2_Vtbl,
    0x82505f60_ef7b_55d8_8362_8cc2840266a1,
    b"Microsoft.UI.Input.IInputFocusNavigationHostStatics2"
);
#[repr(C)]
#[doc(hidden)]
pub struct IInputFocusNavigationHostStatics2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    #[cfg(feature = "UI_Content")]
    pub GetForSiteLink: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI_Content"))]
    GetForSiteLink: usize,
}
windows_core::imp::define_winrt_interface!(
    IInputKeyboardSource,
    IInputKeyboardSource_Vtbl,
    0xed61b906_16ad_5df7_a550_5e6f7d2229f7,
    b"Microsoft.UI.Input.IInputKeyboardSource"
);
#[repr(C)]
#[doc(hidden)]
pub struct IInputKeyboardSource_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IInputKeyboardSource2,
    IInputKeyboardSource2_Vtbl,
    0x79d1c9b6_b3c9_5ec2_8a5b_707088787f78,
    b"Microsoft.UI.Input.IInputKeyboardSource2"
);
#[repr(C)]
#[doc(hidden)]
pub struct IInputKeyboardSource2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    #[cfg(feature = "System")]
    pub GetCurrentKeyState: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        super::super::super::Windows::System::VirtualKey,
        *mut VirtualKeyStates,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "System"))]
    GetCurrentKeyState: usize,
    #[cfg(feature = "System")]
    pub GetKeyState: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        super::super::super::Windows::System::VirtualKey,
        *mut VirtualKeyStates,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "System"))]
    GetKeyState: usize,
    pub CharacterReceived: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveCharacterReceived:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub ContextMenuKey: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveContextMenuKey:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub KeyDown: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveKeyDown:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub KeyUp: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveKeyUp:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub SystemKeyDown: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveSystemKeyDown:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub SystemKeyUp: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveSystemKeyUp:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IInputKeyboardSourceStatics,
    IInputKeyboardSourceStatics_Vtbl,
    0xf4e1563d_8c2e_5bcd_b784_47adeaa3cd7e,
    b"Microsoft.UI.Input.IInputKeyboardSourceStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct IInputKeyboardSourceStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    #[cfg(all(feature = "System", feature = "UI_Core"))]
    pub GetKeyStateForCurrentThread: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        super::super::super::Windows::System::VirtualKey,
        *mut super::super::super::Windows::UI::Core::CoreVirtualKeyStates,
    ) -> windows_core::HRESULT,
    #[cfg(not(all(feature = "System", feature = "UI_Core")))]
    GetKeyStateForCurrentThread: usize,
}
windows_core::imp::define_winrt_interface!(
    IInputKeyboardSourceStatics2,
    IInputKeyboardSourceStatics2_Vtbl,
    0x8857518c_2899_5f11_9b64_0ad83234824b,
    b"Microsoft.UI.Input.IInputKeyboardSourceStatics2"
);
#[repr(C)]
#[doc(hidden)]
pub struct IInputKeyboardSourceStatics2_Vtbl {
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
    IInputLightDismissAction,
    IInputLightDismissAction_Vtbl,
    0xe8a39502_a860_502f_8c10_3646d43aecf1,
    b"Microsoft.UI.Input.IInputLightDismissAction"
);
#[repr(C)]
#[doc(hidden)]
pub struct IInputLightDismissAction_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Dismissed: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveDismissed:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IInputLightDismissActionStatics,
    IInputLightDismissActionStatics_Vtbl,
    0xed9b8def_6496_5169_984d_d44b4e690623,
    b"Microsoft.UI.Input.IInputLightDismissActionStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct IInputLightDismissActionStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub GetForWindowId: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        super::WindowId,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IInputLightDismissEventArgs,
    IInputLightDismissEventArgs_Vtbl,
    0x078660ee_07ca_5808_b982_e6e899cf098c,
    b"Microsoft.UI.Input.IInputLightDismissEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct IInputLightDismissEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IInputNonClientPointerSource,
    IInputNonClientPointerSource_Vtbl,
    0x471732b4_3d07_5104_b192_ebacf71e86df,
    b"Microsoft.UI.Input.IInputNonClientPointerSource"
);
#[repr(C)]
#[doc(hidden)]
pub struct IInputNonClientPointerSource_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    #[cfg(feature = "UI_Dispatching")]
    pub DispatcherQueue: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI_Dispatching"))]
    DispatcherQueue: usize,
    pub ClearAllRegionRects:
        unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    pub ClearRegionRects: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        NonClientRegionKind,
    ) -> windows_core::HRESULT,
    #[cfg(feature = "Graphics")]
    pub GetRegionRects: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        NonClientRegionKind,
        *mut u32,
        *mut *mut super::super::super::Windows::Graphics::RectInt32,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Graphics"))]
    GetRegionRects: usize,
    #[cfg(feature = "Graphics")]
    pub SetRegionRects: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        NonClientRegionKind,
        u32,
        *const super::super::super::Windows::Graphics::RectInt32,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Graphics"))]
    SetRegionRects: usize,
    pub CaptionTapped: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveCaptionTapped:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub PointerEntered: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemovePointerEntered:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub PointerExited: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemovePointerExited:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub PointerMoved: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemovePointerMoved:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub PointerPressed: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemovePointerPressed:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub PointerReleased: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemovePointerReleased:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub RegionsChanged: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveRegionsChanged:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IInputNonClientPointerSource2,
    IInputNonClientPointerSource2_Vtbl,
    0xdd2b10c4_7de6_5c1d_b438_06ddc994058f,
    b"Microsoft.UI.Input.IInputNonClientPointerSource2"
);
#[repr(C)]
#[doc(hidden)]
pub struct IInputNonClientPointerSource2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub EnteringMoveSize: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveEnteringMoveSize:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub EnteredMoveSize: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveEnteredMoveSize:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub WindowRectChanging: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveWindowRectChanging:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub WindowRectChanged: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveWindowRectChanged:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub ExitedMoveSize: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveExitedMoveSize:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IInputNonClientPointerSourceStatics,
    IInputNonClientPointerSourceStatics_Vtbl,
    0x7d0b775c_1903_5dc7_bd2f_7a4b31f0cff2,
    b"Microsoft.UI.Input.IInputNonClientPointerSourceStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct IInputNonClientPointerSourceStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub GetForWindowId: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        super::WindowId,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IInputObject,
    IInputObject_Vtbl,
    0x42edbc88_d386_544d_b1b8_68617fe68282,
    b"Microsoft.UI.Input.IInputObject"
);
#[repr(C)]
#[doc(hidden)]
pub struct IInputObject_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    #[cfg(feature = "UI_Dispatching")]
    pub DispatcherQueue: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI_Dispatching"))]
    DispatcherQueue: usize,
}
windows_core::imp::define_winrt_interface!(
    IInputObjectFactory,
    IInputObjectFactory_Vtbl,
    0xf7786bc2_b0b8_5961_9a57_ae199d452106,
    b"Microsoft.UI.Input.IInputObjectFactory"
);
#[repr(C)]
#[doc(hidden)]
pub struct IInputObjectFactory_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IInputPointerSource,
    IInputPointerSource_Vtbl,
    0x6a6c2764_c3f4_5be5_8447_c9a98766c240,
    b"Microsoft.UI.Input.IInputPointerSource"
);
#[repr(C)]
#[doc(hidden)]
pub struct IInputPointerSource_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Cursor: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetCursor: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub DeviceKinds: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut InputPointerSourceDeviceKinds,
    ) -> windows_core::HRESULT,
    pub PointerCaptureLost: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemovePointerCaptureLost:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub PointerEntered: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemovePointerEntered:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub PointerExited: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemovePointerExited:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub PointerMoved: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemovePointerMoved:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub PointerPressed: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemovePointerPressed:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub PointerReleased: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemovePointerReleased:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub PointerRoutedAway: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemovePointerRoutedAway:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub PointerRoutedReleased: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemovePointerRoutedReleased:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub PointerRoutedTo: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemovePointerRoutedTo:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub PointerWheelChanged: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemovePointerWheelChanged:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IInputPointerSourceStatics,
    IInputPointerSourceStatics_Vtbl,
    0xe8a19fd1_a914_533f_9b0f_6bf0065e6781,
    b"Microsoft.UI.Input.IInputPointerSourceStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct IInputPointerSourceStatics_Vtbl {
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
    IInputPreTranslateKeyboardSource,
    IInputPreTranslateKeyboardSource_Vtbl,
    0x2f327feb_b7e7_5e37_a0cc_37dcabe76588,
    b"Microsoft.UI.Input.IInputPreTranslateKeyboardSource"
);
#[repr(C)]
#[doc(hidden)]
pub struct IInputPreTranslateKeyboardSource_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IInputPreTranslateKeyboardSourceStatics,
    IInputPreTranslateKeyboardSourceStatics_Vtbl,
    0x23d584d2_af8c_5a8a_806f_2ba9c5b1a5ec,
    b"Microsoft.UI.Input.IInputPreTranslateKeyboardSourceStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct IInputPreTranslateKeyboardSourceStatics_Vtbl {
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
    IInputSystemCursor,
    IInputSystemCursor_Vtbl,
    0x59f538e7_c500_59ab_8b54_0bc6100fd49e,
    b"Microsoft.UI.Input.IInputSystemCursor"
);
#[repr(C)]
#[doc(hidden)]
pub struct IInputSystemCursor_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CursorShape: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut InputSystemCursorShape,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IInputSystemCursorStatics,
    IInputSystemCursorStatics_Vtbl,
    0xd3860bb6_698a_5814_aedd_c2fa8bba5a02,
    b"Microsoft.UI.Input.IInputSystemCursorStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct IInputSystemCursorStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Create: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        InputSystemCursorShape,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IKeyEventArgs,
    IKeyEventArgs_Vtbl,
    0x40d5bb74_977e_5194_8039_9f6c44427bbb,
    b"Microsoft.UI.Input.IKeyEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct IKeyEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Handled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetHandled:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub KeyStatus: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut PhysicalKeyStatus,
    ) -> windows_core::HRESULT,
    pub Timestamp:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut u64) -> windows_core::HRESULT,
    #[cfg(feature = "System")]
    pub VirtualKey: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::super::Windows::System::VirtualKey,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "System"))]
    VirtualKey: usize,
}
windows_core::imp::define_winrt_interface!(
    IManipulationCompletedEventArgs,
    IManipulationCompletedEventArgs_Vtbl,
    0x0e0249d4_46e4_5559_aee3_fa45ce2a7f56,
    b"Microsoft.UI.Input.IManipulationCompletedEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct IManipulationCompletedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Cumulative: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut ManipulationDelta,
    ) -> windows_core::HRESULT,
    pub PointerDeviceType: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut PointerDeviceType,
    ) -> windows_core::HRESULT,
    pub Position: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::super::Windows::Foundation::Point,
    ) -> windows_core::HRESULT,
    pub Velocities: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut ManipulationVelocities,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IManipulationInertiaStartingEventArgs,
    IManipulationInertiaStartingEventArgs_Vtbl,
    0xacf9ef71_6e15_56ab_9260_f0d3ce5f66e8,
    b"Microsoft.UI.Input.IManipulationInertiaStartingEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct IManipulationInertiaStartingEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Cumulative: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut ManipulationDelta,
    ) -> windows_core::HRESULT,
    pub Delta: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut ManipulationDelta,
    ) -> windows_core::HRESULT,
    pub PointerDeviceType: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut PointerDeviceType,
    ) -> windows_core::HRESULT,
    pub Position: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::super::Windows::Foundation::Point,
    ) -> windows_core::HRESULT,
    pub Velocities: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut ManipulationVelocities,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IManipulationStartedEventArgs,
    IManipulationStartedEventArgs_Vtbl,
    0x4a616613_eef1_5f1b_a768_0775478d49d4,
    b"Microsoft.UI.Input.IManipulationStartedEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct IManipulationStartedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Cumulative: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut ManipulationDelta,
    ) -> windows_core::HRESULT,
    pub PointerDeviceType: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut PointerDeviceType,
    ) -> windows_core::HRESULT,
    pub Position: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::super::Windows::Foundation::Point,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IManipulationUpdatedEventArgs,
    IManipulationUpdatedEventArgs_Vtbl,
    0x406e1961_0c98_5fc0_b3d8_116492ef0053,
    b"Microsoft.UI.Input.IManipulationUpdatedEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct IManipulationUpdatedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Cumulative: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut ManipulationDelta,
    ) -> windows_core::HRESULT,
    pub Delta: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut ManipulationDelta,
    ) -> windows_core::HRESULT,
    pub PointerDeviceType: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut PointerDeviceType,
    ) -> windows_core::HRESULT,
    pub Position: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::super::Windows::Foundation::Point,
    ) -> windows_core::HRESULT,
    pub Velocities: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut ManipulationVelocities,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IMouseWheelParameters,
    IMouseWheelParameters_Vtbl,
    0x6d98be40_1d56_51d1_aa0d_f325439cd009,
    b"Microsoft.UI.Input.IMouseWheelParameters"
);
#[repr(C)]
#[doc(hidden)]
pub struct IMouseWheelParameters_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CharTranslation: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::super::Windows::Foundation::Point,
    ) -> windows_core::HRESULT,
    pub SetCharTranslation: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        super::super::super::Windows::Foundation::Point,
    ) -> windows_core::HRESULT,
    pub DeltaScale:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut f32) -> windows_core::HRESULT,
    pub SetDeltaScale:
        unsafe extern "system" fn(*mut core::ffi::c_void, f32) -> windows_core::HRESULT,
    pub DeltaRotationAngle:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut f32) -> windows_core::HRESULT,
    pub SetDeltaRotationAngle:
        unsafe extern "system" fn(*mut core::ffi::c_void, f32) -> windows_core::HRESULT,
    pub PageTranslation: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::super::Windows::Foundation::Point,
    ) -> windows_core::HRESULT,
    pub SetPageTranslation: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        super::super::super::Windows::Foundation::Point,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    INonClientCaptionTappedEventArgs,
    INonClientCaptionTappedEventArgs_Vtbl,
    0x3d173531_991f_5753_b7e0_14a121c3cd2d,
    b"Microsoft.UI.Input.INonClientCaptionTappedEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct INonClientCaptionTappedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Point: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::super::Windows::Foundation::Point,
    ) -> windows_core::HRESULT,
    pub PointerDeviceType: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut PointerDeviceType,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    INonClientPointerEventArgs,
    INonClientPointerEventArgs_Vtbl,
    0xa5b44aec_b797_505a_a129_ae4e5271c73c,
    b"Microsoft.UI.Input.INonClientPointerEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct INonClientPointerEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Point: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::super::Windows::Foundation::Point,
    ) -> windows_core::HRESULT,
    pub PointerDeviceType: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut PointerDeviceType,
    ) -> windows_core::HRESULT,
    pub RegionKind: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut NonClientRegionKind,
    ) -> windows_core::HRESULT,
    pub IsPointInRegion:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    INonClientRegionsChangedEventArgs,
    INonClientRegionsChangedEventArgs_Vtbl,
    0xfe97ee95_1824_51b2_b8eb_10ff0665ce23,
    b"Microsoft.UI.Input.INonClientRegionsChangedEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct INonClientRegionsChangedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub ChangedRegions: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut u32,
        *mut *mut NonClientRegionKind,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPointerEventArgs,
    IPointerEventArgs_Vtbl,
    0x865b188c_2ed5_5df8_829f_ac0701d5c51a,
    b"Microsoft.UI.Input.IPointerEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct IPointerEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CurrentPoint: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Handled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetHandled:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    #[cfg(feature = "System")]
    pub KeyModifiers: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::super::Windows::System::VirtualKeyModifiers,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "System"))]
    KeyModifiers: usize,
    pub GetIntermediatePoints: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetIntermediateTransformedPoints: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPointerPoint,
    IPointerPoint_Vtbl,
    0x0d430ee6_252c_59a4_b2a2_d44264dc6a40,
    b"Microsoft.UI.Input.IPointerPoint"
);
#[repr(C)]
#[doc(hidden)]
pub struct IPointerPoint_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub FrameId:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
    pub IsInContact:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub PointerDeviceType: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut PointerDeviceType,
    ) -> windows_core::HRESULT,
    pub PointerId:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
    pub Position: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::super::Windows::Foundation::Point,
    ) -> windows_core::HRESULT,
    pub Properties: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Timestamp:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut u64) -> windows_core::HRESULT,
    pub GetTransformedPoint: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPointerPointProperties,
    IPointerPointProperties_Vtbl,
    0xd760ed77_4b10_57a5_b3cc_d9bf3413e996,
    b"Microsoft.UI.Input.IPointerPointProperties"
);
#[repr(C)]
#[doc(hidden)]
pub struct IPointerPointProperties_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub ContactRect: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::super::Windows::Foundation::Rect,
    ) -> windows_core::HRESULT,
    pub IsBarrelButtonPressed:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub IsCanceled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub IsEraser:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub IsHorizontalMouseWheel:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub IsInRange:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub IsInverted:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub IsLeftButtonPressed:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub IsMiddleButtonPressed:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub IsPrimary:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub IsRightButtonPressed:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub IsXButton1Pressed:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub IsXButton2Pressed:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub MouseWheelDelta:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut i32) -> windows_core::HRESULT,
    pub Orientation:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut f32) -> windows_core::HRESULT,
    pub PointerUpdateKind: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut PointerUpdateKind,
    ) -> windows_core::HRESULT,
    pub Pressure:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut f32) -> windows_core::HRESULT,
    pub TouchConfidence:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub Twist: unsafe extern "system" fn(*mut core::ffi::c_void, *mut f32) -> windows_core::HRESULT,
    pub XTilt: unsafe extern "system" fn(*mut core::ffi::c_void, *mut f32) -> windows_core::HRESULT,
    pub YTilt: unsafe extern "system" fn(*mut core::ffi::c_void, *mut f32) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPointerPointTransform,
    IPointerPointTransform_Vtbl,
    0xdb4791bc_994d_54c7_92ef_66ea1de9b43c,
    b"Microsoft.UI.Input.IPointerPointTransform"
);
windows_core::imp::interface_hierarchy!(
    IPointerPointTransform,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl IPointerPointTransform {
    pub fn Inverse(&self) -> windows_core::Result<Self> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Inverse)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn TryTransform(
        &self,
        inpoint: super::super::super::Windows::Foundation::Point,
        outpoint: &mut super::super::super::Windows::Foundation::Point,
    ) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).TryTransform)(
                windows_core::Interface::as_raw(self),
                inpoint,
                outpoint,
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn TryTransformBounds(
        &self,
        inrect: super::super::super::Windows::Foundation::Rect,
        outrect: &mut super::super::super::Windows::Foundation::Rect,
    ) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).TryTransformBounds)(
                windows_core::Interface::as_raw(self),
                inrect,
                outrect,
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
impl windows_core::RuntimeName for IPointerPointTransform {
    const NAME: &'static str = "Microsoft.UI.Input.IPointerPointTransform";
}
pub trait IPointerPointTransform_Impl: windows_core::IUnknownImpl {
    fn Inverse(&self) -> windows_core::Result<IPointerPointTransform>;
    fn TryTransform(
        &self,
        inPoint: &super::super::super::Windows::Foundation::Point,
        outPoint: &mut super::super::super::Windows::Foundation::Point,
    ) -> windows_core::Result<bool>;
    fn TryTransformBounds(
        &self,
        inRect: &super::super::super::Windows::Foundation::Rect,
        outRect: &mut super::super::super::Windows::Foundation::Rect,
    ) -> windows_core::Result<bool>;
}
impl IPointerPointTransform_Vtbl {
    pub const fn new<Identity: IPointerPointTransform_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn Inverse<
            Identity: IPointerPointTransform_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IPointerPointTransform_Impl::Inverse(this) {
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
        unsafe extern "system" fn TryTransform<
            Identity: IPointerPointTransform_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            inpoint: super::super::super::Windows::Foundation::Point,
            outpoint: *mut super::super::super::Windows::Foundation::Point,
            result__: *mut bool,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IPointerPointTransform_Impl::TryTransform(
                    this,
                    &*(&raw const inpoint).cast(),
                    core::mem::transmute_copy(&outpoint),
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
        unsafe extern "system" fn TryTransformBounds<
            Identity: IPointerPointTransform_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            inrect: super::super::super::Windows::Foundation::Rect,
            outrect: *mut super::super::super::Windows::Foundation::Rect,
            result__: *mut bool,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IPointerPointTransform_Impl::TryTransformBounds(
                    this,
                    &*(&raw const inrect).cast(),
                    core::mem::transmute_copy(&outrect),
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
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            Inverse: Inverse::<Identity, OFFSET>,
            TryTransform: TryTransform::<Identity, OFFSET>,
            TryTransformBounds: TryTransformBounds::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IPointerPointTransform as windows_core::Interface>::IID
    }
}
#[repr(C)]
#[doc(hidden)]
pub struct IPointerPointTransform_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Inverse: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub TryTransform: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        super::super::super::Windows::Foundation::Point,
        *mut super::super::super::Windows::Foundation::Point,
        *mut bool,
    ) -> windows_core::HRESULT,
    pub TryTransformBounds: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        super::super::super::Windows::Foundation::Rect,
        *mut super::super::super::Windows::Foundation::Rect,
        *mut bool,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPointerPredictor,
    IPointerPredictor_Vtbl,
    0x12c100ec_2100_565f_a60c_f1187f438828,
    b"Microsoft.UI.Input.IPointerPredictor"
);
#[repr(C)]
#[doc(hidden)]
pub struct IPointerPredictor_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub PredictionTime: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut windows_time::TimeSpan,
    ) -> windows_core::HRESULT,
    pub SetPredictionTime: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        windows_time::TimeSpan,
    ) -> windows_core::HRESULT,
    pub GetPredictedPoints: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut u32,
        *mut *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPointerPredictorStatics,
    IPointerPredictorStatics_Vtbl,
    0x78a8ef30_3e5c_55cd_8f85_65ac09b1a987,
    b"Microsoft.UI.Input.IPointerPredictorStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct IPointerPredictorStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CreateForInputPointerSource: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IRightTappedEventArgs,
    IRightTappedEventArgs_Vtbl,
    0x8ff73b39_887e_50a4_8500_77953039dcb4,
    b"Microsoft.UI.Input.IRightTappedEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct IRightTappedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub PointerDeviceType: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut PointerDeviceType,
    ) -> windows_core::HRESULT,
    pub Position: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::super::Windows::Foundation::Point,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ITappedEventArgs,
    ITappedEventArgs_Vtbl,
    0xc3a01bb5_6076_5e0f_871a_9d94a6a8f82b,
    b"Microsoft.UI.Input.ITappedEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct ITappedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub PointerDeviceType: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut PointerDeviceType,
    ) -> windows_core::HRESULT,
    pub Position: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::super::Windows::Foundation::Point,
    ) -> windows_core::HRESULT,
    pub TapCount:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IWindowRectChangedEventArgs,
    IWindowRectChangedEventArgs_Vtbl,
    0x8a885d28_d2d9_5dda_9848_cdf247771037,
    b"Microsoft.UI.Input.IWindowRectChangedEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct IWindowRectChangedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    #[cfg(feature = "Graphics")]
    pub PointerScreenPoint: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::super::Windows::Graphics::PointInt32,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Graphics"))]
    PointerScreenPoint: usize,
    pub MoveSizeOperation: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut MoveSizeOperation,
    ) -> windows_core::HRESULT,
    #[cfg(feature = "Graphics")]
    pub OldWindowRect: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::super::Windows::Graphics::RectInt32,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Graphics"))]
    OldWindowRect: usize,
    #[cfg(feature = "Graphics")]
    pub NewWindowRect: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::super::Windows::Graphics::RectInt32,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Graphics"))]
    NewWindowRect: usize,
}
windows_core::imp::define_winrt_interface!(
    IWindowRectChangingEventArgs,
    IWindowRectChangingEventArgs_Vtbl,
    0xdb13ed3c_debc_5855_8d70_5936fd813457,
    b"Microsoft.UI.Input.IWindowRectChangingEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct IWindowRectChangingEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    #[cfg(feature = "Graphics")]
    pub PointerScreenPoint: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::super::Windows::Graphics::PointInt32,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Graphics"))]
    PointerScreenPoint: usize,
    pub MoveSizeOperation: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut MoveSizeOperation,
    ) -> windows_core::HRESULT,
    #[cfg(feature = "Graphics")]
    pub OldWindowRect: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::super::Windows::Graphics::RectInt32,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Graphics"))]
    OldWindowRect: usize,
    #[cfg(feature = "Graphics")]
    pub NewWindowRect: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::super::Windows::Graphics::RectInt32,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Graphics"))]
    NewWindowRect: usize,
    #[cfg(feature = "Graphics")]
    pub SetNewWindowRect: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        super::super::super::Windows::Graphics::RectInt32,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Graphics"))]
    SetNewWindowRect: usize,
    pub AllowRectChange:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetAllowRectChange:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub ShowWindow:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetShowWindow:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InputActivationListener(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    InputActivationListener,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(InputActivationListener, InputObject);
impl InputActivationListener {
    pub fn State(&self) -> windows_core::Result<InputActivationState> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).State)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn InputActivationChanged<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<Self>,
                windows_core::Ref<InputActivationListenerActivationChangedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            InputActivationListenerActivationChangedEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).InputActivationChanged)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveInputActivationChanged,
            ))
        }
    }
    pub fn GetForWindowId(windowid: super::WindowId) -> windows_core::Result<Self> {
        Self::IInputActivationListenerStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetForWindowId)(
                windows_core::Interface::as_raw(this),
                windowid,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    #[cfg(all(feature = "UI_Composition", feature = "UI_Content"))]
    pub fn GetForIsland<P0>(island: P0) -> windows_core::Result<Self>
    where
        P0: windows_core::Param<super::Content::ContentIsland>,
    {
        Self::IInputActivationListenerStatics2(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetForIsland)(
                windows_core::Interface::as_raw(this),
                island.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    #[cfg(feature = "UI_Dispatching")]
    pub fn DispatcherQueue(&self) -> windows_core::Result<super::Dispatching::DispatcherQueue> {
        let this = &windows_core::Interface::cast::<IInputObject>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).DispatcherQueue)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    fn IInputActivationListenerStatics<
        R,
        F: FnOnce(&IInputActivationListenerStatics) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            InputActivationListener,
            IInputActivationListenerStatics,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    #[cfg(all(feature = "UI_Composition", feature = "UI_Content"))]
    fn IInputActivationListenerStatics2<
        R,
        F: FnOnce(&IInputActivationListenerStatics2) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            InputActivationListener,
            IInputActivationListenerStatics2,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for InputActivationListener {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IInputActivationListener>();
}
unsafe impl windows_core::Interface for InputActivationListener {
    type Vtable = <IInputActivationListener as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IInputActivationListener as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for InputActivationListener {
    const NAME: &'static str = "Microsoft.UI.Input.InputActivationListener";
}
unsafe impl Send for InputActivationListener {}
unsafe impl Sync for InputActivationListener {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InputActivationListenerActivationChangedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    InputActivationListenerActivationChangedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for InputActivationListenerActivationChangedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<
        Self,
        IInputActivationListenerActivationChangedEventArgs,
    >();
}
unsafe impl windows_core::Interface for InputActivationListenerActivationChangedEventArgs {
    type Vtable =
        <IInputActivationListenerActivationChangedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <IInputActivationListenerActivationChangedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for InputActivationListenerActivationChangedEventArgs {
    const NAME: &'static str =
        "Microsoft.UI.Input.InputActivationListenerActivationChangedEventArgs";
}
unsafe impl Send for InputActivationListenerActivationChangedEventArgs {}
unsafe impl Sync for InputActivationListenerActivationChangedEventArgs {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct InputActivationState(pub i32);
impl InputActivationState {
    pub const None: Self = Self(0);
    pub const Deactivated: Self = Self(1);
    pub const Activated: Self = Self(2);
}
impl windows_core::imp::TypeKind for InputActivationState {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for InputActivationState {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.UI.Input.InputActivationState;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"Microsoft.UI.Input.InputActivationState");
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InputCursor(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    InputCursor,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(
    InputCursor,
    super::super::super::Windows::Foundation::IClosable
);
impl InputCursor {
    pub fn Close(&self) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<
            super::super::super::Windows::Foundation::IClosable,
        >(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).Close)(windows_core::Interface::as_raw(this))
                .ok()
        }
    }
    #[cfg(feature = "UI_Core")]
    pub fn CreateFromCoreCursor<P0>(cursor: P0) -> windows_core::Result<Self>
    where
        P0: windows_core::Param<super::super::super::Windows::UI::Core::CoreCursor>,
    {
        Self::IInputCursorStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateFromCoreCursor)(
                windows_core::Interface::as_raw(this),
                cursor.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    #[cfg(feature = "UI_Core")]
    fn IInputCursorStatics<R, F: FnOnce(&IInputCursorStatics) -> windows_core::Result<R>>(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<InputCursor, IInputCursorStatics> =
            windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for InputCursor {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IInputCursor>();
}
unsafe impl windows_core::Interface for InputCursor {
    type Vtable = <IInputCursor as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IInputCursor as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for InputCursor {
    const NAME: &'static str = "Microsoft.UI.Input.InputCursor";
}
unsafe impl Send for InputCursor {}
unsafe impl Sync for InputCursor {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InputCustomCursor(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    InputCustomCursor,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(
    InputCustomCursor,
    super::super::super::Windows::Foundation::IClosable,
    InputCursor
);
impl InputCustomCursor {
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
impl windows_core::RuntimeType for InputCustomCursor {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IInputCustomCursor>();
}
unsafe impl windows_core::Interface for InputCustomCursor {
    type Vtable = <IInputCustomCursor as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IInputCustomCursor as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for InputCustomCursor {
    const NAME: &'static str = "Microsoft.UI.Input.InputCustomCursor";
}
unsafe impl Send for InputCustomCursor {}
unsafe impl Sync for InputCustomCursor {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InputDesktopNamedResourceCursor(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    InputDesktopNamedResourceCursor,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(
    InputDesktopNamedResourceCursor,
    super::super::super::Windows::Foundation::IClosable,
    InputCursor
);
impl InputDesktopNamedResourceCursor {
    pub fn Close(&self) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<
            super::super::super::Windows::Foundation::IClosable,
        >(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).Close)(windows_core::Interface::as_raw(this))
                .ok()
        }
    }
    pub fn ModuleName(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ModuleName)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn ResourceName(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ResourceName)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Create(resourcename: &windows_core::HSTRING) -> windows_core::Result<Self> {
        Self::IInputDesktopNamedResourceCursorStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Create)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(resourcename),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub fn CreateFromModule(
        modulename: &windows_core::HSTRING,
        resourcename: &windows_core::HSTRING,
    ) -> windows_core::Result<Self> {
        Self::IInputDesktopNamedResourceCursorStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateFromModule)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(modulename),
                core::mem::transmute_copy(resourcename),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    fn IInputDesktopNamedResourceCursorStatics<
        R,
        F: FnOnce(&IInputDesktopNamedResourceCursorStatics) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            InputDesktopNamedResourceCursor,
            IInputDesktopNamedResourceCursorStatics,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for InputDesktopNamedResourceCursor {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IInputDesktopNamedResourceCursor>();
}
unsafe impl windows_core::Interface for InputDesktopNamedResourceCursor {
    type Vtable = <IInputDesktopNamedResourceCursor as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <IInputDesktopNamedResourceCursor as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for InputDesktopNamedResourceCursor {
    const NAME: &'static str = "Microsoft.UI.Input.InputDesktopNamedResourceCursor";
}
unsafe impl Send for InputDesktopNamedResourceCursor {}
unsafe impl Sync for InputDesktopNamedResourceCursor {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InputDesktopResourceCursor(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    InputDesktopResourceCursor,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(
    InputDesktopResourceCursor,
    super::super::super::Windows::Foundation::IClosable,
    InputCursor
);
impl InputDesktopResourceCursor {
    pub fn Close(&self) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<
            super::super::super::Windows::Foundation::IClosable,
        >(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).Close)(windows_core::Interface::as_raw(this))
                .ok()
        }
    }
    pub fn ModuleName(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ModuleName)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn ResourceId(&self) -> windows_core::Result<u32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ResourceId)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Create(resourceid: u32) -> windows_core::Result<Self> {
        Self::IInputDesktopResourceCursorStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Create)(
                windows_core::Interface::as_raw(this),
                resourceid,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub fn CreateFromModule(
        modulename: &windows_core::HSTRING,
        resourceid: u32,
    ) -> windows_core::Result<Self> {
        Self::IInputDesktopResourceCursorStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateFromModule)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(modulename),
                resourceid,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    fn IInputDesktopResourceCursorStatics<
        R,
        F: FnOnce(&IInputDesktopResourceCursorStatics) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            InputDesktopResourceCursor,
            IInputDesktopResourceCursorStatics,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for InputDesktopResourceCursor {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IInputDesktopResourceCursor>();
}
unsafe impl windows_core::Interface for InputDesktopResourceCursor {
    type Vtable = <IInputDesktopResourceCursor as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IInputDesktopResourceCursor as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for InputDesktopResourceCursor {
    const NAME: &'static str = "Microsoft.UI.Input.InputDesktopResourceCursor";
}
unsafe impl Send for InputDesktopResourceCursor {}
unsafe impl Sync for InputDesktopResourceCursor {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InputFocusController(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    InputFocusController,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(InputFocusController, InputObject);
impl InputFocusController {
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
    pub fn TrySetFocus(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).TrySetFocus)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn GotFocus<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<FocusChangedEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            FocusChangedEventArgs,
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
    pub fn LostFocus<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<FocusChangedEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            FocusChangedEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).LostFocus)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveLostFocus,
            ))
        }
    }
    pub fn DepartFocus<P0>(&self, request: P0) -> windows_core::Result<FocusNavigationResult>
    where
        P0: windows_core::Param<FocusNavigationRequest>,
    {
        let this = &windows_core::Interface::cast::<IInputFocusController2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).DepartFocus)(
                windows_core::Interface::as_raw(this),
                request.param().abi(),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn NavigateFocusRequested<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<FocusNavigationRequestEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<IInputFocusController2>(self)?;
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            FocusNavigationRequestEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).NavigateFocusRequested)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveNavigateFocusRequested,
            ))
        }
    }
    #[cfg(all(feature = "UI_Composition", feature = "UI_Content"))]
    pub fn GetForIsland<P0>(island: P0) -> windows_core::Result<Self>
    where
        P0: windows_core::Param<super::Content::ContentIsland>,
    {
        Self::IInputFocusControllerStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetForIsland)(
                windows_core::Interface::as_raw(this),
                island.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    #[cfg(feature = "UI_Dispatching")]
    pub fn DispatcherQueue(&self) -> windows_core::Result<super::Dispatching::DispatcherQueue> {
        let this = &windows_core::Interface::cast::<IInputObject>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).DispatcherQueue)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    #[cfg(all(feature = "UI_Composition", feature = "UI_Content"))]
    fn IInputFocusControllerStatics<
        R,
        F: FnOnce(&IInputFocusControllerStatics) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            InputFocusController,
            IInputFocusControllerStatics,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for InputFocusController {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IInputFocusController>();
}
unsafe impl windows_core::Interface for InputFocusController {
    type Vtable = <IInputFocusController as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IInputFocusController as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for InputFocusController {
    const NAME: &'static str = "Microsoft.UI.Input.InputFocusController";
}
unsafe impl Send for InputFocusController {}
unsafe impl Sync for InputFocusController {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InputFocusNavigationHost(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    InputFocusNavigationHost,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(InputFocusNavigationHost, InputObject);
impl InputFocusNavigationHost {
    pub fn ContainsFocus(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ContainsFocus)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn NavigateFocus<P0>(&self, request: P0) -> windows_core::Result<FocusNavigationResult>
    where
        P0: windows_core::Param<FocusNavigationRequest>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).NavigateFocus)(
                windows_core::Interface::as_raw(self),
                request.param().abi(),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn DepartFocusRequested<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<FocusNavigationRequestEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            FocusNavigationRequestEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).DepartFocusRequested)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveDepartFocusRequested,
            ))
        }
    }
    #[cfg(feature = "UI_Content")]
    pub fn GetForSiteBridge<P0>(site: P0) -> windows_core::Result<Self>
    where
        P0: windows_core::Param<super::Content::IContentSiteBridge>,
    {
        Self::IInputFocusNavigationHostStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetForSiteBridge)(
                windows_core::Interface::as_raw(this),
                site.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    #[cfg(feature = "UI_Content")]
    pub fn GetForSiteLink<P0>(contentsitelink: P0) -> windows_core::Result<Self>
    where
        P0: windows_core::Param<super::Content::IContentSiteLink>,
    {
        Self::IInputFocusNavigationHostStatics2(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetForSiteLink)(
                windows_core::Interface::as_raw(this),
                contentsitelink.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    #[cfg(feature = "UI_Dispatching")]
    pub fn DispatcherQueue(&self) -> windows_core::Result<super::Dispatching::DispatcherQueue> {
        let this = &windows_core::Interface::cast::<IInputObject>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).DispatcherQueue)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    #[cfg(feature = "UI_Content")]
    fn IInputFocusNavigationHostStatics<
        R,
        F: FnOnce(&IInputFocusNavigationHostStatics) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            InputFocusNavigationHost,
            IInputFocusNavigationHostStatics,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    #[cfg(feature = "UI_Content")]
    fn IInputFocusNavigationHostStatics2<
        R,
        F: FnOnce(&IInputFocusNavigationHostStatics2) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            InputFocusNavigationHost,
            IInputFocusNavigationHostStatics2,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for InputFocusNavigationHost {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IInputFocusNavigationHost>();
}
unsafe impl windows_core::Interface for InputFocusNavigationHost {
    type Vtable = <IInputFocusNavigationHost as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IInputFocusNavigationHost as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for InputFocusNavigationHost {
    const NAME: &'static str = "Microsoft.UI.Input.InputFocusNavigationHost";
}
unsafe impl Send for InputFocusNavigationHost {}
unsafe impl Sync for InputFocusNavigationHost {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InputKeyboardSource(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    InputKeyboardSource,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(InputKeyboardSource, InputObject);
impl InputKeyboardSource {
    #[cfg(feature = "System")]
    pub fn GetCurrentKeyState(
        &self,
        virtualkey: super::super::super::Windows::System::VirtualKey,
    ) -> windows_core::Result<VirtualKeyStates> {
        let this = &windows_core::Interface::cast::<IInputKeyboardSource2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetCurrentKeyState)(
                windows_core::Interface::as_raw(this),
                virtualkey,
                &mut result__,
            )
            .map(|| result__)
        }
    }
    #[cfg(feature = "System")]
    pub fn GetKeyState(
        &self,
        virtualkey: super::super::super::Windows::System::VirtualKey,
    ) -> windows_core::Result<VirtualKeyStates> {
        let this = &windows_core::Interface::cast::<IInputKeyboardSource2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetKeyState)(
                windows_core::Interface::as_raw(this),
                virtualkey,
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn CharacterReceived<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<CharacterReceivedEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<IInputKeyboardSource2>(self)?;
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            CharacterReceivedEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).CharacterReceived)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveCharacterReceived,
            ))
        }
    }
    pub fn ContextMenuKey<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<ContextMenuKeyEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<IInputKeyboardSource2>(self)?;
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            ContextMenuKeyEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).ContextMenuKey)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveContextMenuKey,
            ))
        }
    }
    pub fn KeyDown<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<KeyEventArgs>) + Send + Sync + 'static,
    {
        let this = &windows_core::Interface::cast::<IInputKeyboardSource2>(self)?;
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            KeyEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).KeyDown)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveKeyDown,
            ))
        }
    }
    pub fn KeyUp<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<KeyEventArgs>) + Send + Sync + 'static,
    {
        let this = &windows_core::Interface::cast::<IInputKeyboardSource2>(self)?;
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            KeyEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).KeyUp)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveKeyUp,
            ))
        }
    }
    pub fn SystemKeyDown<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<KeyEventArgs>) + Send + Sync + 'static,
    {
        let this = &windows_core::Interface::cast::<IInputKeyboardSource2>(self)?;
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            KeyEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).SystemKeyDown)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveSystemKeyDown,
            ))
        }
    }
    pub fn SystemKeyUp<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<KeyEventArgs>) + Send + Sync + 'static,
    {
        let this = &windows_core::Interface::cast::<IInputKeyboardSource2>(self)?;
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            KeyEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).SystemKeyUp)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveSystemKeyUp,
            ))
        }
    }
    #[cfg(all(feature = "System", feature = "UI_Core"))]
    pub fn GetKeyStateForCurrentThread(
        virtualkey: super::super::super::Windows::System::VirtualKey,
    ) -> windows_core::Result<super::super::super::Windows::UI::Core::CoreVirtualKeyStates> {
        Self::IInputKeyboardSourceStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetKeyStateForCurrentThread)(
                windows_core::Interface::as_raw(this),
                virtualkey,
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(all(feature = "UI_Composition", feature = "UI_Content"))]
    pub fn GetForIsland<P0>(island: P0) -> windows_core::Result<Self>
    where
        P0: windows_core::Param<super::Content::ContentIsland>,
    {
        Self::IInputKeyboardSourceStatics2(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetForIsland)(
                windows_core::Interface::as_raw(this),
                island.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    #[cfg(feature = "UI_Dispatching")]
    pub fn DispatcherQueue(&self) -> windows_core::Result<super::Dispatching::DispatcherQueue> {
        let this = &windows_core::Interface::cast::<IInputObject>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).DispatcherQueue)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    #[cfg(all(feature = "System", feature = "UI_Core"))]
    fn IInputKeyboardSourceStatics<
        R,
        F: FnOnce(&IInputKeyboardSourceStatics) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            InputKeyboardSource,
            IInputKeyboardSourceStatics,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    #[cfg(all(feature = "UI_Composition", feature = "UI_Content"))]
    fn IInputKeyboardSourceStatics2<
        R,
        F: FnOnce(&IInputKeyboardSourceStatics2) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            InputKeyboardSource,
            IInputKeyboardSourceStatics2,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for InputKeyboardSource {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IInputKeyboardSource>();
}
unsafe impl windows_core::Interface for InputKeyboardSource {
    type Vtable = <IInputKeyboardSource as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IInputKeyboardSource as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for InputKeyboardSource {
    const NAME: &'static str = "Microsoft.UI.Input.InputKeyboardSource";
}
unsafe impl Send for InputKeyboardSource {}
unsafe impl Sync for InputKeyboardSource {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InputLightDismissAction(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    InputLightDismissAction,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(InputLightDismissAction, InputObject);
impl InputLightDismissAction {
    pub fn Dismissed<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<InputLightDismissEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            InputLightDismissEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).Dismissed)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveDismissed,
            ))
        }
    }
    pub fn GetForWindowId(windowid: super::WindowId) -> windows_core::Result<Self> {
        Self::IInputLightDismissActionStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetForWindowId)(
                windows_core::Interface::as_raw(this),
                windowid,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    #[cfg(feature = "UI_Dispatching")]
    pub fn DispatcherQueue(&self) -> windows_core::Result<super::Dispatching::DispatcherQueue> {
        let this = &windows_core::Interface::cast::<IInputObject>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).DispatcherQueue)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    fn IInputLightDismissActionStatics<
        R,
        F: FnOnce(&IInputLightDismissActionStatics) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            InputLightDismissAction,
            IInputLightDismissActionStatics,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for InputLightDismissAction {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IInputLightDismissAction>();
}
unsafe impl windows_core::Interface for InputLightDismissAction {
    type Vtable = <IInputLightDismissAction as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IInputLightDismissAction as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for InputLightDismissAction {
    const NAME: &'static str = "Microsoft.UI.Input.InputLightDismissAction";
}
unsafe impl Send for InputLightDismissAction {}
unsafe impl Sync for InputLightDismissAction {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InputLightDismissEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    InputLightDismissEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for InputLightDismissEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IInputLightDismissEventArgs>();
}
unsafe impl windows_core::Interface for InputLightDismissEventArgs {
    type Vtable = <IInputLightDismissEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IInputLightDismissEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for InputLightDismissEventArgs {
    const NAME: &'static str = "Microsoft.UI.Input.InputLightDismissEventArgs";
}
unsafe impl Send for InputLightDismissEventArgs {}
unsafe impl Sync for InputLightDismissEventArgs {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InputNonClientPointerSource(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    InputNonClientPointerSource,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl InputNonClientPointerSource {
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
    pub fn ClearAllRegionRects(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).ClearAllRegionRects)(
                windows_core::Interface::as_raw(self),
            )
            .ok()
        }
    }
    pub fn ClearRegionRects(&self, region: NonClientRegionKind) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).ClearRegionRects)(
                windows_core::Interface::as_raw(self),
                region,
            )
            .ok()
        }
    }
    #[cfg(feature = "Graphics")]
    pub fn GetRegionRects(
        &self,
        region: NonClientRegionKind,
    ) -> windows_core::Result<windows_core::Array<super::super::super::Windows::Graphics::RectInt32>>
    {
        unsafe {
            let mut result__ = core::ptr::null_mut();
            let mut result_size__ = 0;
            (windows_core::Interface::vtable (self) . GetRegionRects) (windows_core::Interface::as_raw (self) , region , & mut result_size__ , & mut result__) . map (|| windows_core::Array::< super::super::super::Windows::Graphics::RectInt32 >::from_raw_parts (result__ . cast () , result_size__))
        }
    }
    #[cfg(feature = "Graphics")]
    pub fn SetRegionRects(
        &self,
        region: NonClientRegionKind,
        rects: &[super::super::super::Windows::Graphics::RectInt32],
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetRegionRects)(
                windows_core::Interface::as_raw(self),
                region,
                rects.len().try_into().unwrap(),
                rects.as_ptr(),
            )
            .ok()
        }
    }
    pub fn CaptionTapped<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<NonClientCaptionTappedEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            NonClientCaptionTappedEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).CaptionTapped)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveCaptionTapped,
            ))
        }
    }
    pub fn PointerEntered<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<NonClientPointerEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            NonClientPointerEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).PointerEntered)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemovePointerEntered,
            ))
        }
    }
    pub fn PointerExited<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<NonClientPointerEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            NonClientPointerEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).PointerExited)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemovePointerExited,
            ))
        }
    }
    pub fn PointerMoved<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<NonClientPointerEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            NonClientPointerEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).PointerMoved)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemovePointerMoved,
            ))
        }
    }
    pub fn PointerPressed<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<NonClientPointerEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            NonClientPointerEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).PointerPressed)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemovePointerPressed,
            ))
        }
    }
    pub fn PointerReleased<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<NonClientPointerEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            NonClientPointerEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).PointerReleased)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemovePointerReleased,
            ))
        }
    }
    pub fn RegionsChanged<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<NonClientRegionsChangedEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            NonClientRegionsChangedEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).RegionsChanged)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveRegionsChanged,
            ))
        }
    }
    pub fn EnteringMoveSize<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<EnteringMoveSizeEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<IInputNonClientPointerSource2>(self)?;
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            EnteringMoveSizeEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).EnteringMoveSize)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveEnteringMoveSize,
            ))
        }
    }
    pub fn EnteredMoveSize<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<EnteredMoveSizeEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<IInputNonClientPointerSource2>(self)?;
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            EnteredMoveSizeEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).EnteredMoveSize)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveEnteredMoveSize,
            ))
        }
    }
    pub fn WindowRectChanging<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<WindowRectChangingEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<IInputNonClientPointerSource2>(self)?;
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            WindowRectChangingEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).WindowRectChanging)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveWindowRectChanging,
            ))
        }
    }
    pub fn WindowRectChanged<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<WindowRectChangedEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<IInputNonClientPointerSource2>(self)?;
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            WindowRectChangedEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).WindowRectChanged)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveWindowRectChanged,
            ))
        }
    }
    pub fn ExitedMoveSize<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<ExitedMoveSizeEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<IInputNonClientPointerSource2>(self)?;
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            ExitedMoveSizeEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).ExitedMoveSize)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveExitedMoveSize,
            ))
        }
    }
    pub fn GetForWindowId(windowid: super::WindowId) -> windows_core::Result<Self> {
        Self::IInputNonClientPointerSourceStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetForWindowId)(
                windows_core::Interface::as_raw(this),
                windowid,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    fn IInputNonClientPointerSourceStatics<
        R,
        F: FnOnce(&IInputNonClientPointerSourceStatics) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            InputNonClientPointerSource,
            IInputNonClientPointerSourceStatics,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for InputNonClientPointerSource {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IInputNonClientPointerSource>();
}
unsafe impl windows_core::Interface for InputNonClientPointerSource {
    type Vtable = <IInputNonClientPointerSource as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IInputNonClientPointerSource as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for InputNonClientPointerSource {
    const NAME: &'static str = "Microsoft.UI.Input.InputNonClientPointerSource";
}
unsafe impl Send for InputNonClientPointerSource {}
unsafe impl Sync for InputNonClientPointerSource {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InputObject(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    InputObject,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl InputObject {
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
}
impl windows_core::RuntimeType for InputObject {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IInputObject>();
}
unsafe impl windows_core::Interface for InputObject {
    type Vtable = <IInputObject as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IInputObject as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for InputObject {
    const NAME: &'static str = "Microsoft.UI.Input.InputObject";
}
unsafe impl Send for InputObject {}
unsafe impl Sync for InputObject {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InputPointerSource(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    InputPointerSource,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(InputPointerSource, InputObject);
impl InputPointerSource {
    #[cfg(feature = "UI_Dispatching")]
    pub fn DispatcherQueue(&self) -> windows_core::Result<super::Dispatching::DispatcherQueue> {
        let this = &windows_core::Interface::cast::<IInputObject>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).DispatcherQueue)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Cursor(&self) -> windows_core::Result<InputCursor> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Cursor)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn SetCursor<P0>(&self, value: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<InputCursor>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetCursor)(
                windows_core::Interface::as_raw(self),
                value.param().abi(),
            )
            .ok()
        }
    }
    pub fn DeviceKinds(&self) -> windows_core::Result<InputPointerSourceDeviceKinds> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DeviceKinds)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn PointerCaptureLost<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<PointerEventArgs>) + Send + Sync + 'static,
    {
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            PointerEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).PointerCaptureLost)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemovePointerCaptureLost,
            ))
        }
    }
    pub fn PointerEntered<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<PointerEventArgs>) + Send + Sync + 'static,
    {
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            PointerEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).PointerEntered)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemovePointerEntered,
            ))
        }
    }
    pub fn PointerExited<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<PointerEventArgs>) + Send + Sync + 'static,
    {
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            PointerEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).PointerExited)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemovePointerExited,
            ))
        }
    }
    pub fn PointerMoved<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<PointerEventArgs>) + Send + Sync + 'static,
    {
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            PointerEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).PointerMoved)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemovePointerMoved,
            ))
        }
    }
    pub fn PointerPressed<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<PointerEventArgs>) + Send + Sync + 'static,
    {
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            PointerEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).PointerPressed)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemovePointerPressed,
            ))
        }
    }
    pub fn PointerReleased<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<PointerEventArgs>) + Send + Sync + 'static,
    {
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            PointerEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).PointerReleased)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemovePointerReleased,
            ))
        }
    }
    pub fn PointerRoutedAway<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<PointerEventArgs>) + Send + Sync + 'static,
    {
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            PointerEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).PointerRoutedAway)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemovePointerRoutedAway,
            ))
        }
    }
    pub fn PointerRoutedReleased<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<PointerEventArgs>) + Send + Sync + 'static,
    {
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            PointerEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).PointerRoutedReleased)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemovePointerRoutedReleased,
            ))
        }
    }
    pub fn PointerRoutedTo<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<PointerEventArgs>) + Send + Sync + 'static,
    {
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            PointerEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).PointerRoutedTo)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemovePointerRoutedTo,
            ))
        }
    }
    pub fn PointerWheelChanged<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<PointerEventArgs>) + Send + Sync + 'static,
    {
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            PointerEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).PointerWheelChanged)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemovePointerWheelChanged,
            ))
        }
    }
    #[cfg(all(feature = "UI_Composition", feature = "UI_Content"))]
    pub fn GetForIsland<P0>(island: P0) -> windows_core::Result<Self>
    where
        P0: windows_core::Param<super::Content::ContentIsland>,
    {
        Self::IInputPointerSourceStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetForIsland)(
                windows_core::Interface::as_raw(this),
                island.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    #[cfg(all(feature = "UI_Composition", feature = "UI_Content"))]
    fn IInputPointerSourceStatics<
        R,
        F: FnOnce(&IInputPointerSourceStatics) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            InputPointerSource,
            IInputPointerSourceStatics,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for InputPointerSource {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IInputPointerSource>();
}
unsafe impl windows_core::Interface for InputPointerSource {
    type Vtable = <IInputPointerSource as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IInputPointerSource as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for InputPointerSource {
    const NAME: &'static str = "Microsoft.UI.Input.InputPointerSource";
}
unsafe impl Send for InputPointerSource {}
unsafe impl Sync for InputPointerSource {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct InputPointerSourceDeviceKinds(pub u32);
impl InputPointerSourceDeviceKinds {
    pub const None: Self = Self(0);
    pub const Touch: Self = Self(1);
    pub const Pen: Self = Self(2);
    pub const Mouse: Self = Self(4);
}
impl windows_core::imp::TypeKind for InputPointerSourceDeviceKinds {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for InputPointerSourceDeviceKinds {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.UI.Input.InputPointerSourceDeviceKinds;u4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.UI.Input.InputPointerSourceDeviceKinds",
    );
}
impl InputPointerSourceDeviceKinds {
    pub const fn contains(&self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }
}
impl core::ops::BitOr for InputPointerSourceDeviceKinds {
    type Output = Self;
    fn bitor(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}
impl core::ops::BitAnd for InputPointerSourceDeviceKinds {
    type Output = Self;
    fn bitand(self, other: Self) -> Self {
        Self(self.0 & other.0)
    }
}
impl core::ops::BitOrAssign for InputPointerSourceDeviceKinds {
    fn bitor_assign(&mut self, other: Self) {
        self.0.bitor_assign(other.0);
    }
}
impl core::ops::BitAndAssign for InputPointerSourceDeviceKinds {
    fn bitand_assign(&mut self, other: Self) {
        self.0.bitand_assign(other.0);
    }
}
impl core::ops::Not for InputPointerSourceDeviceKinds {
    type Output = Self;
    fn not(self) -> Self {
        Self(self.0.not())
    }
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InputPreTranslateKeyboardSource(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    InputPreTranslateKeyboardSource,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(InputPreTranslateKeyboardSource, InputObject);
impl InputPreTranslateKeyboardSource {
    #[cfg(feature = "UI_Dispatching")]
    pub fn DispatcherQueue(&self) -> windows_core::Result<super::Dispatching::DispatcherQueue> {
        let this = &windows_core::Interface::cast::<IInputObject>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).DispatcherQueue)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    #[cfg(all(feature = "UI_Composition", feature = "UI_Content"))]
    pub fn GetForIsland<P0>(island: P0) -> windows_core::Result<Self>
    where
        P0: windows_core::Param<super::Content::ContentIsland>,
    {
        Self::IInputPreTranslateKeyboardSourceStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetForIsland)(
                windows_core::Interface::as_raw(this),
                island.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    #[cfg(all(feature = "UI_Composition", feature = "UI_Content"))]
    fn IInputPreTranslateKeyboardSourceStatics<
        R,
        F: FnOnce(&IInputPreTranslateKeyboardSourceStatics) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            InputPreTranslateKeyboardSource,
            IInputPreTranslateKeyboardSourceStatics,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for InputPreTranslateKeyboardSource {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IInputPreTranslateKeyboardSource>();
}
unsafe impl windows_core::Interface for InputPreTranslateKeyboardSource {
    type Vtable = <IInputPreTranslateKeyboardSource as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <IInputPreTranslateKeyboardSource as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for InputPreTranslateKeyboardSource {
    const NAME: &'static str = "Microsoft.UI.Input.InputPreTranslateKeyboardSource";
}
unsafe impl Send for InputPreTranslateKeyboardSource {}
unsafe impl Sync for InputPreTranslateKeyboardSource {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InputSystemCursor(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    InputSystemCursor,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(
    InputSystemCursor,
    super::super::super::Windows::Foundation::IClosable,
    InputCursor
);
impl InputSystemCursor {
    pub fn Close(&self) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<
            super::super::super::Windows::Foundation::IClosable,
        >(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).Close)(windows_core::Interface::as_raw(this))
                .ok()
        }
    }
    pub fn CursorShape(&self) -> windows_core::Result<InputSystemCursorShape> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CursorShape)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Create(r#type: InputSystemCursorShape) -> windows_core::Result<Self> {
        Self::IInputSystemCursorStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Create)(
                windows_core::Interface::as_raw(this),
                r#type,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    fn IInputSystemCursorStatics<
        R,
        F: FnOnce(&IInputSystemCursorStatics) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            InputSystemCursor,
            IInputSystemCursorStatics,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for InputSystemCursor {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IInputSystemCursor>();
}
unsafe impl windows_core::Interface for InputSystemCursor {
    type Vtable = <IInputSystemCursor as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IInputSystemCursor as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for InputSystemCursor {
    const NAME: &'static str = "Microsoft.UI.Input.InputSystemCursor";
}
unsafe impl Send for InputSystemCursor {}
unsafe impl Sync for InputSystemCursor {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct InputSystemCursorShape(pub i32);
impl InputSystemCursorShape {
    pub const Arrow: Self = Self(0);
    pub const Cross: Self = Self(1);
    pub const Hand: Self = Self(3);
    pub const Help: Self = Self(4);
    pub const IBeam: Self = Self(5);
    pub const SizeAll: Self = Self(6);
    pub const SizeNortheastSouthwest: Self = Self(7);
    pub const SizeNorthSouth: Self = Self(8);
    pub const SizeNorthwestSoutheast: Self = Self(9);
    pub const SizeWestEast: Self = Self(10);
    pub const UniversalNo: Self = Self(11);
    pub const UpArrow: Self = Self(12);
    pub const Wait: Self = Self(13);
    pub const Pin: Self = Self(14);
    pub const Person: Self = Self(15);
    pub const AppStarting: Self = Self(16);
}
impl windows_core::imp::TypeKind for InputSystemCursorShape {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for InputSystemCursorShape {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.UI.Input.InputSystemCursorShape;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"Microsoft.UI.Input.InputSystemCursorShape");
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct KeyEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    KeyEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl KeyEventArgs {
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
    pub fn KeyStatus(&self) -> windows_core::Result<PhysicalKeyStatus> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).KeyStatus)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Timestamp(&self) -> windows_core::Result<u64> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Timestamp)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    #[cfg(feature = "System")]
    pub fn VirtualKey(
        &self,
    ) -> windows_core::Result<super::super::super::Windows::System::VirtualKey> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).VirtualKey)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
impl windows_core::RuntimeType for KeyEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IKeyEventArgs>();
}
unsafe impl windows_core::Interface for KeyEventArgs {
    type Vtable = <IKeyEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IKeyEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for KeyEventArgs {
    const NAME: &'static str = "Microsoft.UI.Input.KeyEventArgs";
}
unsafe impl Send for KeyEventArgs {}
unsafe impl Sync for KeyEventArgs {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ManipulationCompletedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    ManipulationCompletedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl ManipulationCompletedEventArgs {
    pub fn Cumulative(&self) -> windows_core::Result<ManipulationDelta> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Cumulative)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn PointerDeviceType(&self) -> windows_core::Result<PointerDeviceType> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PointerDeviceType)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Position(
        &self,
    ) -> windows_core::Result<super::super::super::Windows::Foundation::Point> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Position)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Velocities(&self) -> windows_core::Result<ManipulationVelocities> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Velocities)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
impl windows_core::RuntimeType for ManipulationCompletedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IManipulationCompletedEventArgs>();
}
unsafe impl windows_core::Interface for ManipulationCompletedEventArgs {
    type Vtable = <IManipulationCompletedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <IManipulationCompletedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for ManipulationCompletedEventArgs {
    const NAME: &'static str = "Microsoft.UI.Input.ManipulationCompletedEventArgs";
}
unsafe impl Send for ManipulationCompletedEventArgs {}
unsafe impl Sync for ManipulationCompletedEventArgs {}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ManipulationDelta {
    pub Translation: super::super::super::Windows::Foundation::Point,
    pub Scale: f32,
    pub Rotation: f32,
    pub Expansion: f32,
}
impl windows_core::imp::TypeKind for ManipulationDelta {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for ManipulationDelta {
    const SIGNATURE : windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice (b"struct(Microsoft.UI.Input.ManipulationDelta;struct(Windows.Foundation.Point;f4;f4);f4;f4;f4)") ;
    const NAME: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"Microsoft.UI.Input.ManipulationDelta");
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ManipulationInertiaStartingEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    ManipulationInertiaStartingEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl ManipulationInertiaStartingEventArgs {
    pub fn Cumulative(&self) -> windows_core::Result<ManipulationDelta> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Cumulative)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Delta(&self) -> windows_core::Result<ManipulationDelta> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Delta)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn PointerDeviceType(&self) -> windows_core::Result<PointerDeviceType> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PointerDeviceType)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Position(
        &self,
    ) -> windows_core::Result<super::super::super::Windows::Foundation::Point> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Position)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Velocities(&self) -> windows_core::Result<ManipulationVelocities> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Velocities)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
impl windows_core::RuntimeType for ManipulationInertiaStartingEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IManipulationInertiaStartingEventArgs>();
}
unsafe impl windows_core::Interface for ManipulationInertiaStartingEventArgs {
    type Vtable = <IManipulationInertiaStartingEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <IManipulationInertiaStartingEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for ManipulationInertiaStartingEventArgs {
    const NAME: &'static str = "Microsoft.UI.Input.ManipulationInertiaStartingEventArgs";
}
unsafe impl Send for ManipulationInertiaStartingEventArgs {}
unsafe impl Sync for ManipulationInertiaStartingEventArgs {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ManipulationStartedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    ManipulationStartedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl ManipulationStartedEventArgs {
    pub fn Cumulative(&self) -> windows_core::Result<ManipulationDelta> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Cumulative)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn PointerDeviceType(&self) -> windows_core::Result<PointerDeviceType> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PointerDeviceType)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Position(
        &self,
    ) -> windows_core::Result<super::super::super::Windows::Foundation::Point> {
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
impl windows_core::RuntimeType for ManipulationStartedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IManipulationStartedEventArgs>();
}
unsafe impl windows_core::Interface for ManipulationStartedEventArgs {
    type Vtable = <IManipulationStartedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IManipulationStartedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for ManipulationStartedEventArgs {
    const NAME: &'static str = "Microsoft.UI.Input.ManipulationStartedEventArgs";
}
unsafe impl Send for ManipulationStartedEventArgs {}
unsafe impl Sync for ManipulationStartedEventArgs {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ManipulationUpdatedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    ManipulationUpdatedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl ManipulationUpdatedEventArgs {
    pub fn Cumulative(&self) -> windows_core::Result<ManipulationDelta> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Cumulative)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Delta(&self) -> windows_core::Result<ManipulationDelta> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Delta)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn PointerDeviceType(&self) -> windows_core::Result<PointerDeviceType> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PointerDeviceType)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Position(
        &self,
    ) -> windows_core::Result<super::super::super::Windows::Foundation::Point> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Position)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Velocities(&self) -> windows_core::Result<ManipulationVelocities> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Velocities)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
impl windows_core::RuntimeType for ManipulationUpdatedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IManipulationUpdatedEventArgs>();
}
unsafe impl windows_core::Interface for ManipulationUpdatedEventArgs {
    type Vtable = <IManipulationUpdatedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IManipulationUpdatedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for ManipulationUpdatedEventArgs {
    const NAME: &'static str = "Microsoft.UI.Input.ManipulationUpdatedEventArgs";
}
unsafe impl Send for ManipulationUpdatedEventArgs {}
unsafe impl Sync for ManipulationUpdatedEventArgs {}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ManipulationVelocities {
    pub Linear: super::super::super::Windows::Foundation::Point,
    pub Angular: f32,
    pub Expansion: f32,
}
impl windows_core::imp::TypeKind for ManipulationVelocities {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for ManipulationVelocities {
    const SIGNATURE : windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice (b"struct(Microsoft.UI.Input.ManipulationVelocities;struct(Windows.Foundation.Point;f4;f4);f4;f4)") ;
    const NAME: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"Microsoft.UI.Input.ManipulationVelocities");
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MouseWheelParameters(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    MouseWheelParameters,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl MouseWheelParameters {
    pub fn CharTranslation(
        &self,
    ) -> windows_core::Result<super::super::super::Windows::Foundation::Point> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CharTranslation)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetCharTranslation(
        &self,
        value: super::super::super::Windows::Foundation::Point,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetCharTranslation)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn DeltaScale(&self) -> windows_core::Result<f32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DeltaScale)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetDeltaScale(&self, value: f32) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetDeltaScale)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn DeltaRotationAngle(&self) -> windows_core::Result<f32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DeltaRotationAngle)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetDeltaRotationAngle(&self, value: f32) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetDeltaRotationAngle)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn PageTranslation(
        &self,
    ) -> windows_core::Result<super::super::super::Windows::Foundation::Point> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PageTranslation)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetPageTranslation(
        &self,
        value: super::super::super::Windows::Foundation::Point,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetPageTranslation)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
}
impl windows_core::RuntimeType for MouseWheelParameters {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IMouseWheelParameters>();
}
unsafe impl windows_core::Interface for MouseWheelParameters {
    type Vtable = <IMouseWheelParameters as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IMouseWheelParameters as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for MouseWheelParameters {
    const NAME: &'static str = "Microsoft.UI.Input.MouseWheelParameters";
}
unsafe impl Send for MouseWheelParameters {}
unsafe impl Sync for MouseWheelParameters {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct MoveSizeOperation(pub i32);
impl MoveSizeOperation {
    pub const Move: Self = Self(0);
    pub const SizeBottom: Self = Self(1);
    pub const SizeBottomLeft: Self = Self(2);
    pub const SizeBottomRight: Self = Self(3);
    pub const SizeLeft: Self = Self(4);
    pub const SizeRight: Self = Self(5);
    pub const SizeTop: Self = Self(6);
    pub const SizeTopLeft: Self = Self(7);
    pub const SizeTopRight: Self = Self(8);
}
impl windows_core::imp::TypeKind for MoveSizeOperation {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for MoveSizeOperation {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.UI.Input.MoveSizeOperation;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"Microsoft.UI.Input.MoveSizeOperation");
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NonClientCaptionTappedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    NonClientCaptionTappedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl NonClientCaptionTappedEventArgs {
    pub fn Point(&self) -> windows_core::Result<super::super::super::Windows::Foundation::Point> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Point)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn PointerDeviceType(&self) -> windows_core::Result<PointerDeviceType> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PointerDeviceType)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
impl windows_core::RuntimeType for NonClientCaptionTappedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, INonClientCaptionTappedEventArgs>();
}
unsafe impl windows_core::Interface for NonClientCaptionTappedEventArgs {
    type Vtable = <INonClientCaptionTappedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <INonClientCaptionTappedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for NonClientCaptionTappedEventArgs {
    const NAME: &'static str = "Microsoft.UI.Input.NonClientCaptionTappedEventArgs";
}
unsafe impl Send for NonClientCaptionTappedEventArgs {}
unsafe impl Sync for NonClientCaptionTappedEventArgs {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NonClientPointerEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    NonClientPointerEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl NonClientPointerEventArgs {
    pub fn Point(&self) -> windows_core::Result<super::super::super::Windows::Foundation::Point> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Point)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn PointerDeviceType(&self) -> windows_core::Result<PointerDeviceType> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PointerDeviceType)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn RegionKind(&self) -> windows_core::Result<NonClientRegionKind> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).RegionKind)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn IsPointInRegion(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsPointInRegion)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
impl windows_core::RuntimeType for NonClientPointerEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, INonClientPointerEventArgs>();
}
unsafe impl windows_core::Interface for NonClientPointerEventArgs {
    type Vtable = <INonClientPointerEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <INonClientPointerEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for NonClientPointerEventArgs {
    const NAME: &'static str = "Microsoft.UI.Input.NonClientPointerEventArgs";
}
unsafe impl Send for NonClientPointerEventArgs {}
unsafe impl Sync for NonClientPointerEventArgs {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct NonClientRegionKind(pub i32);
impl NonClientRegionKind {
    pub const Close: Self = Self(0);
    pub const Maximize: Self = Self(1);
    pub const Minimize: Self = Self(2);
    pub const Icon: Self = Self(3);
    pub const Caption: Self = Self(4);
    pub const TopBorder: Self = Self(5);
    pub const LeftBorder: Self = Self(6);
    pub const BottomBorder: Self = Self(7);
    pub const RightBorder: Self = Self(8);
    pub const Passthrough: Self = Self(9);
}
impl windows_core::imp::TypeKind for NonClientRegionKind {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for NonClientRegionKind {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.UI.Input.NonClientRegionKind;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"Microsoft.UI.Input.NonClientRegionKind");
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NonClientRegionsChangedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    NonClientRegionsChangedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl NonClientRegionsChangedEventArgs {
    pub fn ChangedRegions(&self) -> windows_core::Result<windows_core::Array<NonClientRegionKind>> {
        unsafe {
            let mut result__ = core::ptr::null_mut();
            let mut result_size__ = 0;
            (windows_core::Interface::vtable(self).ChangedRegions)(
                windows_core::Interface::as_raw(self),
                &mut result_size__,
                &mut result__,
            )
            .map(|| {
                windows_core::Array::<NonClientRegionKind>::from_raw_parts(
                    result__.cast(),
                    result_size__,
                )
            })
        }
    }
}
impl windows_core::RuntimeType for NonClientRegionsChangedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, INonClientRegionsChangedEventArgs>();
}
unsafe impl windows_core::Interface for NonClientRegionsChangedEventArgs {
    type Vtable = <INonClientRegionsChangedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <INonClientRegionsChangedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for NonClientRegionsChangedEventArgs {
    const NAME: &'static str = "Microsoft.UI.Input.NonClientRegionsChangedEventArgs";
}
unsafe impl Send for NonClientRegionsChangedEventArgs {}
unsafe impl Sync for NonClientRegionsChangedEventArgs {}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct PhysicalKeyStatus {
    pub RepeatCount: u32,
    pub ScanCode: u32,
    pub IsExtendedKey: bool,
    pub IsMenuKeyDown: bool,
    pub WasKeyDown: bool,
    pub IsKeyReleased: bool,
}
impl windows_core::imp::TypeKind for PhysicalKeyStatus {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for PhysicalKeyStatus {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"struct(Microsoft.UI.Input.PhysicalKeyStatus;u4;u4;b1;b1;b1;b1)",
    );
    const NAME: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"Microsoft.UI.Input.PhysicalKeyStatus");
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct PointerDeviceType(pub i32);
impl PointerDeviceType {
    pub const Touch: Self = Self(0);
    pub const Pen: Self = Self(1);
    pub const Mouse: Self = Self(2);
    pub const Touchpad: Self = Self(3);
}
impl windows_core::imp::TypeKind for PointerDeviceType {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for PointerDeviceType {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.UI.Input.PointerDeviceType;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"Microsoft.UI.Input.PointerDeviceType");
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PointerEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    PointerEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl PointerEventArgs {
    pub fn CurrentPoint(&self) -> windows_core::Result<PointerPoint> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CurrentPoint)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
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
    #[cfg(feature = "System")]
    pub fn KeyModifiers(
        &self,
    ) -> windows_core::Result<super::super::super::Windows::System::VirtualKeyModifiers> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).KeyModifiers)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn GetIntermediatePoints(
        &self,
    ) -> windows_core::Result<windows_collections::IVector<PointerPoint>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetIntermediatePoints)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn GetIntermediateTransformedPoints<P0>(
        &self,
        transform: P0,
    ) -> windows_core::Result<windows_collections::IVector<PointerPoint>>
    where
        P0: windows_core::Param<IPointerPointTransform>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetIntermediateTransformedPoints)(
                windows_core::Interface::as_raw(self),
                transform.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
impl windows_core::RuntimeType for PointerEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IPointerEventArgs>();
}
unsafe impl windows_core::Interface for PointerEventArgs {
    type Vtable = <IPointerEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IPointerEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for PointerEventArgs {
    const NAME: &'static str = "Microsoft.UI.Input.PointerEventArgs";
}
unsafe impl Send for PointerEventArgs {}
unsafe impl Sync for PointerEventArgs {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PointerPoint(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    PointerPoint,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl PointerPoint {
    pub fn FrameId(&self) -> windows_core::Result<u32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).FrameId)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn IsInContact(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsInContact)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn PointerDeviceType(&self) -> windows_core::Result<PointerDeviceType> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PointerDeviceType)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn PointerId(&self) -> windows_core::Result<u32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PointerId)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Position(
        &self,
    ) -> windows_core::Result<super::super::super::Windows::Foundation::Point> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Position)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Properties(&self) -> windows_core::Result<PointerPointProperties> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Properties)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Timestamp(&self) -> windows_core::Result<u64> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Timestamp)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn GetTransformedPoint<P0>(&self, transform: P0) -> windows_core::Result<Self>
    where
        P0: windows_core::Param<IPointerPointTransform>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetTransformedPoint)(
                windows_core::Interface::as_raw(self),
                transform.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
impl windows_core::RuntimeType for PointerPoint {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IPointerPoint>();
}
unsafe impl windows_core::Interface for PointerPoint {
    type Vtable = <IPointerPoint as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IPointerPoint as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for PointerPoint {
    const NAME: &'static str = "Microsoft.UI.Input.PointerPoint";
}
unsafe impl Send for PointerPoint {}
unsafe impl Sync for PointerPoint {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PointerPointProperties(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    PointerPointProperties,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl PointerPointProperties {
    pub fn ContactRect(
        &self,
    ) -> windows_core::Result<super::super::super::Windows::Foundation::Rect> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ContactRect)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn IsBarrelButtonPressed(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsBarrelButtonPressed)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn IsCanceled(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsCanceled)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn IsEraser(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsEraser)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn IsHorizontalMouseWheel(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsHorizontalMouseWheel)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn IsInRange(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsInRange)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn IsInverted(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsInverted)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn IsLeftButtonPressed(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsLeftButtonPressed)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn IsMiddleButtonPressed(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsMiddleButtonPressed)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn IsPrimary(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsPrimary)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn IsRightButtonPressed(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsRightButtonPressed)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn IsXButton1Pressed(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsXButton1Pressed)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn IsXButton2Pressed(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsXButton2Pressed)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn MouseWheelDelta(&self) -> windows_core::Result<i32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).MouseWheelDelta)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Orientation(&self) -> windows_core::Result<f32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Orientation)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn PointerUpdateKind(&self) -> windows_core::Result<PointerUpdateKind> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PointerUpdateKind)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Pressure(&self) -> windows_core::Result<f32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Pressure)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn TouchConfidence(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).TouchConfidence)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Twist(&self) -> windows_core::Result<f32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Twist)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn XTilt(&self) -> windows_core::Result<f32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).XTilt)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn YTilt(&self) -> windows_core::Result<f32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).YTilt)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
impl windows_core::RuntimeType for PointerPointProperties {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IPointerPointProperties>();
}
unsafe impl windows_core::Interface for PointerPointProperties {
    type Vtable = <IPointerPointProperties as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IPointerPointProperties as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for PointerPointProperties {
    const NAME: &'static str = "Microsoft.UI.Input.PointerPointProperties";
}
unsafe impl Send for PointerPointProperties {}
unsafe impl Sync for PointerPointProperties {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PointerPredictor(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    PointerPredictor,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(
    PointerPredictor,
    super::super::super::Windows::Foundation::IClosable
);
impl PointerPredictor {
    pub fn Close(&self) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<
            super::super::super::Windows::Foundation::IClosable,
        >(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).Close)(windows_core::Interface::as_raw(this))
                .ok()
        }
    }
    pub fn PredictionTime(&self) -> windows_core::Result<windows_time::TimeSpan> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PredictionTime)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetPredictionTime(&self, value: windows_time::TimeSpan) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetPredictionTime)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn GetPredictedPoints<P0>(
        &self,
        point: P0,
    ) -> windows_core::Result<windows_core::Array<PointerPoint>>
    where
        P0: windows_core::Param<PointerPoint>,
    {
        unsafe {
            let mut result__ = core::ptr::null_mut();
            let mut result_size__ = 0;
            (windows_core::Interface::vtable(self).GetPredictedPoints)(
                windows_core::Interface::as_raw(self),
                point.param().abi(),
                &mut result_size__,
                &mut result__,
            )
            .map(|| {
                windows_core::Array::<PointerPoint>::from_raw_parts(result__.cast(), result_size__)
            })
        }
    }
    pub fn CreateForInputPointerSource<P0>(inputpointersource: P0) -> windows_core::Result<Self>
    where
        P0: windows_core::Param<InputPointerSource>,
    {
        Self::IPointerPredictorStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateForInputPointerSource)(
                windows_core::Interface::as_raw(this),
                inputpointersource.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    fn IPointerPredictorStatics<
        R,
        F: FnOnce(&IPointerPredictorStatics) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<PointerPredictor, IPointerPredictorStatics> =
            windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for PointerPredictor {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IPointerPredictor>();
}
unsafe impl windows_core::Interface for PointerPredictor {
    type Vtable = <IPointerPredictor as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IPointerPredictor as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for PointerPredictor {
    const NAME: &'static str = "Microsoft.UI.Input.PointerPredictor";
}
unsafe impl Send for PointerPredictor {}
unsafe impl Sync for PointerPredictor {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct PointerUpdateKind(pub i32);
impl PointerUpdateKind {
    pub const Other: Self = Self(0);
    pub const LeftButtonPressed: Self = Self(1);
    pub const LeftButtonReleased: Self = Self(2);
    pub const RightButtonPressed: Self = Self(3);
    pub const RightButtonReleased: Self = Self(4);
    pub const MiddleButtonPressed: Self = Self(5);
    pub const MiddleButtonReleased: Self = Self(6);
    pub const XButton1Pressed: Self = Self(7);
    pub const XButton1Released: Self = Self(8);
    pub const XButton2Pressed: Self = Self(9);
    pub const XButton2Released: Self = Self(10);
}
impl windows_core::imp::TypeKind for PointerUpdateKind {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for PointerUpdateKind {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.UI.Input.PointerUpdateKind;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"Microsoft.UI.Input.PointerUpdateKind");
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RightTappedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    RightTappedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl RightTappedEventArgs {
    pub fn PointerDeviceType(&self) -> windows_core::Result<PointerDeviceType> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PointerDeviceType)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Position(
        &self,
    ) -> windows_core::Result<super::super::super::Windows::Foundation::Point> {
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
impl windows_core::RuntimeType for RightTappedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IRightTappedEventArgs>();
}
unsafe impl windows_core::Interface for RightTappedEventArgs {
    type Vtable = <IRightTappedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IRightTappedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for RightTappedEventArgs {
    const NAME: &'static str = "Microsoft.UI.Input.RightTappedEventArgs";
}
unsafe impl Send for RightTappedEventArgs {}
unsafe impl Sync for RightTappedEventArgs {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TappedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    TappedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl TappedEventArgs {
    pub fn PointerDeviceType(&self) -> windows_core::Result<PointerDeviceType> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PointerDeviceType)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Position(
        &self,
    ) -> windows_core::Result<super::super::super::Windows::Foundation::Point> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Position)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn TapCount(&self) -> windows_core::Result<u32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).TapCount)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
impl windows_core::RuntimeType for TappedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ITappedEventArgs>();
}
unsafe impl windows_core::Interface for TappedEventArgs {
    type Vtable = <ITappedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ITappedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for TappedEventArgs {
    const NAME: &'static str = "Microsoft.UI.Input.TappedEventArgs";
}
unsafe impl Send for TappedEventArgs {}
unsafe impl Sync for TappedEventArgs {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct VirtualKeyStates(pub u32);
impl VirtualKeyStates {
    pub const None: Self = Self(0);
    pub const Down: Self = Self(1);
    pub const Locked: Self = Self(2);
}
impl windows_core::imp::TypeKind for VirtualKeyStates {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for VirtualKeyStates {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"enum(Microsoft.UI.Input.VirtualKeyStates;u4)");
    const NAME: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"Microsoft.UI.Input.VirtualKeyStates");
}
impl VirtualKeyStates {
    pub const fn contains(&self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }
}
impl core::ops::BitOr for VirtualKeyStates {
    type Output = Self;
    fn bitor(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}
impl core::ops::BitAnd for VirtualKeyStates {
    type Output = Self;
    fn bitand(self, other: Self) -> Self {
        Self(self.0 & other.0)
    }
}
impl core::ops::BitOrAssign for VirtualKeyStates {
    fn bitor_assign(&mut self, other: Self) {
        self.0.bitor_assign(other.0);
    }
}
impl core::ops::BitAndAssign for VirtualKeyStates {
    fn bitand_assign(&mut self, other: Self) {
        self.0.bitand_assign(other.0);
    }
}
impl core::ops::Not for VirtualKeyStates {
    type Output = Self;
    fn not(self) -> Self {
        Self(self.0.not())
    }
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WindowRectChangedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    WindowRectChangedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl WindowRectChangedEventArgs {
    #[cfg(feature = "Graphics")]
    pub fn PointerScreenPoint(
        &self,
    ) -> windows_core::Result<super::super::super::Windows::Graphics::PointInt32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PointerScreenPoint)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn MoveSizeOperation(&self) -> windows_core::Result<MoveSizeOperation> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).MoveSizeOperation)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    #[cfg(feature = "Graphics")]
    pub fn OldWindowRect(
        &self,
    ) -> windows_core::Result<super::super::super::Windows::Graphics::RectInt32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).OldWindowRect)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    #[cfg(feature = "Graphics")]
    pub fn NewWindowRect(
        &self,
    ) -> windows_core::Result<super::super::super::Windows::Graphics::RectInt32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).NewWindowRect)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
impl windows_core::RuntimeType for WindowRectChangedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IWindowRectChangedEventArgs>();
}
unsafe impl windows_core::Interface for WindowRectChangedEventArgs {
    type Vtable = <IWindowRectChangedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IWindowRectChangedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for WindowRectChangedEventArgs {
    const NAME: &'static str = "Microsoft.UI.Input.WindowRectChangedEventArgs";
}
unsafe impl Send for WindowRectChangedEventArgs {}
unsafe impl Sync for WindowRectChangedEventArgs {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WindowRectChangingEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    WindowRectChangingEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl WindowRectChangingEventArgs {
    #[cfg(feature = "Graphics")]
    pub fn PointerScreenPoint(
        &self,
    ) -> windows_core::Result<super::super::super::Windows::Graphics::PointInt32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PointerScreenPoint)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn MoveSizeOperation(&self) -> windows_core::Result<MoveSizeOperation> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).MoveSizeOperation)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    #[cfg(feature = "Graphics")]
    pub fn OldWindowRect(
        &self,
    ) -> windows_core::Result<super::super::super::Windows::Graphics::RectInt32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).OldWindowRect)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    #[cfg(feature = "Graphics")]
    pub fn NewWindowRect(
        &self,
    ) -> windows_core::Result<super::super::super::Windows::Graphics::RectInt32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).NewWindowRect)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    #[cfg(feature = "Graphics")]
    pub fn SetNewWindowRect(
        &self,
        value: super::super::super::Windows::Graphics::RectInt32,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetNewWindowRect)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn AllowRectChange(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AllowRectChange)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetAllowRectChange(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetAllowRectChange)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn ShowWindow(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ShowWindow)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetShowWindow(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetShowWindow)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
}
impl windows_core::RuntimeType for WindowRectChangingEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IWindowRectChangingEventArgs>();
}
unsafe impl windows_core::Interface for WindowRectChangingEventArgs {
    type Vtable = <IWindowRectChangingEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IWindowRectChangingEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for WindowRectChangingEventArgs {
    const NAME: &'static str = "Microsoft.UI.Input.WindowRectChangingEventArgs";
}
unsafe impl Send for WindowRectChangingEventArgs {}
unsafe impl Sync for WindowRectChangingEventArgs {}
