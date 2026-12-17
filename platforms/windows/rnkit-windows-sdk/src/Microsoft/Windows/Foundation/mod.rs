pub struct DecimalHelper;
impl DecimalHelper {
    pub fn FromBoolean(value: bool) -> windows_core::Result<DecimalValue> {
        Self::IDecimalHelperStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).FromBoolean)(
                windows_core::Interface::as_raw(this),
                value,
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub fn FromInt16(value: i16) -> windows_core::Result<DecimalValue> {
        Self::IDecimalHelperStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).FromInt16)(
                windows_core::Interface::as_raw(this),
                value,
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub fn FromInt32(value: i32) -> windows_core::Result<DecimalValue> {
        Self::IDecimalHelperStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).FromInt32)(
                windows_core::Interface::as_raw(this),
                value,
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub fn FromInt64(value: i64) -> windows_core::Result<DecimalValue> {
        Self::IDecimalHelperStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).FromInt64)(
                windows_core::Interface::as_raw(this),
                value,
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub fn FromUInt8(value: u8) -> windows_core::Result<DecimalValue> {
        Self::IDecimalHelperStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).FromUInt8)(
                windows_core::Interface::as_raw(this),
                value,
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub fn FromUInt16(value: u16) -> windows_core::Result<DecimalValue> {
        Self::IDecimalHelperStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).FromUInt16)(
                windows_core::Interface::as_raw(this),
                value,
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub fn FromUInt32(value: u32) -> windows_core::Result<DecimalValue> {
        Self::IDecimalHelperStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).FromUInt32)(
                windows_core::Interface::as_raw(this),
                value,
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub fn FromUInt64(value: u64) -> windows_core::Result<DecimalValue> {
        Self::IDecimalHelperStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).FromUInt64)(
                windows_core::Interface::as_raw(this),
                value,
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub fn FromSingle(value: f32) -> windows_core::Result<DecimalValue> {
        Self::IDecimalHelperStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).FromSingle)(
                windows_core::Interface::as_raw(this),
                value,
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub fn FromDouble(value: f64) -> windows_core::Result<DecimalValue> {
        Self::IDecimalHelperStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).FromDouble)(
                windows_core::Interface::as_raw(this),
                value,
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub fn FromString(source: &windows_core::HSTRING) -> windows_core::Result<DecimalValue> {
        Self::IDecimalHelperStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).FromString)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(source),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub fn FromStringInvariant(
        source: &windows_core::HSTRING,
    ) -> windows_core::Result<DecimalValue> {
        Self::IDecimalHelperStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).FromStringInvariant)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(source),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub fn FromStringWithLocale(
        source: &windows_core::HSTRING,
        localename: &windows_core::HSTRING,
    ) -> windows_core::Result<DecimalValue> {
        Self::IDecimalHelperStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).FromStringWithLocale)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(source),
                core::mem::transmute_copy(localename),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub fn TryFromString(
        source: &windows_core::HSTRING,
        value: &mut DecimalValue,
    ) -> windows_core::Result<bool> {
        Self::IDecimalHelperStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).TryFromString)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(source),
                value,
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub fn TryFromStringInvariant(
        source: &windows_core::HSTRING,
        value: &mut DecimalValue,
    ) -> windows_core::Result<bool> {
        Self::IDecimalHelperStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).TryFromStringInvariant)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(source),
                value,
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub fn TryFromStringWithLocale(
        source: &windows_core::HSTRING,
        localename: &windows_core::HSTRING,
        value: &mut DecimalValue,
    ) -> windows_core::Result<bool> {
        Self::IDecimalHelperStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).TryFromStringWithLocale)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(source),
                core::mem::transmute_copy(localename),
                value,
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub fn ToBoolean(value: DecimalValue) -> windows_core::Result<bool> {
        Self::IDecimalHelperStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).ToBoolean)(
                windows_core::Interface::as_raw(this),
                value,
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub fn ToInt16(value: DecimalValue) -> windows_core::Result<i16> {
        Self::IDecimalHelperStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).ToInt16)(
                windows_core::Interface::as_raw(this),
                value,
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub fn ToInt32(value: DecimalValue) -> windows_core::Result<i32> {
        Self::IDecimalHelperStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).ToInt32)(
                windows_core::Interface::as_raw(this),
                value,
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub fn ToInt64(value: DecimalValue) -> windows_core::Result<i64> {
        Self::IDecimalHelperStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).ToInt64)(
                windows_core::Interface::as_raw(this),
                value,
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub fn ToUInt8(value: DecimalValue) -> windows_core::Result<u8> {
        Self::IDecimalHelperStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).ToUInt8)(
                windows_core::Interface::as_raw(this),
                value,
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub fn ToUInt16(value: DecimalValue) -> windows_core::Result<u16> {
        Self::IDecimalHelperStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).ToUInt16)(
                windows_core::Interface::as_raw(this),
                value,
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub fn ToUInt32(value: DecimalValue) -> windows_core::Result<u32> {
        Self::IDecimalHelperStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).ToUInt32)(
                windows_core::Interface::as_raw(this),
                value,
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub fn ToUInt64(value: DecimalValue) -> windows_core::Result<u64> {
        Self::IDecimalHelperStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).ToUInt64)(
                windows_core::Interface::as_raw(this),
                value,
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub fn ToSingle(value: DecimalValue) -> windows_core::Result<f32> {
        Self::IDecimalHelperStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).ToSingle)(
                windows_core::Interface::as_raw(this),
                value,
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub fn ToDouble(value: DecimalValue) -> windows_core::Result<f64> {
        Self::IDecimalHelperStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).ToDouble)(
                windows_core::Interface::as_raw(this),
                value,
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub fn ToString(value: DecimalValue) -> windows_core::Result<windows_core::HSTRING> {
        Self::IDecimalHelperStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).ToString)(
                windows_core::Interface::as_raw(this),
                value,
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        })
    }
    pub fn ToStringInvariant(value: DecimalValue) -> windows_core::Result<windows_core::HSTRING> {
        Self::IDecimalHelperStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).ToStringInvariant)(
                windows_core::Interface::as_raw(this),
                value,
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        })
    }
    pub fn ToStringWithLocale(
        value: DecimalValue,
        localename: &windows_core::HSTRING,
    ) -> windows_core::Result<windows_core::HSTRING> {
        Self::IDecimalHelperStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).ToStringWithLocale)(
                windows_core::Interface::as_raw(this),
                value,
                core::mem::transmute_copy(localename),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        })
    }
    pub fn Equals(left: DecimalValue, right: DecimalValue) -> windows_core::Result<bool> {
        Self::IDecimalHelperStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Equals)(
                windows_core::Interface::as_raw(this),
                left,
                right,
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub fn Compare(left: DecimalValue, right: DecimalValue) -> windows_core::Result<i32> {
        Self::IDecimalHelperStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Compare)(
                windows_core::Interface::as_raw(this),
                left,
                right,
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub fn IsValid(value: DecimalValue) -> windows_core::Result<bool> {
        Self::IDecimalHelperStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).IsValid)(
                windows_core::Interface::as_raw(this),
                value,
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub fn IsInteger(value: DecimalValue) -> windows_core::Result<bool> {
        Self::IDecimalHelperStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).IsInteger)(
                windows_core::Interface::as_raw(this),
                value,
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub fn Scale(value: DecimalValue) -> windows_core::Result<u8> {
        Self::IDecimalHelperStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Scale)(
                windows_core::Interface::as_raw(this),
                value,
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub fn Sign(value: DecimalValue) -> windows_core::Result<i32> {
        Self::IDecimalHelperStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Sign)(
                windows_core::Interface::as_raw(this),
                value,
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub fn MaxScale() -> windows_core::Result<u8> {
        Self::IDecimalHelperStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).MaxScale)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub fn MaxValue() -> windows_core::Result<DecimalValue> {
        Self::IDecimalHelperStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).MaxValue)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub fn MinValue() -> windows_core::Result<DecimalValue> {
        Self::IDecimalHelperStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).MinValue)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub fn Negate(value: DecimalValue) -> windows_core::Result<DecimalValue> {
        Self::IDecimalHelperStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Negate)(
                windows_core::Interface::as_raw(this),
                value,
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub fn Abs(value: DecimalValue) -> windows_core::Result<DecimalValue> {
        Self::IDecimalHelperStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Abs)(
                windows_core::Interface::as_raw(this),
                value,
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub fn Truncate(value: DecimalValue) -> windows_core::Result<DecimalValue> {
        Self::IDecimalHelperStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Truncate)(
                windows_core::Interface::as_raw(this),
                value,
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub fn Floor(value: DecimalValue) -> windows_core::Result<DecimalValue> {
        Self::IDecimalHelperStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Floor)(
                windows_core::Interface::as_raw(this),
                value,
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub fn Ceiling(value: DecimalValue) -> windows_core::Result<DecimalValue> {
        Self::IDecimalHelperStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Ceiling)(
                windows_core::Interface::as_raw(this),
                value,
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub fn Round(value: DecimalValue, decimalplaces: i32) -> windows_core::Result<DecimalValue> {
        Self::IDecimalHelperStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Round)(
                windows_core::Interface::as_raw(this),
                value,
                decimalplaces,
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub fn Clamp(
        value: DecimalValue,
        min: DecimalValue,
        max: DecimalValue,
    ) -> windows_core::Result<DecimalValue> {
        Self::IDecimalHelperStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Clamp)(
                windows_core::Interface::as_raw(this),
                value,
                min,
                max,
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub fn Add(left: DecimalValue, right: DecimalValue) -> windows_core::Result<DecimalValue> {
        Self::IDecimalHelperStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Add)(
                windows_core::Interface::as_raw(this),
                left,
                right,
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub fn Subtract(left: DecimalValue, right: DecimalValue) -> windows_core::Result<DecimalValue> {
        Self::IDecimalHelperStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Subtract)(
                windows_core::Interface::as_raw(this),
                left,
                right,
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub fn Multiply(left: DecimalValue, right: DecimalValue) -> windows_core::Result<DecimalValue> {
        Self::IDecimalHelperStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Multiply)(
                windows_core::Interface::as_raw(this),
                left,
                right,
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub fn Divide(left: DecimalValue, right: DecimalValue) -> windows_core::Result<DecimalValue> {
        Self::IDecimalHelperStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Divide)(
                windows_core::Interface::as_raw(this),
                left,
                right,
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub fn Modulo(left: DecimalValue, right: DecimalValue) -> windows_core::Result<DecimalValue> {
        Self::IDecimalHelperStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Modulo)(
                windows_core::Interface::as_raw(this),
                left,
                right,
                &mut result__,
            )
            .map(|| result__)
        })
    }
    fn IDecimalHelperStatics<R, F: FnOnce(&IDecimalHelperStatics) -> windows_core::Result<R>>(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<DecimalHelper, IDecimalHelperStatics> =
            windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeName for DecimalHelper {
    const NAME: &'static str = "Microsoft.Windows.Foundation.DecimalHelper";
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct DecimalValue {
    pub Reserved: u16,
    pub Scale: u8,
    pub Sign: u8,
    pub Hi32: u32,
    pub Lo64: u64,
}
impl windows_core::imp::TypeKind for DecimalValue {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for DecimalValue {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"struct(Microsoft.Windows.Foundation.DecimalValue;u2;u1;u1;u4;u8)",
    );
    const NAME: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"Microsoft.Windows.Foundation.DecimalValue");
}
windows_core::imp::define_winrt_interface!(
    IDecimalHelperStatics,
    IDecimalHelperStatics_Vtbl,
    0xba09a415_e26c_55b3_9b76_b3affd556a7f,
    b"Microsoft.Windows.Foundation.IDecimalHelperStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct IDecimalHelperStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub FromBoolean: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        bool,
        *mut DecimalValue,
    ) -> windows_core::HRESULT,
    pub FromInt16: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        i16,
        *mut DecimalValue,
    ) -> windows_core::HRESULT,
    pub FromInt32: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        i32,
        *mut DecimalValue,
    ) -> windows_core::HRESULT,
    pub FromInt64: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        i64,
        *mut DecimalValue,
    ) -> windows_core::HRESULT,
    pub FromUInt8: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        u8,
        *mut DecimalValue,
    ) -> windows_core::HRESULT,
    pub FromUInt16: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        u16,
        *mut DecimalValue,
    ) -> windows_core::HRESULT,
    pub FromUInt32: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        u32,
        *mut DecimalValue,
    ) -> windows_core::HRESULT,
    pub FromUInt64: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        u64,
        *mut DecimalValue,
    ) -> windows_core::HRESULT,
    pub FromSingle: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        f32,
        *mut DecimalValue,
    ) -> windows_core::HRESULT,
    pub FromDouble: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        f64,
        *mut DecimalValue,
    ) -> windows_core::HRESULT,
    pub FromString: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut DecimalValue,
    ) -> windows_core::HRESULT,
    pub FromStringInvariant: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut DecimalValue,
    ) -> windows_core::HRESULT,
    pub FromStringWithLocale: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut DecimalValue,
    ) -> windows_core::HRESULT,
    pub TryFromString: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut DecimalValue,
        *mut bool,
    ) -> windows_core::HRESULT,
    pub TryFromStringInvariant: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut DecimalValue,
        *mut bool,
    ) -> windows_core::HRESULT,
    pub TryFromStringWithLocale: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut DecimalValue,
        *mut bool,
    ) -> windows_core::HRESULT,
    pub ToBoolean: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        DecimalValue,
        *mut bool,
    ) -> windows_core::HRESULT,
    pub ToInt16: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        DecimalValue,
        *mut i16,
    ) -> windows_core::HRESULT,
    pub ToInt32: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        DecimalValue,
        *mut i32,
    ) -> windows_core::HRESULT,
    pub ToInt64: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        DecimalValue,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub ToUInt8: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        DecimalValue,
        *mut u8,
    ) -> windows_core::HRESULT,
    pub ToUInt16: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        DecimalValue,
        *mut u16,
    ) -> windows_core::HRESULT,
    pub ToUInt32: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        DecimalValue,
        *mut u32,
    ) -> windows_core::HRESULT,
    pub ToUInt64: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        DecimalValue,
        *mut u64,
    ) -> windows_core::HRESULT,
    pub ToSingle: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        DecimalValue,
        *mut f32,
    ) -> windows_core::HRESULT,
    pub ToDouble: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        DecimalValue,
        *mut f64,
    ) -> windows_core::HRESULT,
    pub ToString: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        DecimalValue,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ToStringInvariant: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        DecimalValue,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ToStringWithLocale: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        DecimalValue,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Equals: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        DecimalValue,
        DecimalValue,
        *mut bool,
    ) -> windows_core::HRESULT,
    pub Compare: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        DecimalValue,
        DecimalValue,
        *mut i32,
    ) -> windows_core::HRESULT,
    pub IsValid: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        DecimalValue,
        *mut bool,
    ) -> windows_core::HRESULT,
    pub IsInteger: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        DecimalValue,
        *mut bool,
    ) -> windows_core::HRESULT,
    pub Scale: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        DecimalValue,
        *mut u8,
    ) -> windows_core::HRESULT,
    pub Sign: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        DecimalValue,
        *mut i32,
    ) -> windows_core::HRESULT,
    pub MaxScale:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut u8) -> windows_core::HRESULT,
    pub MaxValue: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut DecimalValue,
    ) -> windows_core::HRESULT,
    pub MinValue: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut DecimalValue,
    ) -> windows_core::HRESULT,
    pub Negate: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        DecimalValue,
        *mut DecimalValue,
    ) -> windows_core::HRESULT,
    pub Abs: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        DecimalValue,
        *mut DecimalValue,
    ) -> windows_core::HRESULT,
    pub Truncate: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        DecimalValue,
        *mut DecimalValue,
    ) -> windows_core::HRESULT,
    pub Floor: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        DecimalValue,
        *mut DecimalValue,
    ) -> windows_core::HRESULT,
    pub Ceiling: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        DecimalValue,
        *mut DecimalValue,
    ) -> windows_core::HRESULT,
    pub Round: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        DecimalValue,
        i32,
        *mut DecimalValue,
    ) -> windows_core::HRESULT,
    pub Clamp: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        DecimalValue,
        DecimalValue,
        DecimalValue,
        *mut DecimalValue,
    ) -> windows_core::HRESULT,
    pub Add: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        DecimalValue,
        DecimalValue,
        *mut DecimalValue,
    ) -> windows_core::HRESULT,
    pub Subtract: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        DecimalValue,
        DecimalValue,
        *mut DecimalValue,
    ) -> windows_core::HRESULT,
    pub Multiply: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        DecimalValue,
        DecimalValue,
        *mut DecimalValue,
    ) -> windows_core::HRESULT,
    pub Divide: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        DecimalValue,
        DecimalValue,
        *mut DecimalValue,
    ) -> windows_core::HRESULT,
    pub Modulo: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        DecimalValue,
        DecimalValue,
        *mut DecimalValue,
    ) -> windows_core::HRESULT,
}
