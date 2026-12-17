#[cfg(feature = "UI_Composition")]
pub mod Composition;
#[cfg(feature = "UI_Content")]
pub mod Content;
#[cfg(feature = "UI_Dispatching")]
pub mod Dispatching;
#[cfg(feature = "UI_Input")]
pub mod Input;
#[cfg(feature = "UI_System")]
pub mod System;
#[cfg(feature = "UI_Text")]
pub mod Text;
#[cfg(feature = "UI_Windowing")]
pub mod Windowing;
#[cfg(feature = "UI_Xaml")]
pub mod Xaml;
windows_core::imp::define_interface!(
    ClosableNotifierHandler,
    ClosableNotifierHandler_Vtbl,
    0x478cec68_ea8e_52fc_87e2_c819de000f92
);
impl windows_core::RuntimeType for ClosableNotifierHandler {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_interface::<Self>();
}
impl ClosableNotifierHandler {
    pub fn new<F: Fn() -> windows_core::Result<()> + Send + Sync + 'static>(invoke: F) -> Self {
        let com = windows_core::imp::DelegateBox::<Self, F>::new(
            &ClosableNotifierHandlerBox::<F>::VTABLE,
            invoke,
        );
        unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
    }
    pub fn Invoke(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).Invoke)(windows_core::Interface::as_raw(self))
                .ok()
        }
    }
}
#[repr(C)]
#[doc(hidden)]
pub struct ClosableNotifierHandler_Vtbl {
    base__: windows_core::IUnknown_Vtbl,
    Invoke: unsafe extern "system" fn(this: *mut core::ffi::c_void) -> windows_core::HRESULT,
}
struct ClosableNotifierHandlerBox<F: Fn() -> windows_core::Result<()> + Send + Sync + 'static>(
    core::marker::PhantomData<(fn() -> F,)>,
);
impl<F: Fn() -> windows_core::Result<()> + Send + Sync + 'static> ClosableNotifierHandlerBox<F> {
    const VTABLE: ClosableNotifierHandler_Vtbl = ClosableNotifierHandler_Vtbl {
        base__: windows_core::IUnknown_Vtbl {
            QueryInterface:
                windows_core::imp::DelegateBox::<ClosableNotifierHandler, F>::QueryInterface,
            AddRef: windows_core::imp::DelegateBox::<ClosableNotifierHandler, F>::AddRef,
            Release: windows_core::imp::DelegateBox::<ClosableNotifierHandler, F>::Release,
        },
        Invoke: Self::Invoke,
    };
    unsafe extern "system" fn Invoke(this: *mut core::ffi::c_void) -> windows_core::HRESULT {
        unsafe {
            let this = &*(this as *mut *mut core::ffi::c_void
                as *mut windows_core::imp::DelegateBox<ClosableNotifierHandler, F>);
            (this.invoke)().into()
        }
    }
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ColorHelper(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    ColorHelper,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl ColorHelper {
    #[cfg(feature = "UI")]
    pub fn FromArgb(
        a: u8,
        r: u8,
        g: u8,
        b: u8,
    ) -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorHelperStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).FromArgb)(
                windows_core::Interface::as_raw(this),
                a,
                r,
                g,
                b,
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn ToDisplayName(
        color: super::super::Windows::UI::Color,
    ) -> windows_core::Result<windows_core::HSTRING> {
        Self::IColorHelperStatics2(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).ToDisplayName)(
                windows_core::Interface::as_raw(this),
                color,
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        })
    }
    #[cfg(feature = "UI")]
    fn IColorHelperStatics<R, F: FnOnce(&IColorHelperStatics) -> windows_core::Result<R>>(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<ColorHelper, IColorHelperStatics> =
            windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    #[cfg(feature = "UI")]
    fn IColorHelperStatics2<R, F: FnOnce(&IColorHelperStatics2) -> windows_core::Result<R>>(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<ColorHelper, IColorHelperStatics2> =
            windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for ColorHelper {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IColorHelper>();
}
unsafe impl windows_core::Interface for ColorHelper {
    type Vtable = <IColorHelper as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IColorHelper as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for ColorHelper {
    const NAME: &'static str = "Microsoft.UI.ColorHelper";
}
unsafe impl Send for ColorHelper {}
unsafe impl Sync for ColorHelper {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Colors(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(Colors, windows_core::IUnknown, windows_core::IInspectable);
impl Colors {
    #[cfg(feature = "UI")]
    pub fn AliceBlue() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).AliceBlue)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn AntiqueWhite() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).AntiqueWhite)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn Aqua() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Aqua)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn Aquamarine() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Aquamarine)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn Azure() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Azure)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn Beige() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Beige)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn Bisque() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Bisque)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn Black() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Black)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn BlanchedAlmond() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).BlanchedAlmond)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn Blue() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Blue)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn BlueViolet() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).BlueViolet)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn Brown() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Brown)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn BurlyWood() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).BurlyWood)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn CadetBlue() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CadetBlue)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn Chartreuse() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Chartreuse)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn Chocolate() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Chocolate)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn Coral() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Coral)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn CornflowerBlue() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CornflowerBlue)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn Cornsilk() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Cornsilk)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn Crimson() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Crimson)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn Cyan() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Cyan)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn DarkBlue() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).DarkBlue)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn DarkCyan() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).DarkCyan)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn DarkGoldenrod() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).DarkGoldenrod)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn DarkGray() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).DarkGray)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn DarkGreen() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).DarkGreen)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn DarkKhaki() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).DarkKhaki)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn DarkMagenta() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).DarkMagenta)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn DarkOliveGreen() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).DarkOliveGreen)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn DarkOrange() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).DarkOrange)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn DarkOrchid() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).DarkOrchid)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn DarkRed() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).DarkRed)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn DarkSalmon() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).DarkSalmon)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn DarkSeaGreen() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).DarkSeaGreen)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn DarkSlateBlue() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).DarkSlateBlue)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn DarkSlateGray() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).DarkSlateGray)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn DarkTurquoise() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).DarkTurquoise)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn DarkViolet() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).DarkViolet)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn DeepPink() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).DeepPink)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn DeepSkyBlue() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).DeepSkyBlue)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn DimGray() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).DimGray)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn DodgerBlue() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).DodgerBlue)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn Firebrick() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Firebrick)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn FloralWhite() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).FloralWhite)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn ForestGreen() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).ForestGreen)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn Fuchsia() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Fuchsia)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn Gainsboro() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Gainsboro)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn GhostWhite() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GhostWhite)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn Gold() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Gold)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn Goldenrod() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Goldenrod)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn Gray() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Gray)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn Green() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Green)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn GreenYellow() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GreenYellow)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn Honeydew() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Honeydew)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn HotPink() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).HotPink)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn IndianRed() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).IndianRed)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn Indigo() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Indigo)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn Ivory() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Ivory)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn Khaki() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Khaki)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn Lavender() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Lavender)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn LavenderBlush() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).LavenderBlush)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn LawnGreen() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).LawnGreen)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn LemonChiffon() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).LemonChiffon)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn LightBlue() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).LightBlue)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn LightCoral() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).LightCoral)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn LightCyan() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).LightCyan)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn LightGoldenrodYellow() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).LightGoldenrodYellow)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn LightGreen() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).LightGreen)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn LightGray() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).LightGray)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn LightPink() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).LightPink)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn LightSalmon() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).LightSalmon)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn LightSeaGreen() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).LightSeaGreen)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn LightSkyBlue() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).LightSkyBlue)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn LightSlateGray() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).LightSlateGray)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn LightSteelBlue() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).LightSteelBlue)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn LightYellow() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).LightYellow)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn Lime() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Lime)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn LimeGreen() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).LimeGreen)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn Linen() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Linen)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn Magenta() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Magenta)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn Maroon() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Maroon)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn MediumAquamarine() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).MediumAquamarine)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn MediumBlue() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).MediumBlue)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn MediumOrchid() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).MediumOrchid)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn MediumPurple() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).MediumPurple)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn MediumSeaGreen() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).MediumSeaGreen)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn MediumSlateBlue() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).MediumSlateBlue)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn MediumSpringGreen() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).MediumSpringGreen)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn MediumTurquoise() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).MediumTurquoise)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn MediumVioletRed() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).MediumVioletRed)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn MidnightBlue() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).MidnightBlue)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn MintCream() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).MintCream)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn MistyRose() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).MistyRose)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn Moccasin() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Moccasin)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn NavajoWhite() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).NavajoWhite)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn Navy() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Navy)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn OldLace() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).OldLace)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn Olive() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Olive)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn OliveDrab() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).OliveDrab)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn Orange() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Orange)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn OrangeRed() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).OrangeRed)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn Orchid() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Orchid)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn PaleGoldenrod() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).PaleGoldenrod)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn PaleGreen() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).PaleGreen)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn PaleTurquoise() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).PaleTurquoise)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn PaleVioletRed() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).PaleVioletRed)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn PapayaWhip() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).PapayaWhip)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn PeachPuff() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).PeachPuff)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn Peru() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Peru)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn Pink() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Pink)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn Plum() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Plum)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn PowderBlue() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).PowderBlue)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn Purple() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Purple)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn Red() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Red)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn RosyBrown() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).RosyBrown)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn RoyalBlue() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).RoyalBlue)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn SaddleBrown() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).SaddleBrown)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn Salmon() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Salmon)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn SandyBrown() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).SandyBrown)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn SeaGreen() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).SeaGreen)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn SeaShell() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).SeaShell)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn Sienna() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Sienna)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn Silver() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Silver)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn SkyBlue() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).SkyBlue)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn SlateBlue() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).SlateBlue)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn SlateGray() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).SlateGray)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn Snow() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Snow)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn SpringGreen() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).SpringGreen)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn SteelBlue() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).SteelBlue)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn Tan() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Tan)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn Teal() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Teal)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn Thistle() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Thistle)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn Tomato() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Tomato)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn Transparent() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Transparent)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn Turquoise() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Turquoise)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn Violet() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Violet)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn Wheat() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Wheat)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn White() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).White)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn WhiteSmoke() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).WhiteSmoke)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn Yellow() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Yellow)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    pub fn YellowGreen() -> windows_core::Result<super::super::Windows::UI::Color> {
        Self::IColorsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).YellowGreen)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    #[cfg(feature = "UI")]
    fn IColorsStatics<R, F: FnOnce(&IColorsStatics) -> windows_core::Result<R>>(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<Colors, IColorsStatics> =
            windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for Colors {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IColors>();
}
unsafe impl windows_core::Interface for Colors {
    type Vtable = <IColors as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IColors as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for Colors {
    const NAME: &'static str = "Microsoft.UI.Colors";
}
unsafe impl Send for Colors {}
unsafe impl Sync for Colors {}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct DisplayId {
    pub Value: u64,
}
impl windows_core::imp::TypeKind for DisplayId {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for DisplayId {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"struct(Microsoft.UI.DisplayId;u8)");
    const NAME: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"Microsoft.UI.DisplayId");
}
windows_core::imp::define_winrt_interface!(
    IClosableNotifier,
    IClosableNotifier_Vtbl,
    0x2989e93b_ed0f_5e79_90f2_eac592fc6e6a,
    b"Microsoft.UI.IClosableNotifier"
);
windows_core::imp::interface_hierarchy!(
    IClosableNotifier,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl IClosableNotifier {
    pub fn IsClosed(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsClosed)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Closed<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn() + Send + Sync + 'static,
    {
        let handler = <ClosableNotifierHandler>::new(move || {
            handler();
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).Closed)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveClosed,
            ))
        }
    }
    pub fn FrameworkClosed<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn() + Send + Sync + 'static,
    {
        let handler = <ClosableNotifierHandler>::new(move || {
            handler();
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).FrameworkClosed)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveFrameworkClosed,
            ))
        }
    }
}
impl windows_core::RuntimeName for IClosableNotifier {
    const NAME: &'static str = "Microsoft.UI.IClosableNotifier";
}
pub trait IClosableNotifier_Impl: windows_core::IUnknownImpl {
    fn IsClosed(&self) -> windows_core::Result<bool>;
    fn Closed(
        &self,
        handler: windows_core::Ref<ClosableNotifierHandler>,
    ) -> windows_core::Result<i64>;
    fn RemoveClosed(&self, token: i64) -> windows_core::Result<()>;
    fn FrameworkClosed(
        &self,
        handler: windows_core::Ref<ClosableNotifierHandler>,
    ) -> windows_core::Result<i64>;
    fn RemoveFrameworkClosed(&self, token: i64) -> windows_core::Result<()>;
}
impl IClosableNotifier_Vtbl {
    pub const fn new<Identity: IClosableNotifier_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn IsClosed<
            Identity: IClosableNotifier_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            result__: *mut bool,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IClosableNotifier_Impl::IsClosed(this) {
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
        unsafe extern "system" fn Closed<Identity: IClosableNotifier_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            handler: *mut core::ffi::c_void,
            result__: *mut i64,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IClosableNotifier_Impl::Closed(this, core::mem::transmute_copy(&handler)) {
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
        unsafe extern "system" fn RemoveClosed<
            Identity: IClosableNotifier_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            token: i64,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                IClosableNotifier_Impl::RemoveClosed(this, token).into()
            }
        }
        unsafe extern "system" fn FrameworkClosed<
            Identity: IClosableNotifier_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            handler: *mut core::ffi::c_void,
            result__: *mut i64,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IClosableNotifier_Impl::FrameworkClosed(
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
        unsafe extern "system" fn RemoveFrameworkClosed<
            Identity: IClosableNotifier_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            token: i64,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                IClosableNotifier_Impl::RemoveFrameworkClosed(this, token).into()
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            IsClosed: IsClosed::<Identity, OFFSET>,
            Closed: Closed::<Identity, OFFSET>,
            RemoveClosed: RemoveClosed::<Identity, OFFSET>,
            FrameworkClosed: FrameworkClosed::<Identity, OFFSET>,
            RemoveFrameworkClosed: RemoveFrameworkClosed::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IClosableNotifier as windows_core::Interface>::IID
    }
}
#[repr(C)]
#[doc(hidden)]
pub struct IClosableNotifier_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub IsClosed:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub Closed: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveClosed:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub FrameworkClosed: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveFrameworkClosed:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IColorHelper,
    IColorHelper_Vtbl,
    0x3adddccd_3949_585b_a566_ccb8350dd221,
    b"Microsoft.UI.IColorHelper"
);
#[repr(C)]
#[doc(hidden)]
pub struct IColorHelper_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IColorHelperStatics,
    IColorHelperStatics_Vtbl,
    0x1d1d85a1_eb63_538a_84f0_019210bc406b,
    b"Microsoft.UI.IColorHelperStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct IColorHelperStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    #[cfg(feature = "UI")]
    pub FromArgb: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        u8,
        u8,
        u8,
        u8,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    FromArgb: usize,
}
windows_core::imp::define_winrt_interface!(
    IColorHelperStatics2,
    IColorHelperStatics2_Vtbl,
    0x982a2d93_0ec4_56b7_9c20_0b5c77949066,
    b"Microsoft.UI.IColorHelperStatics2"
);
#[repr(C)]
#[doc(hidden)]
pub struct IColorHelperStatics2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    #[cfg(feature = "UI")]
    pub ToDisplayName: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        super::super::Windows::UI::Color,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    ToDisplayName: usize,
}
windows_core::imp::define_winrt_interface!(
    IColors,
    IColors_Vtbl,
    0x8cf15863_8411_5afd_946c_328e04da2f2f,
    b"Microsoft.UI.IColors"
);
#[repr(C)]
#[doc(hidden)]
pub struct IColors_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IColorsStatics,
    IColorsStatics_Vtbl,
    0x8620a5b0_015a_57ac_a3f3_895d0b1269ae,
    b"Microsoft.UI.IColorsStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct IColorsStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    #[cfg(feature = "UI")]
    pub AliceBlue: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    AliceBlue: usize,
    #[cfg(feature = "UI")]
    pub AntiqueWhite: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    AntiqueWhite: usize,
    #[cfg(feature = "UI")]
    pub Aqua: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    Aqua: usize,
    #[cfg(feature = "UI")]
    pub Aquamarine: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    Aquamarine: usize,
    #[cfg(feature = "UI")]
    pub Azure: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    Azure: usize,
    #[cfg(feature = "UI")]
    pub Beige: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    Beige: usize,
    #[cfg(feature = "UI")]
    pub Bisque: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    Bisque: usize,
    #[cfg(feature = "UI")]
    pub Black: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    Black: usize,
    #[cfg(feature = "UI")]
    pub BlanchedAlmond: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    BlanchedAlmond: usize,
    #[cfg(feature = "UI")]
    pub Blue: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    Blue: usize,
    #[cfg(feature = "UI")]
    pub BlueViolet: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    BlueViolet: usize,
    #[cfg(feature = "UI")]
    pub Brown: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    Brown: usize,
    #[cfg(feature = "UI")]
    pub BurlyWood: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    BurlyWood: usize,
    #[cfg(feature = "UI")]
    pub CadetBlue: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    CadetBlue: usize,
    #[cfg(feature = "UI")]
    pub Chartreuse: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    Chartreuse: usize,
    #[cfg(feature = "UI")]
    pub Chocolate: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    Chocolate: usize,
    #[cfg(feature = "UI")]
    pub Coral: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    Coral: usize,
    #[cfg(feature = "UI")]
    pub CornflowerBlue: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    CornflowerBlue: usize,
    #[cfg(feature = "UI")]
    pub Cornsilk: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    Cornsilk: usize,
    #[cfg(feature = "UI")]
    pub Crimson: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    Crimson: usize,
    #[cfg(feature = "UI")]
    pub Cyan: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    Cyan: usize,
    #[cfg(feature = "UI")]
    pub DarkBlue: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    DarkBlue: usize,
    #[cfg(feature = "UI")]
    pub DarkCyan: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    DarkCyan: usize,
    #[cfg(feature = "UI")]
    pub DarkGoldenrod: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    DarkGoldenrod: usize,
    #[cfg(feature = "UI")]
    pub DarkGray: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    DarkGray: usize,
    #[cfg(feature = "UI")]
    pub DarkGreen: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    DarkGreen: usize,
    #[cfg(feature = "UI")]
    pub DarkKhaki: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    DarkKhaki: usize,
    #[cfg(feature = "UI")]
    pub DarkMagenta: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    DarkMagenta: usize,
    #[cfg(feature = "UI")]
    pub DarkOliveGreen: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    DarkOliveGreen: usize,
    #[cfg(feature = "UI")]
    pub DarkOrange: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    DarkOrange: usize,
    #[cfg(feature = "UI")]
    pub DarkOrchid: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    DarkOrchid: usize,
    #[cfg(feature = "UI")]
    pub DarkRed: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    DarkRed: usize,
    #[cfg(feature = "UI")]
    pub DarkSalmon: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    DarkSalmon: usize,
    #[cfg(feature = "UI")]
    pub DarkSeaGreen: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    DarkSeaGreen: usize,
    #[cfg(feature = "UI")]
    pub DarkSlateBlue: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    DarkSlateBlue: usize,
    #[cfg(feature = "UI")]
    pub DarkSlateGray: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    DarkSlateGray: usize,
    #[cfg(feature = "UI")]
    pub DarkTurquoise: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    DarkTurquoise: usize,
    #[cfg(feature = "UI")]
    pub DarkViolet: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    DarkViolet: usize,
    #[cfg(feature = "UI")]
    pub DeepPink: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    DeepPink: usize,
    #[cfg(feature = "UI")]
    pub DeepSkyBlue: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    DeepSkyBlue: usize,
    #[cfg(feature = "UI")]
    pub DimGray: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    DimGray: usize,
    #[cfg(feature = "UI")]
    pub DodgerBlue: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    DodgerBlue: usize,
    #[cfg(feature = "UI")]
    pub Firebrick: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    Firebrick: usize,
    #[cfg(feature = "UI")]
    pub FloralWhite: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    FloralWhite: usize,
    #[cfg(feature = "UI")]
    pub ForestGreen: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    ForestGreen: usize,
    #[cfg(feature = "UI")]
    pub Fuchsia: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    Fuchsia: usize,
    #[cfg(feature = "UI")]
    pub Gainsboro: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    Gainsboro: usize,
    #[cfg(feature = "UI")]
    pub GhostWhite: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    GhostWhite: usize,
    #[cfg(feature = "UI")]
    pub Gold: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    Gold: usize,
    #[cfg(feature = "UI")]
    pub Goldenrod: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    Goldenrod: usize,
    #[cfg(feature = "UI")]
    pub Gray: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    Gray: usize,
    #[cfg(feature = "UI")]
    pub Green: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    Green: usize,
    #[cfg(feature = "UI")]
    pub GreenYellow: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    GreenYellow: usize,
    #[cfg(feature = "UI")]
    pub Honeydew: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    Honeydew: usize,
    #[cfg(feature = "UI")]
    pub HotPink: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    HotPink: usize,
    #[cfg(feature = "UI")]
    pub IndianRed: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    IndianRed: usize,
    #[cfg(feature = "UI")]
    pub Indigo: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    Indigo: usize,
    #[cfg(feature = "UI")]
    pub Ivory: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    Ivory: usize,
    #[cfg(feature = "UI")]
    pub Khaki: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    Khaki: usize,
    #[cfg(feature = "UI")]
    pub Lavender: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    Lavender: usize,
    #[cfg(feature = "UI")]
    pub LavenderBlush: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    LavenderBlush: usize,
    #[cfg(feature = "UI")]
    pub LawnGreen: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    LawnGreen: usize,
    #[cfg(feature = "UI")]
    pub LemonChiffon: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    LemonChiffon: usize,
    #[cfg(feature = "UI")]
    pub LightBlue: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    LightBlue: usize,
    #[cfg(feature = "UI")]
    pub LightCoral: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    LightCoral: usize,
    #[cfg(feature = "UI")]
    pub LightCyan: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    LightCyan: usize,
    #[cfg(feature = "UI")]
    pub LightGoldenrodYellow: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    LightGoldenrodYellow: usize,
    #[cfg(feature = "UI")]
    pub LightGreen: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    LightGreen: usize,
    #[cfg(feature = "UI")]
    pub LightGray: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    LightGray: usize,
    #[cfg(feature = "UI")]
    pub LightPink: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    LightPink: usize,
    #[cfg(feature = "UI")]
    pub LightSalmon: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    LightSalmon: usize,
    #[cfg(feature = "UI")]
    pub LightSeaGreen: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    LightSeaGreen: usize,
    #[cfg(feature = "UI")]
    pub LightSkyBlue: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    LightSkyBlue: usize,
    #[cfg(feature = "UI")]
    pub LightSlateGray: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    LightSlateGray: usize,
    #[cfg(feature = "UI")]
    pub LightSteelBlue: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    LightSteelBlue: usize,
    #[cfg(feature = "UI")]
    pub LightYellow: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    LightYellow: usize,
    #[cfg(feature = "UI")]
    pub Lime: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    Lime: usize,
    #[cfg(feature = "UI")]
    pub LimeGreen: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    LimeGreen: usize,
    #[cfg(feature = "UI")]
    pub Linen: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    Linen: usize,
    #[cfg(feature = "UI")]
    pub Magenta: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    Magenta: usize,
    #[cfg(feature = "UI")]
    pub Maroon: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    Maroon: usize,
    #[cfg(feature = "UI")]
    pub MediumAquamarine: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    MediumAquamarine: usize,
    #[cfg(feature = "UI")]
    pub MediumBlue: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    MediumBlue: usize,
    #[cfg(feature = "UI")]
    pub MediumOrchid: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    MediumOrchid: usize,
    #[cfg(feature = "UI")]
    pub MediumPurple: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    MediumPurple: usize,
    #[cfg(feature = "UI")]
    pub MediumSeaGreen: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    MediumSeaGreen: usize,
    #[cfg(feature = "UI")]
    pub MediumSlateBlue: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    MediumSlateBlue: usize,
    #[cfg(feature = "UI")]
    pub MediumSpringGreen: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    MediumSpringGreen: usize,
    #[cfg(feature = "UI")]
    pub MediumTurquoise: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    MediumTurquoise: usize,
    #[cfg(feature = "UI")]
    pub MediumVioletRed: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    MediumVioletRed: usize,
    #[cfg(feature = "UI")]
    pub MidnightBlue: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    MidnightBlue: usize,
    #[cfg(feature = "UI")]
    pub MintCream: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    MintCream: usize,
    #[cfg(feature = "UI")]
    pub MistyRose: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    MistyRose: usize,
    #[cfg(feature = "UI")]
    pub Moccasin: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    Moccasin: usize,
    #[cfg(feature = "UI")]
    pub NavajoWhite: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    NavajoWhite: usize,
    #[cfg(feature = "UI")]
    pub Navy: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    Navy: usize,
    #[cfg(feature = "UI")]
    pub OldLace: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    OldLace: usize,
    #[cfg(feature = "UI")]
    pub Olive: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    Olive: usize,
    #[cfg(feature = "UI")]
    pub OliveDrab: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    OliveDrab: usize,
    #[cfg(feature = "UI")]
    pub Orange: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    Orange: usize,
    #[cfg(feature = "UI")]
    pub OrangeRed: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    OrangeRed: usize,
    #[cfg(feature = "UI")]
    pub Orchid: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    Orchid: usize,
    #[cfg(feature = "UI")]
    pub PaleGoldenrod: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    PaleGoldenrod: usize,
    #[cfg(feature = "UI")]
    pub PaleGreen: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    PaleGreen: usize,
    #[cfg(feature = "UI")]
    pub PaleTurquoise: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    PaleTurquoise: usize,
    #[cfg(feature = "UI")]
    pub PaleVioletRed: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    PaleVioletRed: usize,
    #[cfg(feature = "UI")]
    pub PapayaWhip: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    PapayaWhip: usize,
    #[cfg(feature = "UI")]
    pub PeachPuff: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    PeachPuff: usize,
    #[cfg(feature = "UI")]
    pub Peru: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    Peru: usize,
    #[cfg(feature = "UI")]
    pub Pink: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    Pink: usize,
    #[cfg(feature = "UI")]
    pub Plum: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    Plum: usize,
    #[cfg(feature = "UI")]
    pub PowderBlue: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    PowderBlue: usize,
    #[cfg(feature = "UI")]
    pub Purple: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    Purple: usize,
    #[cfg(feature = "UI")]
    pub Red: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    Red: usize,
    #[cfg(feature = "UI")]
    pub RosyBrown: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    RosyBrown: usize,
    #[cfg(feature = "UI")]
    pub RoyalBlue: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    RoyalBlue: usize,
    #[cfg(feature = "UI")]
    pub SaddleBrown: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    SaddleBrown: usize,
    #[cfg(feature = "UI")]
    pub Salmon: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    Salmon: usize,
    #[cfg(feature = "UI")]
    pub SandyBrown: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    SandyBrown: usize,
    #[cfg(feature = "UI")]
    pub SeaGreen: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    SeaGreen: usize,
    #[cfg(feature = "UI")]
    pub SeaShell: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    SeaShell: usize,
    #[cfg(feature = "UI")]
    pub Sienna: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    Sienna: usize,
    #[cfg(feature = "UI")]
    pub Silver: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    Silver: usize,
    #[cfg(feature = "UI")]
    pub SkyBlue: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    SkyBlue: usize,
    #[cfg(feature = "UI")]
    pub SlateBlue: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    SlateBlue: usize,
    #[cfg(feature = "UI")]
    pub SlateGray: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    SlateGray: usize,
    #[cfg(feature = "UI")]
    pub Snow: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    Snow: usize,
    #[cfg(feature = "UI")]
    pub SpringGreen: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    SpringGreen: usize,
    #[cfg(feature = "UI")]
    pub SteelBlue: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    SteelBlue: usize,
    #[cfg(feature = "UI")]
    pub Tan: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    Tan: usize,
    #[cfg(feature = "UI")]
    pub Teal: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    Teal: usize,
    #[cfg(feature = "UI")]
    pub Thistle: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    Thistle: usize,
    #[cfg(feature = "UI")]
    pub Tomato: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    Tomato: usize,
    #[cfg(feature = "UI")]
    pub Transparent: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    Transparent: usize,
    #[cfg(feature = "UI")]
    pub Turquoise: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    Turquoise: usize,
    #[cfg(feature = "UI")]
    pub Violet: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    Violet: usize,
    #[cfg(feature = "UI")]
    pub Wheat: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    Wheat: usize,
    #[cfg(feature = "UI")]
    pub White: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    White: usize,
    #[cfg(feature = "UI")]
    pub WhiteSmoke: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    WhiteSmoke: usize,
    #[cfg(feature = "UI")]
    pub Yellow: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    Yellow: usize,
    #[cfg(feature = "UI")]
    pub YellowGreen: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    YellowGreen: usize,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct IconId {
    pub Value: u64,
}
impl windows_core::imp::TypeKind for IconId {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for IconId {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"struct(Microsoft.UI.IconId;u8)");
    const NAME: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"Microsoft.UI.IconId");
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct WindowId {
    pub Value: u64,
}
impl windows_core::imp::TypeKind for WindowId {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for WindowId {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"struct(Microsoft.UI.WindowId;u8)");
    const NAME: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"Microsoft.UI.WindowId");
}
