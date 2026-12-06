pub mod Windows {
    pub mod Foundation {
        windows_core::imp::define_winrt_interface!(IClosable, IClosable_Vtbl, 0x30d5a829_7fa4_4026_83bb_d75bae4ea99e);
        windows_core::imp::interface_hierarchy!(IClosable, windows_core::IUnknown, windows_core::IInspectable);
        impl IClosable {
            pub fn Close(&self) -> windows_core::Result<()> {
                unsafe { (windows_core::Interface::vtable(self).Close)(windows_core::Interface::as_raw(self)).ok() }
            }
        }
        #[repr(C)]
        pub struct IClosable_Vtbl {
            pub base__: windows_core::IInspectable_Vtbl,
            pub Close: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
        }
        windows_core::imp::define_winrt_interface!(
            IPropertyValueStatics,
            IPropertyValueStatics_Vtbl,
            0x629bdbc8_d932_4ff4_96b9_8d96c5c1e858
        );
        #[repr(C)]
        pub struct IPropertyValueStatics_Vtbl {
            pub base__: windows_core::IInspectable_Vtbl,
            pub CreateEmpty:
                unsafe extern "system" fn(*mut core::ffi::c_void, *mut *mut core::ffi::c_void) -> windows_core::HRESULT,
            pub CreateUInt8: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                u8,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CreateInt16: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                i16,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CreateUInt16: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                u16,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CreateInt32: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                i32,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CreateUInt32: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                u32,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CreateInt64: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                i64,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CreateUInt64: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                u64,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CreateSingle: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                f32,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CreateDouble: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                f64,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CreateChar16: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                u16,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CreateBoolean: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                bool,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CreateString: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *mut core::ffi::c_void,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CreateInspectable: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *mut core::ffi::c_void,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CreateGuid: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                windows_core::GUID,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CreateDateTime: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                windows_time::DateTime,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CreateTimeSpan: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                windows_time::TimeSpan,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CreatePoint: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                Point,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CreateSize: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                Size,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CreateRect: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                Rect,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CreateUInt8Array: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                u32,
                *const u8,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CreateInt16Array: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                u32,
                *const i16,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CreateUInt16Array: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                u32,
                *const u16,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CreateInt32Array: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                u32,
                *const i32,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CreateUInt32Array: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                u32,
                *const u32,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CreateInt64Array: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                u32,
                *const i64,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CreateUInt64Array: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                u32,
                *const u64,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CreateSingleArray: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                u32,
                *const f32,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CreateDoubleArray: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                u32,
                *const f64,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CreateChar16Array: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                u32,
                *const u16,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CreateBooleanArray: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                u32,
                *const bool,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CreateStringArray: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                u32,
                *const windows_core::HSTRING,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CreateInspectableArray: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                u32,
                *const windows_core::IInspectable,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CreateGuidArray: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                u32,
                *const windows_core::GUID,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CreateDateTimeArray: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                u32,
                *const windows_time::DateTime,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CreateTimeSpanArray: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                u32,
                *const windows_time::TimeSpan,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CreatePointArray: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                u32,
                *const Point,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CreateSizeArray: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                u32,
                *const Size,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CreateRectArray: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                u32,
                *const Rect,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
        }
        windows_core::imp::define_winrt_interface!(
            IUriRuntimeClass,
            IUriRuntimeClass_Vtbl,
            0x9e365e57_48b2_4160_956f_c7385120bbfc
        );
        #[repr(C)]
        pub struct IUriRuntimeClass_Vtbl {
            pub base__: windows_core::IInspectable_Vtbl,
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, PartialEq)]
        pub struct Point {
            pub x: f32,
            pub y: f32,
        }
        impl windows_core::imp::TypeKind for Point {
            type TypeKind = windows_core::imp::CopyType;
        }
        impl windows_core::RuntimeType for Point {
            const SIGNATURE: windows_core::imp::ConstBuffer =
                windows_core::imp::ConstBuffer::from_slice(b"struct(Windows.Foundation.Point;f4;f4)");
            const NAME: windows_core::imp::ConstBuffer =
                windows_core::imp::ConstBuffer::from_slice(b"Windows.Foundation.Point");
        }
        pub struct PropertyValue;
        impl PropertyValue {
            pub fn CreateEmpty() -> windows_core::Result<windows_core::IInspectable> {
                Self::IPropertyValueStatics(|this| unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(this).CreateEmpty)(
                        windows_core::Interface::as_raw(this),
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                })
            }
            pub fn CreateUInt8(value: u8) -> windows_core::Result<windows_core::IInspectable> {
                Self::IPropertyValueStatics(|this| unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(this).CreateUInt8)(
                        windows_core::Interface::as_raw(this),
                        value,
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                })
            }
            pub fn CreateInt16(value: i16) -> windows_core::Result<windows_core::IInspectable> {
                Self::IPropertyValueStatics(|this| unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(this).CreateInt16)(
                        windows_core::Interface::as_raw(this),
                        value,
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                })
            }
            pub fn CreateUInt16(value: u16) -> windows_core::Result<windows_core::IInspectable> {
                Self::IPropertyValueStatics(|this| unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(this).CreateUInt16)(
                        windows_core::Interface::as_raw(this),
                        value,
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                })
            }
            pub fn CreateInt32(value: i32) -> windows_core::Result<windows_core::IInspectable> {
                Self::IPropertyValueStatics(|this| unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(this).CreateInt32)(
                        windows_core::Interface::as_raw(this),
                        value,
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                })
            }
            pub fn CreateUInt32(value: u32) -> windows_core::Result<windows_core::IInspectable> {
                Self::IPropertyValueStatics(|this| unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(this).CreateUInt32)(
                        windows_core::Interface::as_raw(this),
                        value,
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                })
            }
            pub fn CreateInt64(value: i64) -> windows_core::Result<windows_core::IInspectable> {
                Self::IPropertyValueStatics(|this| unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(this).CreateInt64)(
                        windows_core::Interface::as_raw(this),
                        value,
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                })
            }
            pub fn CreateUInt64(value: u64) -> windows_core::Result<windows_core::IInspectable> {
                Self::IPropertyValueStatics(|this| unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(this).CreateUInt64)(
                        windows_core::Interface::as_raw(this),
                        value,
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                })
            }
            pub fn CreateSingle(value: f32) -> windows_core::Result<windows_core::IInspectable> {
                Self::IPropertyValueStatics(|this| unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(this).CreateSingle)(
                        windows_core::Interface::as_raw(this),
                        value,
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                })
            }
            pub fn CreateDouble(value: f64) -> windows_core::Result<windows_core::IInspectable> {
                Self::IPropertyValueStatics(|this| unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(this).CreateDouble)(
                        windows_core::Interface::as_raw(this),
                        value,
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                })
            }
            pub fn CreateChar16(value: u16) -> windows_core::Result<windows_core::IInspectable> {
                Self::IPropertyValueStatics(|this| unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(this).CreateChar16)(
                        windows_core::Interface::as_raw(this),
                        value,
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                })
            }
            pub fn CreateBoolean(value: bool) -> windows_core::Result<windows_core::IInspectable> {
                Self::IPropertyValueStatics(|this| unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(this).CreateBoolean)(
                        windows_core::Interface::as_raw(this),
                        value,
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                })
            }
            pub fn CreateString(value: &str) -> windows_core::Result<windows_core::IInspectable> {
                Self::IPropertyValueStatics(|this| unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(this).CreateString)(
                        windows_core::Interface::as_raw(this),
                        core::mem::transmute_copy(&windows_core::HSTRING::from(value)),
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                })
            }
            pub fn CreateInspectable<P0>(value: P0) -> windows_core::Result<windows_core::IInspectable>
            where
                P0: windows_core::Param<windows_core::IInspectable>,
            {
                Self::IPropertyValueStatics(|this| unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(this).CreateInspectable)(
                        windows_core::Interface::as_raw(this),
                        value.param().abi(),
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                })
            }
            pub fn CreateGuid(value: windows_core::GUID) -> windows_core::Result<windows_core::IInspectable> {
                Self::IPropertyValueStatics(|this| unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(this).CreateGuid)(
                        windows_core::Interface::as_raw(this),
                        value,
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                })
            }
            pub fn CreateDateTime(value: windows_time::DateTime) -> windows_core::Result<windows_core::IInspectable> {
                Self::IPropertyValueStatics(|this| unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(this).CreateDateTime)(
                        windows_core::Interface::as_raw(this),
                        value,
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                })
            }
            pub fn CreateTimeSpan(value: windows_time::TimeSpan) -> windows_core::Result<windows_core::IInspectable> {
                Self::IPropertyValueStatics(|this| unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(this).CreateTimeSpan)(
                        windows_core::Interface::as_raw(this),
                        value,
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                })
            }
            pub fn CreatePoint(value: Point) -> windows_core::Result<windows_core::IInspectable> {
                Self::IPropertyValueStatics(|this| unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(this).CreatePoint)(
                        windows_core::Interface::as_raw(this),
                        value,
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                })
            }
            pub fn CreateSize(value: Size) -> windows_core::Result<windows_core::IInspectable> {
                Self::IPropertyValueStatics(|this| unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(this).CreateSize)(
                        windows_core::Interface::as_raw(this),
                        value,
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                })
            }
            pub fn CreateRect(value: Rect) -> windows_core::Result<windows_core::IInspectable> {
                Self::IPropertyValueStatics(|this| unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(this).CreateRect)(
                        windows_core::Interface::as_raw(this),
                        value,
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                })
            }
            pub fn CreateUInt8Array(value: &[u8]) -> windows_core::Result<windows_core::IInspectable> {
                Self::IPropertyValueStatics(|this| unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(this).CreateUInt8Array)(
                        windows_core::Interface::as_raw(this),
                        value.len().try_into().unwrap(),
                        value.as_ptr(),
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                })
            }
            pub fn CreateInt16Array(value: &[i16]) -> windows_core::Result<windows_core::IInspectable> {
                Self::IPropertyValueStatics(|this| unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(this).CreateInt16Array)(
                        windows_core::Interface::as_raw(this),
                        value.len().try_into().unwrap(),
                        value.as_ptr(),
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                })
            }
            pub fn CreateUInt16Array(value: &[u16]) -> windows_core::Result<windows_core::IInspectable> {
                Self::IPropertyValueStatics(|this| unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(this).CreateUInt16Array)(
                        windows_core::Interface::as_raw(this),
                        value.len().try_into().unwrap(),
                        value.as_ptr(),
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                })
            }
            pub fn CreateInt32Array(value: &[i32]) -> windows_core::Result<windows_core::IInspectable> {
                Self::IPropertyValueStatics(|this| unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(this).CreateInt32Array)(
                        windows_core::Interface::as_raw(this),
                        value.len().try_into().unwrap(),
                        value.as_ptr(),
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                })
            }
            pub fn CreateUInt32Array(value: &[u32]) -> windows_core::Result<windows_core::IInspectable> {
                Self::IPropertyValueStatics(|this| unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(this).CreateUInt32Array)(
                        windows_core::Interface::as_raw(this),
                        value.len().try_into().unwrap(),
                        value.as_ptr(),
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                })
            }
            pub fn CreateInt64Array(value: &[i64]) -> windows_core::Result<windows_core::IInspectable> {
                Self::IPropertyValueStatics(|this| unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(this).CreateInt64Array)(
                        windows_core::Interface::as_raw(this),
                        value.len().try_into().unwrap(),
                        value.as_ptr(),
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                })
            }
            pub fn CreateUInt64Array(value: &[u64]) -> windows_core::Result<windows_core::IInspectable> {
                Self::IPropertyValueStatics(|this| unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(this).CreateUInt64Array)(
                        windows_core::Interface::as_raw(this),
                        value.len().try_into().unwrap(),
                        value.as_ptr(),
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                })
            }
            pub fn CreateSingleArray(value: &[f32]) -> windows_core::Result<windows_core::IInspectable> {
                Self::IPropertyValueStatics(|this| unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(this).CreateSingleArray)(
                        windows_core::Interface::as_raw(this),
                        value.len().try_into().unwrap(),
                        value.as_ptr(),
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                })
            }
            pub fn CreateDoubleArray(value: &[f64]) -> windows_core::Result<windows_core::IInspectable> {
                Self::IPropertyValueStatics(|this| unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(this).CreateDoubleArray)(
                        windows_core::Interface::as_raw(this),
                        value.len().try_into().unwrap(),
                        value.as_ptr(),
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                })
            }
            pub fn CreateChar16Array(value: &[u16]) -> windows_core::Result<windows_core::IInspectable> {
                Self::IPropertyValueStatics(|this| unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(this).CreateChar16Array)(
                        windows_core::Interface::as_raw(this),
                        value.len().try_into().unwrap(),
                        value.as_ptr(),
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                })
            }
            pub fn CreateBooleanArray(value: &[bool]) -> windows_core::Result<windows_core::IInspectable> {
                Self::IPropertyValueStatics(|this| unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(this).CreateBooleanArray)(
                        windows_core::Interface::as_raw(this),
                        value.len().try_into().unwrap(),
                        value.as_ptr(),
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                })
            }
            pub fn CreateStringArray(
                value: &[windows_core::HSTRING],
            ) -> windows_core::Result<windows_core::IInspectable> {
                Self::IPropertyValueStatics(|this| unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(this).CreateStringArray)(
                        windows_core::Interface::as_raw(this),
                        value.len().try_into().unwrap(),
                        value.as_ptr().cast(),
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                })
            }
            pub fn CreateInspectableArray(
                value: &[Option<windows_core::IInspectable>],
            ) -> windows_core::Result<windows_core::IInspectable> {
                Self::IPropertyValueStatics(|this| unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(this).CreateInspectableArray)(
                        windows_core::Interface::as_raw(this),
                        value.len().try_into().unwrap(),
                        value.as_ptr().cast(),
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                })
            }
            pub fn CreateGuidArray(value: &[windows_core::GUID]) -> windows_core::Result<windows_core::IInspectable> {
                Self::IPropertyValueStatics(|this| unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(this).CreateGuidArray)(
                        windows_core::Interface::as_raw(this),
                        value.len().try_into().unwrap(),
                        value.as_ptr(),
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                })
            }
            pub fn CreateDateTimeArray(
                value: &[windows_time::DateTime],
            ) -> windows_core::Result<windows_core::IInspectable> {
                Self::IPropertyValueStatics(|this| unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(this).CreateDateTimeArray)(
                        windows_core::Interface::as_raw(this),
                        value.len().try_into().unwrap(),
                        value.as_ptr(),
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                })
            }
            pub fn CreateTimeSpanArray(
                value: &[windows_time::TimeSpan],
            ) -> windows_core::Result<windows_core::IInspectable> {
                Self::IPropertyValueStatics(|this| unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(this).CreateTimeSpanArray)(
                        windows_core::Interface::as_raw(this),
                        value.len().try_into().unwrap(),
                        value.as_ptr(),
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                })
            }
            pub fn CreatePointArray(value: &[Point]) -> windows_core::Result<windows_core::IInspectable> {
                Self::IPropertyValueStatics(|this| unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(this).CreatePointArray)(
                        windows_core::Interface::as_raw(this),
                        value.len().try_into().unwrap(),
                        value.as_ptr(),
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                })
            }
            pub fn CreateSizeArray(value: &[Size]) -> windows_core::Result<windows_core::IInspectable> {
                Self::IPropertyValueStatics(|this| unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(this).CreateSizeArray)(
                        windows_core::Interface::as_raw(this),
                        value.len().try_into().unwrap(),
                        value.as_ptr(),
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                })
            }
            pub fn CreateRectArray(value: &[Rect]) -> windows_core::Result<windows_core::IInspectable> {
                Self::IPropertyValueStatics(|this| unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(this).CreateRectArray)(
                        windows_core::Interface::as_raw(this),
                        value.len().try_into().unwrap(),
                        value.as_ptr(),
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                })
            }
            fn IPropertyValueStatics<R, F: FnOnce(&IPropertyValueStatics) -> windows_core::Result<R>>(
                callback: F,
            ) -> windows_core::Result<R> {
                static SHARED: windows_core::imp::FactoryCache<PropertyValue, IPropertyValueStatics> =
                    windows_core::imp::FactoryCache::new();
                SHARED.call(callback)
            }
        }
        impl windows_core::RuntimeName for PropertyValue {
            const NAME: &'static str = "Windows.Foundation.PropertyValue";
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, PartialEq)]
        pub struct Rect {
            pub x: f32,
            pub y: f32,
            pub width: f32,
            pub height: f32,
        }
        impl windows_core::imp::TypeKind for Rect {
            type TypeKind = windows_core::imp::CopyType;
        }
        impl windows_core::RuntimeType for Rect {
            const SIGNATURE: windows_core::imp::ConstBuffer =
                windows_core::imp::ConstBuffer::from_slice(b"struct(Windows.Foundation.Rect;f4;f4;f4;f4)");
            const NAME: windows_core::imp::ConstBuffer =
                windows_core::imp::ConstBuffer::from_slice(b"Windows.Foundation.Rect");
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, PartialEq)]
        pub struct Size {
            pub width: f32,
            pub height: f32,
        }
        impl windows_core::imp::TypeKind for Size {
            type TypeKind = windows_core::imp::CopyType;
        }
        impl windows_core::RuntimeType for Size {
            const SIGNATURE: windows_core::imp::ConstBuffer =
                windows_core::imp::ConstBuffer::from_slice(b"struct(Windows.Foundation.Size;f4;f4)");
            const NAME: windows_core::imp::ConstBuffer =
                windows_core::imp::ConstBuffer::from_slice(b"Windows.Foundation.Size");
        }
        #[repr(transparent)]
        #[derive(Clone, Debug, Eq, PartialEq)]
        pub struct TypedEventHandler<TSender, TResult>(
            windows_core::IUnknown,
            core::marker::PhantomData<TSender>,
            core::marker::PhantomData<TResult>,
        )
        where
            TSender: windows_core::RuntimeType + 'static,
            TResult: windows_core::RuntimeType + 'static;
        unsafe impl<TSender: windows_core::RuntimeType + 'static, TResult: windows_core::RuntimeType + 'static>
            windows_core::Interface for TypedEventHandler<TSender, TResult>
        {
            type Vtable = TypedEventHandler_Vtbl<TSender, TResult>;
            const IID: windows_core::GUID =
                windows_core::GUID::from_signature(<Self as windows_core::RuntimeType>::SIGNATURE);
        }
        impl<TSender: windows_core::RuntimeType + 'static, TResult: windows_core::RuntimeType + 'static>
            windows_core::RuntimeType for TypedEventHandler<TSender, TResult>
        {
            const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::new()
                .push_slice(b"pinterface({9de1c534-6ae1-11e0-84e1-18a905bcc53f}")
                .push_slice(b";")
                .push_other(TSender::SIGNATURE)
                .push_slice(b";")
                .push_other(TResult::SIGNATURE)
                .push_slice(b")");
        }
        impl<TSender: windows_core::RuntimeType + 'static, TResult: windows_core::RuntimeType + 'static>
            TypedEventHandler<TSender, TResult>
        {
            pub fn new<F: Fn(windows_core::Ref<TSender>, windows_core::Ref<TResult>) + Send + Sync + 'static>(
                invoke: F,
            ) -> Self {
                let com = windows_core::imp::DelegateBox::<Self, F>::new(
                    &crate::bindings::Windows::Foundation::TypedEventHandlerBox::<TSender, TResult, F>::VTABLE,
                    invoke,
                );
                unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
            }
        }
        #[repr(C)]
        pub struct TypedEventHandler_Vtbl<TSender, TResult>
        where
            TSender: windows_core::RuntimeType + 'static,
            TResult: windows_core::RuntimeType + 'static,
        {
            base__: windows_core::IUnknown_Vtbl,
            Invoke: unsafe extern "system" fn(
                this: *mut core::ffi::c_void,
                sender: windows_core::imp::AbiType<TSender>,
                args: windows_core::imp::AbiType<TResult>,
            ) -> windows_core::HRESULT,
            TSender: core::marker::PhantomData<TSender>,
            TResult: core::marker::PhantomData<TResult>,
        }
        pub(crate) struct TypedEventHandlerBox<
            TSender,
            TResult,
            F: Fn(windows_core::Ref<TSender>, windows_core::Ref<TResult>) + Send + Sync + 'static,
        >(core::marker::PhantomData<(TSender, TResult, fn() -> F)>)
        where
            TSender: windows_core::RuntimeType + 'static,
            TResult: windows_core::RuntimeType + 'static;
        impl<
            TSender: windows_core::RuntimeType + 'static,
            TResult: windows_core::RuntimeType + 'static,
            F: Fn(windows_core::Ref<TSender>, windows_core::Ref<TResult>) + Send + Sync + 'static,
        > TypedEventHandlerBox<TSender, TResult, F>
        {
            pub(crate) const VTABLE: TypedEventHandler_Vtbl<TSender, TResult> = TypedEventHandler_Vtbl::<TSender, TResult> {
                base__: windows_core::IUnknown_Vtbl {
                    QueryInterface:
                        windows_core::imp::DelegateBox::<TypedEventHandler<TSender, TResult>, F>::QueryInterface,
                    AddRef: windows_core::imp::DelegateBox::<TypedEventHandler<TSender, TResult>, F>::AddRef,
                    Release: windows_core::imp::DelegateBox::<TypedEventHandler<TSender, TResult>, F>::Release,
                },
                Invoke: Self::Invoke,
                TSender: core::marker::PhantomData::<TSender>,
                TResult: core::marker::PhantomData::<TResult>,
            };
            unsafe extern "system" fn Invoke(
                this: *mut core::ffi::c_void,
                sender: windows_core::imp::AbiType<TSender>,
                args: windows_core::imp::AbiType<TResult>,
            ) -> windows_core::HRESULT {
                unsafe {
                    let this = &*(this as *mut *mut core::ffi::c_void
                        as *mut windows_core::imp::DelegateBox<TypedEventHandler<TSender, TResult>, F>);
                    (this.invoke)(core::mem::transmute_copy(&sender), core::mem::transmute_copy(&args));
                    windows_core::HRESULT(0)
                }
            }
        }
        #[repr(transparent)]
        #[derive(Clone, Debug, Eq, PartialEq)]
        pub struct Uri(windows_core::IUnknown);
        windows_core::imp::interface_hierarchy!(Uri, windows_core::IUnknown, windows_core::IInspectable);
        impl windows_core::RuntimeType for Uri {
            const SIGNATURE: windows_core::imp::ConstBuffer =
                windows_core::imp::ConstBuffer::for_class::<Self, IUriRuntimeClass>();
        }
        unsafe impl windows_core::Interface for Uri {
            type Vtable = <IUriRuntimeClass as windows_core::Interface>::Vtable;
            const IID: windows_core::GUID = <IUriRuntimeClass as windows_core::Interface>::IID;
            const INSPECTABLE: bool = true;
        }
        impl core::ops::Deref for Uri {
            type Target = IUriRuntimeClass;
            fn deref(&self) -> &Self::Target {
                unsafe { core::mem::transmute(self) }
            }
        }
        impl windows_core::RuntimeName for Uri {
            const NAME: &'static str = "Windows.Foundation.Uri";
        }
        unsafe impl Send for Uri {}
        unsafe impl Sync for Uri {}
        pub mod Collections {
            windows_core::imp::define_winrt_interface!(
                IPropertySet,
                IPropertySet_Vtbl,
                0x8a43ed9f_f4e6_4421_acf9_1dab2986820c
            );
            windows_core::imp::interface_hierarchy!(IPropertySet, windows_core::IUnknown, windows_core::IInspectable);
            #[repr(C)]
            pub struct IPropertySet_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
            }
        }
        pub mod Metadata {
            pub struct ApiInformation;
            impl ApiInformation {
                pub fn IsTypePresent(typename: &str) -> windows_core::Result<bool> {
                    Self::IApiInformationStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).IsTypePresent)(
                            windows_core::Interface::as_raw(this),
                            core::mem::transmute_copy(&windows_core::HSTRING::from(typename)),
                            &mut result__,
                        )
                        .map(|| result__)
                    })
                }
                pub fn IsMethodPresent(typename: &str, methodname: &str) -> windows_core::Result<bool> {
                    Self::IApiInformationStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).IsMethodPresent)(
                            windows_core::Interface::as_raw(this),
                            core::mem::transmute_copy(&windows_core::HSTRING::from(typename)),
                            core::mem::transmute_copy(&windows_core::HSTRING::from(methodname)),
                            &mut result__,
                        )
                        .map(|| result__)
                    })
                }
                pub fn IsMethodPresentWithArity(
                    typename: &str,
                    methodname: &str,
                    inputparametercount: u32,
                ) -> windows_core::Result<bool> {
                    Self::IApiInformationStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).IsMethodPresentWithArity)(
                            windows_core::Interface::as_raw(this),
                            core::mem::transmute_copy(&windows_core::HSTRING::from(typename)),
                            core::mem::transmute_copy(&windows_core::HSTRING::from(methodname)),
                            inputparametercount,
                            &mut result__,
                        )
                        .map(|| result__)
                    })
                }
                pub fn IsEventPresent(typename: &str, eventname: &str) -> windows_core::Result<bool> {
                    Self::IApiInformationStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).IsEventPresent)(
                            windows_core::Interface::as_raw(this),
                            core::mem::transmute_copy(&windows_core::HSTRING::from(typename)),
                            core::mem::transmute_copy(&windows_core::HSTRING::from(eventname)),
                            &mut result__,
                        )
                        .map(|| result__)
                    })
                }
                pub fn IsPropertyPresent(typename: &str, propertyname: &str) -> windows_core::Result<bool> {
                    Self::IApiInformationStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).IsPropertyPresent)(
                            windows_core::Interface::as_raw(this),
                            core::mem::transmute_copy(&windows_core::HSTRING::from(typename)),
                            core::mem::transmute_copy(&windows_core::HSTRING::from(propertyname)),
                            &mut result__,
                        )
                        .map(|| result__)
                    })
                }
                pub fn IsReadOnlyPropertyPresent(typename: &str, propertyname: &str) -> windows_core::Result<bool> {
                    Self::IApiInformationStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).IsReadOnlyPropertyPresent)(
                            windows_core::Interface::as_raw(this),
                            core::mem::transmute_copy(&windows_core::HSTRING::from(typename)),
                            core::mem::transmute_copy(&windows_core::HSTRING::from(propertyname)),
                            &mut result__,
                        )
                        .map(|| result__)
                    })
                }
                pub fn IsWriteablePropertyPresent(typename: &str, propertyname: &str) -> windows_core::Result<bool> {
                    Self::IApiInformationStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).IsWriteablePropertyPresent)(
                            windows_core::Interface::as_raw(this),
                            core::mem::transmute_copy(&windows_core::HSTRING::from(typename)),
                            core::mem::transmute_copy(&windows_core::HSTRING::from(propertyname)),
                            &mut result__,
                        )
                        .map(|| result__)
                    })
                }
                pub fn IsEnumNamedValuePresent(enumtypename: &str, valuename: &str) -> windows_core::Result<bool> {
                    Self::IApiInformationStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).IsEnumNamedValuePresent)(
                            windows_core::Interface::as_raw(this),
                            core::mem::transmute_copy(&windows_core::HSTRING::from(enumtypename)),
                            core::mem::transmute_copy(&windows_core::HSTRING::from(valuename)),
                            &mut result__,
                        )
                        .map(|| result__)
                    })
                }
                pub fn IsApiContractPresentByMajor(
                    contractname: &str,
                    majorversion: u16,
                ) -> windows_core::Result<bool> {
                    Self::IApiInformationStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).IsApiContractPresentByMajor)(
                            windows_core::Interface::as_raw(this),
                            core::mem::transmute_copy(&windows_core::HSTRING::from(contractname)),
                            majorversion,
                            &mut result__,
                        )
                        .map(|| result__)
                    })
                }
                pub fn IsApiContractPresentByMajorAndMinor(
                    contractname: &str,
                    majorversion: u16,
                    minorversion: u16,
                ) -> windows_core::Result<bool> {
                    Self::IApiInformationStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).IsApiContractPresentByMajorAndMinor)(
                            windows_core::Interface::as_raw(this),
                            core::mem::transmute_copy(&windows_core::HSTRING::from(contractname)),
                            majorversion,
                            minorversion,
                            &mut result__,
                        )
                        .map(|| result__)
                    })
                }
                fn IApiInformationStatics<R, F: FnOnce(&IApiInformationStatics) -> windows_core::Result<R>>(
                    callback: F,
                ) -> windows_core::Result<R> {
                    static SHARED: windows_core::imp::FactoryCache<ApiInformation, IApiInformationStatics> =
                        windows_core::imp::FactoryCache::new();
                    SHARED.call(callback)
                }
            }
            impl windows_core::RuntimeName for ApiInformation {
                const NAME: &'static str = "Windows.Foundation.Metadata.ApiInformation";
            }
            windows_core::imp::define_winrt_interface!(
                IApiInformationStatics,
                IApiInformationStatics_Vtbl,
                0x997439fe_f681_4a11_b416_c13a47e8ba36
            );
            #[repr(C)]
            pub struct IApiInformationStatics_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub IsTypePresent: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    *mut bool,
                ) -> windows_core::HRESULT,
                pub IsMethodPresent: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    *mut bool,
                ) -> windows_core::HRESULT,
                pub IsMethodPresentWithArity: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    u32,
                    *mut bool,
                ) -> windows_core::HRESULT,
                pub IsEventPresent: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    *mut bool,
                ) -> windows_core::HRESULT,
                pub IsPropertyPresent: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    *mut bool,
                ) -> windows_core::HRESULT,
                pub IsReadOnlyPropertyPresent: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    *mut bool,
                ) -> windows_core::HRESULT,
                pub IsWriteablePropertyPresent: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    *mut bool,
                ) -> windows_core::HRESULT,
                pub IsEnumNamedValuePresent: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    *mut bool,
                ) -> windows_core::HRESULT,
                pub IsApiContractPresentByMajor: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    u16,
                    *mut bool,
                ) -> windows_core::HRESULT,
                pub IsApiContractPresentByMajorAndMinor: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    u16,
                    u16,
                    *mut bool,
                )
                    -> windows_core::HRESULT,
            }
        }
    }
    pub mod Graphics {
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct DisplayId {
            pub value: u64,
        }
        impl windows_core::imp::TypeKind for DisplayId {
            type TypeKind = windows_core::imp::CopyType;
        }
        impl windows_core::RuntimeType for DisplayId {
            const SIGNATURE: windows_core::imp::ConstBuffer =
                windows_core::imp::ConstBuffer::from_slice(b"struct(Windows.Graphics.DisplayId;u8)");
            const NAME: windows_core::imp::ConstBuffer =
                windows_core::imp::ConstBuffer::from_slice(b"Windows.Graphics.DisplayId");
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct RectInt32 {
            pub x: i32,
            pub y: i32,
            pub width: i32,
            pub height: i32,
        }
        impl windows_core::imp::TypeKind for RectInt32 {
            type TypeKind = windows_core::imp::CopyType;
        }
        impl windows_core::RuntimeType for RectInt32 {
            const SIGNATURE: windows_core::imp::ConstBuffer =
                windows_core::imp::ConstBuffer::from_slice(b"struct(Windows.Graphics.RectInt32;i4;i4;i4;i4)");
            const NAME: windows_core::imp::ConstBuffer =
                windows_core::imp::ConstBuffer::from_slice(b"Windows.Graphics.RectInt32");
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct SizeInt32 {
            pub width: i32,
            pub height: i32,
        }
        impl windows_core::imp::TypeKind for SizeInt32 {
            type TypeKind = windows_core::imp::CopyType;
        }
        impl windows_core::RuntimeType for SizeInt32 {
            const SIGNATURE: windows_core::imp::ConstBuffer =
                windows_core::imp::ConstBuffer::from_slice(b"struct(Windows.Graphics.SizeInt32;i4;i4)");
            const NAME: windows_core::imp::ConstBuffer =
                windows_core::imp::ConstBuffer::from_slice(b"Windows.Graphics.SizeInt32");
        }
        pub mod Capture {
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct Direct3D11CaptureFrame(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                Direct3D11CaptureFrame,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            windows_core::imp::required_hierarchy!(Direct3D11CaptureFrame, super::super::Foundation::IClosable);
            impl windows_core::RuntimeType for Direct3D11CaptureFrame {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, IDirect3D11CaptureFrame>();
            }
            unsafe impl windows_core::Interface for Direct3D11CaptureFrame {
                type Vtable = <IDirect3D11CaptureFrame as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID = <IDirect3D11CaptureFrame as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for Direct3D11CaptureFrame {
                type Target = IDirect3D11CaptureFrame;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for Direct3D11CaptureFrame {
                const NAME: &'static str = "Windows.Graphics.Capture.Direct3D11CaptureFrame";
            }
            unsafe impl Send for Direct3D11CaptureFrame {}
            unsafe impl Sync for Direct3D11CaptureFrame {}
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct Direct3D11CaptureFramePool(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                Direct3D11CaptureFramePool,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            windows_core::imp::required_hierarchy!(Direct3D11CaptureFramePool, super::super::Foundation::IClosable);
            impl Direct3D11CaptureFramePool {
                pub fn Create<P0>(
                    device: P0,
                    pixelformat: super::DirectX::DirectXPixelFormat,
                    numberofbuffers: i32,
                    size: super::SizeInt32,
                ) -> windows_core::Result<Self>
                where
                    P0: windows_core::Param<super::DirectX::Direct3D11::IDirect3DDevice>,
                {
                    Self::IDirect3D11CaptureFramePoolStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).Create)(
                            windows_core::Interface::as_raw(this),
                            device.param().abi(),
                            pixelformat,
                            numberofbuffers,
                            size,
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                pub fn CreateFreeThreaded<P0>(
                    device: P0,
                    pixelformat: super::DirectX::DirectXPixelFormat,
                    numberofbuffers: i32,
                    size: super::SizeInt32,
                ) -> windows_core::Result<Self>
                where
                    P0: windows_core::Param<super::DirectX::Direct3D11::IDirect3DDevice>,
                {
                    Self::IDirect3D11CaptureFramePoolStatics2(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).CreateFreeThreaded)(
                            windows_core::Interface::as_raw(this),
                            device.param().abi(),
                            pixelformat,
                            numberofbuffers,
                            size,
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                fn IDirect3D11CaptureFramePoolStatics<
                    R,
                    F: FnOnce(&IDirect3D11CaptureFramePoolStatics) -> windows_core::Result<R>,
                >(
                    callback: F,
                ) -> windows_core::Result<R> {
                    static SHARED: windows_core::imp::FactoryCache<
                        Direct3D11CaptureFramePool,
                        IDirect3D11CaptureFramePoolStatics,
                    > = windows_core::imp::FactoryCache::new();
                    SHARED.call(callback)
                }
                fn IDirect3D11CaptureFramePoolStatics2<
                    R,
                    F: FnOnce(&IDirect3D11CaptureFramePoolStatics2) -> windows_core::Result<R>,
                >(
                    callback: F,
                ) -> windows_core::Result<R> {
                    static SHARED: windows_core::imp::FactoryCache<
                        Direct3D11CaptureFramePool,
                        IDirect3D11CaptureFramePoolStatics2,
                    > = windows_core::imp::FactoryCache::new();
                    SHARED.call(callback)
                }
            }
            impl windows_core::RuntimeType for Direct3D11CaptureFramePool {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, IDirect3D11CaptureFramePool>();
            }
            unsafe impl windows_core::Interface for Direct3D11CaptureFramePool {
                type Vtable = <IDirect3D11CaptureFramePool as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID = <IDirect3D11CaptureFramePool as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for Direct3D11CaptureFramePool {
                type Target = IDirect3D11CaptureFramePool;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for Direct3D11CaptureFramePool {
                const NAME: &'static str = "Windows.Graphics.Capture.Direct3D11CaptureFramePool";
            }
            unsafe impl Send for Direct3D11CaptureFramePool {}
            unsafe impl Sync for Direct3D11CaptureFramePool {}
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct GraphicsCaptureDirtyRegionMode(pub i32);
            impl GraphicsCaptureDirtyRegionMode {
                pub const ReportOnly: Self = Self(0);
                pub const ReportAndRender: Self = Self(1);
            }
            impl windows_core::imp::TypeKind for GraphicsCaptureDirtyRegionMode {
                type TypeKind = windows_core::imp::CopyType;
            }
            impl windows_core::RuntimeType for GraphicsCaptureDirtyRegionMode {
                const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
                    b"enum(Windows.Graphics.Capture.GraphicsCaptureDirtyRegionMode;i4)",
                );
                const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
                    b"Windows.Graphics.Capture.GraphicsCaptureDirtyRegionMode",
                );
            }
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct GraphicsCaptureItem(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                GraphicsCaptureItem,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            impl GraphicsCaptureItem {
                pub fn CreateFromVisual<P0>(visual: P0) -> windows_core::Result<Self>
                where
                    P0: windows_core::Param<super::super::UI::Composition::Visual>,
                {
                    Self::IGraphicsCaptureItemStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).CreateFromVisual)(
                            windows_core::Interface::as_raw(this),
                            visual.param().abi(),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                pub fn TryCreateFromWindowId(windowid: super::super::UI::WindowId) -> windows_core::Result<Self> {
                    Self::IGraphicsCaptureItemStatics2(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).TryCreateFromWindowId)(
                            windows_core::Interface::as_raw(this),
                            windowid,
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                pub fn TryCreateFromDisplayId(displayid: super::DisplayId) -> windows_core::Result<Self> {
                    Self::IGraphicsCaptureItemStatics2(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).TryCreateFromDisplayId)(
                            windows_core::Interface::as_raw(this),
                            displayid,
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                fn IGraphicsCaptureItemStatics<
                    R,
                    F: FnOnce(&IGraphicsCaptureItemStatics) -> windows_core::Result<R>,
                >(
                    callback: F,
                ) -> windows_core::Result<R> {
                    static SHARED: windows_core::imp::FactoryCache<GraphicsCaptureItem, IGraphicsCaptureItemStatics> =
                        windows_core::imp::FactoryCache::new();
                    SHARED.call(callback)
                }
                fn IGraphicsCaptureItemStatics2<
                    R,
                    F: FnOnce(&IGraphicsCaptureItemStatics2) -> windows_core::Result<R>,
                >(
                    callback: F,
                ) -> windows_core::Result<R> {
                    static SHARED: windows_core::imp::FactoryCache<GraphicsCaptureItem, IGraphicsCaptureItemStatics2> =
                        windows_core::imp::FactoryCache::new();
                    SHARED.call(callback)
                }
            }
            impl windows_core::RuntimeType for GraphicsCaptureItem {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, IGraphicsCaptureItem>();
            }
            unsafe impl windows_core::Interface for GraphicsCaptureItem {
                type Vtable = <IGraphicsCaptureItem as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID = <IGraphicsCaptureItem as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for GraphicsCaptureItem {
                type Target = IGraphicsCaptureItem;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for GraphicsCaptureItem {
                const NAME: &'static str = "Windows.Graphics.Capture.GraphicsCaptureItem";
            }
            unsafe impl Send for GraphicsCaptureItem {}
            unsafe impl Sync for GraphicsCaptureItem {}
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct GraphicsCapturePicker(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                GraphicsCapturePicker,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            impl GraphicsCapturePicker {
                pub fn new() -> windows_core::Result<Self> {
                    Self::IActivationFactory(|f| f.ActivateInstance::<Self>())
                }
                fn IActivationFactory<R, F: FnOnce(&windows_core::imp::IGenericFactory) -> windows_core::Result<R>>(
                    callback: F,
                ) -> windows_core::Result<R> {
                    static SHARED: windows_core::imp::FactoryCache<
                        GraphicsCapturePicker,
                        windows_core::imp::IGenericFactory,
                    > = windows_core::imp::FactoryCache::new();
                    SHARED.call(callback)
                }
            }
            impl windows_core::RuntimeType for GraphicsCapturePicker {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, IGraphicsCapturePicker>();
            }
            unsafe impl windows_core::Interface for GraphicsCapturePicker {
                type Vtable = <IGraphicsCapturePicker as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID = <IGraphicsCapturePicker as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for GraphicsCapturePicker {
                type Target = IGraphicsCapturePicker;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for GraphicsCapturePicker {
                const NAME: &'static str = "Windows.Graphics.Capture.GraphicsCapturePicker";
            }
            unsafe impl Send for GraphicsCapturePicker {}
            unsafe impl Sync for GraphicsCapturePicker {}
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct GraphicsCaptureSession(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                GraphicsCaptureSession,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            windows_core::imp::required_hierarchy!(GraphicsCaptureSession, super::super::Foundation::IClosable);
            impl GraphicsCaptureSession {
                pub fn IsSupported() -> windows_core::Result<bool> {
                    Self::IGraphicsCaptureSessionStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).IsSupported)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .map(|| result__)
                    })
                }
                fn IGraphicsCaptureSessionStatics<
                    R,
                    F: FnOnce(&IGraphicsCaptureSessionStatics) -> windows_core::Result<R>,
                >(
                    callback: F,
                ) -> windows_core::Result<R> {
                    static SHARED: windows_core::imp::FactoryCache<
                        GraphicsCaptureSession,
                        IGraphicsCaptureSessionStatics,
                    > = windows_core::imp::FactoryCache::new();
                    SHARED.call(callback)
                }
            }
            impl windows_core::RuntimeType for GraphicsCaptureSession {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, IGraphicsCaptureSession>();
            }
            unsafe impl windows_core::Interface for GraphicsCaptureSession {
                type Vtable = <IGraphicsCaptureSession as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID = <IGraphicsCaptureSession as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for GraphicsCaptureSession {
                type Target = IGraphicsCaptureSession;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for GraphicsCaptureSession {
                const NAME: &'static str = "Windows.Graphics.Capture.GraphicsCaptureSession";
            }
            unsafe impl Send for GraphicsCaptureSession {}
            unsafe impl Sync for GraphicsCaptureSession {}
            windows_core::imp::define_winrt_interface!(
                IDirect3D11CaptureFrame,
                IDirect3D11CaptureFrame_Vtbl,
                0xfa50c623_38da_4b32_acf3_fa9734ad800e
            );
            impl IDirect3D11CaptureFrame {
                pub fn Surface(&self) -> windows_core::Result<super::DirectX::Direct3D11::IDirect3DSurface> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).Surface)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
                pub fn SystemRelativeTime(&self) -> windows_core::Result<windows_time::TimeSpan> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).SystemRelativeTime)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn ContentSize(&self) -> windows_core::Result<super::SizeInt32> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).ContentSize)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
            }
            #[repr(C)]
            pub struct IDirect3D11CaptureFrame_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub Surface: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub SystemRelativeTime: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut windows_time::TimeSpan,
                ) -> windows_core::HRESULT,
                pub ContentSize:
                    unsafe extern "system" fn(*mut core::ffi::c_void, *mut super::SizeInt32) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IDirect3D11CaptureFrame2,
                IDirect3D11CaptureFrame2_Vtbl,
                0x37869cfa_2b48_5ebf_9afb_dffd805defdb
            );
            impl IDirect3D11CaptureFrame2 {
                pub fn DirtyRegions(&self) -> windows_core::Result<windows_collections::IVectorView<super::RectInt32>> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).DirtyRegions)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
                pub fn DirtyRegionMode(&self) -> windows_core::Result<GraphicsCaptureDirtyRegionMode> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).DirtyRegionMode)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
            }
            #[repr(C)]
            pub struct IDirect3D11CaptureFrame2_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub DirtyRegions: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub DirtyRegionMode: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut GraphicsCaptureDirtyRegionMode,
                ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IDirect3D11CaptureFrame3,
                IDirect3D11CaptureFrame3_Vtbl,
                0x71616dc8_fea5_5741_a3d8_591acc39a9ee
            );
            impl IDirect3D11CaptureFrame3 {
                pub fn ConfigurationIteration(&self) -> windows_core::Result<u64> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).ConfigurationIteration)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
            }
            #[repr(C)]
            pub struct IDirect3D11CaptureFrame3_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub ConfigurationIteration:
                    unsafe extern "system" fn(*mut core::ffi::c_void, *mut u64) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IDirect3D11CaptureFramePool,
                IDirect3D11CaptureFramePool_Vtbl,
                0x24eb6d22_1975_422e_82e7_780dbd8ddf24
            );
            impl IDirect3D11CaptureFramePool {
                pub fn Recreate<P0>(
                    &self,
                    device: P0,
                    pixelformat: super::DirectX::DirectXPixelFormat,
                    numberofbuffers: i32,
                    size: super::SizeInt32,
                ) -> windows_core::Result<()>
                where
                    P0: windows_core::Param<super::DirectX::Direct3D11::IDirect3DDevice>,
                {
                    unsafe {
                        (windows_core::Interface::vtable(self).Recreate)(
                            windows_core::Interface::as_raw(self),
                            device.param().abi(),
                            pixelformat,
                            numberofbuffers,
                            size,
                        )
                        .ok()
                    }
                }
                pub fn TryGetNextFrame(&self) -> windows_core::Result<Direct3D11CaptureFrame> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).TryGetNextFrame)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
                pub fn FrameArrived<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
                where
                    F: Fn(windows_core::Ref<Direct3D11CaptureFramePool>, windows_core::Ref<windows_core::IInspectable>)
                        + Send
                        + Sync
                        + 'static,
                {
                    let handler: super::super::Foundation::TypedEventHandler<
                        Direct3D11CaptureFramePool,
                        windows_core::IInspectable,
                    > = {
                        let com = windows_core::imp::DelegateBox::<
                            super::super::Foundation::TypedEventHandler<
                                Direct3D11CaptureFramePool,
                                windows_core::IInspectable,
                            >,
                            F,
                        >::new(
                            &crate::bindings::Windows::Foundation::TypedEventHandlerBox::<Direct3D11CaptureFramePool, windows_core::IInspectable, F>::VTABLE,
                            handler,
                        );
                        unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
                    };
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        let token__ = (windows_core::Interface::vtable(self).FrameArrived)(
                            windows_core::Interface::as_raw(self),
                            windows_core::Interface::as_raw(&handler),
                            &mut result__,
                        )
                        .map(|| result__)?;
                        Ok(windows_core::EventRevoker::new(
                            self.clone(),
                            token__,
                            windows_core::Interface::vtable(self).RemoveFrameArrived,
                        ))
                    }
                }
                pub fn CreateCaptureSession<P0>(&self, item: P0) -> windows_core::Result<GraphicsCaptureSession>
                where
                    P0: windows_core::Param<GraphicsCaptureItem>,
                {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).CreateCaptureSession)(
                            windows_core::Interface::as_raw(self),
                            item.param().abi(),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
                pub fn DispatcherQueue(&self) -> windows_core::Result<super::super::System::DispatcherQueue> {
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
            #[repr(C)]
            pub struct IDirect3D11CaptureFramePool_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub Recreate: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    super::DirectX::DirectXPixelFormat,
                    i32,
                    super::SizeInt32,
                ) -> windows_core::HRESULT,
                pub TryGetNextFrame: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub FrameArrived: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    *mut i64,
                ) -> windows_core::HRESULT,
                pub RemoveFrameArrived: unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
                pub CreateCaptureSession: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub DispatcherQueue: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IDirect3D11CaptureFramePoolStatics,
                IDirect3D11CaptureFramePoolStatics_Vtbl,
                0x7784056a_67aa_4d53_ae54_1088d5a8ca21
            );
            #[repr(C)]
            pub struct IDirect3D11CaptureFramePoolStatics_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub Create: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    super::DirectX::DirectXPixelFormat,
                    i32,
                    super::SizeInt32,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IDirect3D11CaptureFramePoolStatics2,
                IDirect3D11CaptureFramePoolStatics2_Vtbl,
                0x589b103f_6bbc_5df5_a991_02e28b3b66d5
            );
            #[repr(C)]
            pub struct IDirect3D11CaptureFramePoolStatics2_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub CreateFreeThreaded: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    super::DirectX::DirectXPixelFormat,
                    i32,
                    super::SizeInt32,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IGraphicsCaptureItem,
                IGraphicsCaptureItem_Vtbl,
                0x79c3f95b_31f7_4ec2_a464_632ef5d30760
            );
            impl IGraphicsCaptureItem {
                pub fn DisplayName(&self) -> windows_core::Result<String> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).DisplayName)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                    }
                }
                pub fn Size(&self) -> windows_core::Result<super::SizeInt32> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).Size)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn Closed<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
                where
                    F: Fn(windows_core::Ref<GraphicsCaptureItem>, windows_core::Ref<windows_core::IInspectable>)
                        + Send
                        + Sync
                        + 'static,
                {
                    let handler: super::super::Foundation::TypedEventHandler<
                        GraphicsCaptureItem,
                        windows_core::IInspectable,
                    > = {
                        let com = windows_core::imp::DelegateBox::<
                            super::super::Foundation::TypedEventHandler<
                                GraphicsCaptureItem,
                                windows_core::IInspectable,
                            >,
                            F,
                        >::new(
                            &crate::bindings::Windows::Foundation::TypedEventHandlerBox::<GraphicsCaptureItem, windows_core::IInspectable, F>::VTABLE,
                            handler,
                        );
                        unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
                    };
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
            }
            #[repr(C)]
            pub struct IGraphicsCaptureItem_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub DisplayName: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub Size:
                    unsafe extern "system" fn(*mut core::ffi::c_void, *mut super::SizeInt32) -> windows_core::HRESULT,
                pub Closed: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    *mut i64,
                ) -> windows_core::HRESULT,
                pub RemoveClosed: unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IGraphicsCaptureItemStatics,
                IGraphicsCaptureItemStatics_Vtbl,
                0xa87ebea5_457c_5788_ab47_0cf1d3637e74
            );
            #[repr(C)]
            pub struct IGraphicsCaptureItemStatics_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub CreateFromVisual: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IGraphicsCaptureItemStatics2,
                IGraphicsCaptureItemStatics2_Vtbl,
                0x3b92acc9_e584_5862_bf5c_9c316c6d2dbb
            );
            #[repr(C)]
            pub struct IGraphicsCaptureItemStatics2_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub TryCreateFromWindowId: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    super::super::UI::WindowId,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub TryCreateFromDisplayId: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    super::DisplayId,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IGraphicsCapturePicker,
                IGraphicsCapturePicker_Vtbl,
                0x5a1711b3_ad79_4b4a_9336_1318fdde3539
            );
            impl IGraphicsCapturePicker {
                pub fn PickSingleItemAsync(
                    &self,
                ) -> windows_core::Result<windows_future::IAsyncOperation<GraphicsCaptureItem>> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).PickSingleItemAsync)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
            }
            #[repr(C)]
            pub struct IGraphicsCapturePicker_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub PickSingleItemAsync: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IGraphicsCaptureSession,
                IGraphicsCaptureSession_Vtbl,
                0x814e42a9_f70f_4ad7_939b_fddcc6eb880d
            );
            impl IGraphicsCaptureSession {
                pub fn StartCapture(&self) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).StartCapture)(windows_core::Interface::as_raw(self)).ok()
                    }
                }
            }
            #[repr(C)]
            pub struct IGraphicsCaptureSession_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub StartCapture: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IGraphicsCaptureSession2,
                IGraphicsCaptureSession2_Vtbl,
                0x2c39ae40_7d2e_5044_804e_8b6799d4cf9e
            );
            impl IGraphicsCaptureSession2 {
                pub fn IsCursorCaptureEnabled(&self) -> windows_core::Result<bool> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).IsCursorCaptureEnabled)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn SetIsCursorCaptureEnabled(&self, value: bool) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetIsCursorCaptureEnabled)(
                            windows_core::Interface::as_raw(self),
                            value,
                        )
                        .ok()
                    }
                }
            }
            #[repr(C)]
            pub struct IGraphicsCaptureSession2_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub IsCursorCaptureEnabled:
                    unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
                pub SetIsCursorCaptureEnabled:
                    unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IGraphicsCaptureSession3,
                IGraphicsCaptureSession3_Vtbl,
                0xf2cdd966_22ae_5ea1_9596_3a289344c3be
            );
            impl IGraphicsCaptureSession3 {
                pub fn IsBorderRequired(&self) -> windows_core::Result<bool> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).IsBorderRequired)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn SetIsBorderRequired(&self, value: bool) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetIsBorderRequired)(
                            windows_core::Interface::as_raw(self),
                            value,
                        )
                        .ok()
                    }
                }
            }
            #[repr(C)]
            pub struct IGraphicsCaptureSession3_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub IsBorderRequired:
                    unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
                pub SetIsBorderRequired:
                    unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IGraphicsCaptureSession4,
                IGraphicsCaptureSession4_Vtbl,
                0xae99813c_c257_5759_8ed0_668c9b557ed4
            );
            impl IGraphicsCaptureSession4 {
                pub fn DirtyRegionMode(&self) -> windows_core::Result<GraphicsCaptureDirtyRegionMode> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).DirtyRegionMode)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn SetDirtyRegionMode(&self, value: GraphicsCaptureDirtyRegionMode) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetDirtyRegionMode)(
                            windows_core::Interface::as_raw(self),
                            value,
                        )
                        .ok()
                    }
                }
            }
            #[repr(C)]
            pub struct IGraphicsCaptureSession4_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub DirtyRegionMode: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut GraphicsCaptureDirtyRegionMode,
                ) -> windows_core::HRESULT,
                pub SetDirtyRegionMode: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    GraphicsCaptureDirtyRegionMode,
                ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IGraphicsCaptureSession5,
                IGraphicsCaptureSession5_Vtbl,
                0x67c0ea62_1f85_5061_925a_239be0ac09cb
            );
            impl IGraphicsCaptureSession5 {
                pub fn MinUpdateInterval(&self) -> windows_core::Result<windows_time::TimeSpan> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).MinUpdateInterval)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn SetMinUpdateInterval(&self, value: windows_time::TimeSpan) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetMinUpdateInterval)(
                            windows_core::Interface::as_raw(self),
                            value,
                        )
                        .ok()
                    }
                }
            }
            #[repr(C)]
            pub struct IGraphicsCaptureSession5_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub MinUpdateInterval: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut windows_time::TimeSpan,
                ) -> windows_core::HRESULT,
                pub SetMinUpdateInterval:
                    unsafe extern "system" fn(*mut core::ffi::c_void, windows_time::TimeSpan) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IGraphicsCaptureSession6,
                IGraphicsCaptureSession6_Vtbl,
                0xd7419236_be20_5e9f_bcd6_c4e98fd6afdc
            );
            impl IGraphicsCaptureSession6 {
                pub fn IncludeSecondaryWindows(&self) -> windows_core::Result<bool> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).IncludeSecondaryWindows)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn SetIncludeSecondaryWindows(&self, value: bool) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetIncludeSecondaryWindows)(
                            windows_core::Interface::as_raw(self),
                            value,
                        )
                        .ok()
                    }
                }
            }
            #[repr(C)]
            pub struct IGraphicsCaptureSession6_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub IncludeSecondaryWindows:
                    unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
                pub SetIncludeSecondaryWindows:
                    unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IGraphicsCaptureSession7,
                IGraphicsCaptureSession7_Vtbl,
                0x82d1aa4d_4366_543e_a6d0_a4805e6bcf2c
            );
            impl IGraphicsCaptureSession7 {
                pub fn ConfigurationIteration(&self) -> windows_core::Result<u64> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).ConfigurationIteration)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
            }
            #[repr(C)]
            pub struct IGraphicsCaptureSession7_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub ConfigurationIteration:
                    unsafe extern "system" fn(*mut core::ffi::c_void, *mut u64) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IGraphicsCaptureSessionStatics,
                IGraphicsCaptureSessionStatics_Vtbl,
                0x2224a540_5974_49aa_b232_0882536f4cb5
            );
            #[repr(C)]
            pub struct IGraphicsCaptureSessionStatics_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub IsSupported: unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
            }
        }
        pub mod DirectX {
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct DirectXPixelFormat(pub i32);
            impl DirectXPixelFormat {
                pub const Unknown: Self = Self(0);
                pub const R32G32B32A32Typeless: Self = Self(1);
                pub const R32G32B32A32Float: Self = Self(2);
                pub const R32G32B32A32UInt: Self = Self(3);
                pub const R32G32B32A32Int: Self = Self(4);
                pub const R32G32B32Typeless: Self = Self(5);
                pub const R32G32B32Float: Self = Self(6);
                pub const R32G32B32UInt: Self = Self(7);
                pub const R32G32B32Int: Self = Self(8);
                pub const R16G16B16A16Typeless: Self = Self(9);
                pub const R16G16B16A16Float: Self = Self(10);
                pub const R16G16B16A16UIntNormalized: Self = Self(11);
                pub const R16G16B16A16UInt: Self = Self(12);
                pub const R16G16B16A16IntNormalized: Self = Self(13);
                pub const R16G16B16A16Int: Self = Self(14);
                pub const R32G32Typeless: Self = Self(15);
                pub const R32G32Float: Self = Self(16);
                pub const R32G32UInt: Self = Self(17);
                pub const R32G32Int: Self = Self(18);
                pub const R32G8X24Typeless: Self = Self(19);
                pub const D32FloatS8X24UInt: Self = Self(20);
                pub const R32FloatX8X24Typeless: Self = Self(21);
                pub const X32TypelessG8X24UInt: Self = Self(22);
                pub const R10G10B10A2Typeless: Self = Self(23);
                pub const R10G10B10A2UIntNormalized: Self = Self(24);
                pub const R10G10B10A2UInt: Self = Self(25);
                pub const R11G11B10Float: Self = Self(26);
                pub const R8G8B8A8Typeless: Self = Self(27);
                pub const R8G8B8A8UIntNormalized: Self = Self(28);
                pub const R8G8B8A8UIntNormalizedSrgb: Self = Self(29);
                pub const R8G8B8A8UInt: Self = Self(30);
                pub const R8G8B8A8IntNormalized: Self = Self(31);
                pub const R8G8B8A8Int: Self = Self(32);
                pub const R16G16Typeless: Self = Self(33);
                pub const R16G16Float: Self = Self(34);
                pub const R16G16UIntNormalized: Self = Self(35);
                pub const R16G16UInt: Self = Self(36);
                pub const R16G16IntNormalized: Self = Self(37);
                pub const R16G16Int: Self = Self(38);
                pub const R32Typeless: Self = Self(39);
                pub const D32Float: Self = Self(40);
                pub const R32Float: Self = Self(41);
                pub const R32UInt: Self = Self(42);
                pub const R32Int: Self = Self(43);
                pub const R24G8Typeless: Self = Self(44);
                pub const D24UIntNormalizedS8UInt: Self = Self(45);
                pub const R24UIntNormalizedX8Typeless: Self = Self(46);
                pub const X24TypelessG8UInt: Self = Self(47);
                pub const R8G8Typeless: Self = Self(48);
                pub const R8G8UIntNormalized: Self = Self(49);
                pub const R8G8UInt: Self = Self(50);
                pub const R8G8IntNormalized: Self = Self(51);
                pub const R8G8Int: Self = Self(52);
                pub const R16Typeless: Self = Self(53);
                pub const R16Float: Self = Self(54);
                pub const D16UIntNormalized: Self = Self(55);
                pub const R16UIntNormalized: Self = Self(56);
                pub const R16UInt: Self = Self(57);
                pub const R16IntNormalized: Self = Self(58);
                pub const R16Int: Self = Self(59);
                pub const R8Typeless: Self = Self(60);
                pub const R8UIntNormalized: Self = Self(61);
                pub const R8UInt: Self = Self(62);
                pub const R8IntNormalized: Self = Self(63);
                pub const R8Int: Self = Self(64);
                pub const A8UIntNormalized: Self = Self(65);
                pub const R1UIntNormalized: Self = Self(66);
                pub const R9G9B9E5SharedExponent: Self = Self(67);
                pub const R8G8B8G8UIntNormalized: Self = Self(68);
                pub const G8R8G8B8UIntNormalized: Self = Self(69);
                pub const BC1Typeless: Self = Self(70);
                pub const BC1UIntNormalized: Self = Self(71);
                pub const BC1UIntNormalizedSrgb: Self = Self(72);
                pub const BC2Typeless: Self = Self(73);
                pub const BC2UIntNormalized: Self = Self(74);
                pub const BC2UIntNormalizedSrgb: Self = Self(75);
                pub const BC3Typeless: Self = Self(76);
                pub const BC3UIntNormalized: Self = Self(77);
                pub const BC3UIntNormalizedSrgb: Self = Self(78);
                pub const BC4Typeless: Self = Self(79);
                pub const BC4UIntNormalized: Self = Self(80);
                pub const BC4IntNormalized: Self = Self(81);
                pub const BC5Typeless: Self = Self(82);
                pub const BC5UIntNormalized: Self = Self(83);
                pub const BC5IntNormalized: Self = Self(84);
                pub const B5G6R5UIntNormalized: Self = Self(85);
                pub const B5G5R5A1UIntNormalized: Self = Self(86);
                pub const B8G8R8A8UIntNormalized: Self = Self(87);
                pub const B8G8R8X8UIntNormalized: Self = Self(88);
                pub const R10G10B10XRBiasA2UIntNormalized: Self = Self(89);
                pub const B8G8R8A8Typeless: Self = Self(90);
                pub const B8G8R8A8UIntNormalizedSrgb: Self = Self(91);
                pub const B8G8R8X8Typeless: Self = Self(92);
                pub const B8G8R8X8UIntNormalizedSrgb: Self = Self(93);
                pub const BC6HTypeless: Self = Self(94);
                pub const BC6H16UnsignedFloat: Self = Self(95);
                pub const BC6H16Float: Self = Self(96);
                pub const BC7Typeless: Self = Self(97);
                pub const BC7UIntNormalized: Self = Self(98);
                pub const BC7UIntNormalizedSrgb: Self = Self(99);
                pub const Ayuv: Self = Self(100);
                pub const Y410: Self = Self(101);
                pub const Y416: Self = Self(102);
                pub const NV12: Self = Self(103);
                pub const P010: Self = Self(104);
                pub const P016: Self = Self(105);
                pub const Opaque420: Self = Self(106);
                pub const Yuy2: Self = Self(107);
                pub const Y210: Self = Self(108);
                pub const Y216: Self = Self(109);
                pub const NV11: Self = Self(110);
                pub const AI44: Self = Self(111);
                pub const IA44: Self = Self(112);
                pub const P8: Self = Self(113);
                pub const A8P8: Self = Self(114);
                pub const B4G4R4A4UIntNormalized: Self = Self(115);
                pub const P208: Self = Self(130);
                pub const V208: Self = Self(131);
                pub const V408: Self = Self(132);
                pub const SamplerFeedbackMinMipOpaque: Self = Self(189);
                pub const SamplerFeedbackMipRegionUsedOpaque: Self = Self(190);
                pub const A4B4G4R4: Self = Self(191);
            }
            impl windows_core::imp::TypeKind for DirectXPixelFormat {
                type TypeKind = windows_core::imp::CopyType;
            }
            impl windows_core::RuntimeType for DirectXPixelFormat {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::from_slice(b"enum(Windows.Graphics.DirectX.DirectXPixelFormat;i4)");
                const NAME: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::from_slice(b"Windows.Graphics.DirectX.DirectXPixelFormat");
            }
            pub mod Direct3D11 {
                #[repr(C)]
                #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
                pub struct Direct3DMultisampleDescription {
                    pub count: i32,
                    pub quality: i32,
                }
                impl windows_core::imp::TypeKind for Direct3DMultisampleDescription {
                    type TypeKind = windows_core::imp::CopyType;
                }
                impl windows_core::RuntimeType for Direct3DMultisampleDescription {
                    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
                        b"struct(Windows.Graphics.DirectX.Direct3D11.Direct3DMultisampleDescription;i4;i4)",
                    );
                    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
                        b"Windows.Graphics.DirectX.Direct3D11.Direct3DMultisampleDescription",
                    );
                }
                #[repr(C)]
                #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
                pub struct Direct3DSurfaceDescription {
                    pub width: i32,
                    pub height: i32,
                    pub format: super::DirectXPixelFormat,
                    pub multisample_description: Direct3DMultisampleDescription,
                }
                impl windows_core::imp::TypeKind for Direct3DSurfaceDescription {
                    type TypeKind = windows_core::imp::CopyType;
                }
                impl windows_core::RuntimeType for Direct3DSurfaceDescription {
                    const SIGNATURE : windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice (b"struct(Windows.Graphics.DirectX.Direct3D11.Direct3DSurfaceDescription;i4;i4;enum(Windows.Graphics.DirectX.DirectXPixelFormat;i4);struct(Windows.Graphics.DirectX.Direct3D11.Direct3DMultisampleDescription;i4;i4))") ;
                    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
                        b"Windows.Graphics.DirectX.Direct3D11.Direct3DSurfaceDescription",
                    );
                }
                windows_core::imp::define_winrt_interface!(
                    IDirect3DDevice,
                    IDirect3DDevice_Vtbl,
                    0xa37624ab_8d5f_4650_9d3e_9eae3d9bc670
                );
                windows_core::imp::interface_hierarchy!(
                    IDirect3DDevice,
                    windows_core::IUnknown,
                    windows_core::IInspectable
                );
                windows_core::imp::required_hierarchy!(IDirect3DDevice, super::super::super::Foundation::IClosable);
                impl IDirect3DDevice {
                    pub fn Trim(&self) -> windows_core::Result<()> {
                        unsafe {
                            (windows_core::Interface::vtable(self).Trim)(windows_core::Interface::as_raw(self)).ok()
                        }
                    }
                }
                #[repr(C)]
                pub struct IDirect3DDevice_Vtbl {
                    pub base__: windows_core::IInspectable_Vtbl,
                    pub Trim: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
                }
                windows_core::imp::define_winrt_interface!(
                    IDirect3DSurface,
                    IDirect3DSurface_Vtbl,
                    0x0bf4a146_13c1_4694_bee3_7abf15eaf586
                );
                windows_core::imp::interface_hierarchy!(
                    IDirect3DSurface,
                    windows_core::IUnknown,
                    windows_core::IInspectable
                );
                windows_core::imp::required_hierarchy!(IDirect3DSurface, super::super::super::Foundation::IClosable);
                impl IDirect3DSurface {
                    pub fn Description(&self) -> windows_core::Result<Direct3DSurfaceDescription> {
                        unsafe {
                            let mut result__ = core::mem::zeroed();
                            (windows_core::Interface::vtable(self).Description)(
                                windows_core::Interface::as_raw(self),
                                &mut result__,
                            )
                            .map(|| result__)
                        }
                    }
                }
                #[repr(C)]
                pub struct IDirect3DSurface_Vtbl {
                    pub base__: windows_core::IInspectable_Vtbl,
                    pub Description: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        *mut Direct3DSurfaceDescription,
                    ) -> windows_core::HRESULT,
                }
            }
        }
        pub mod Imaging {
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct BitmapAlphaMode(pub i32);
            impl BitmapAlphaMode {
                pub const Premultiplied: Self = Self(0);
                pub const Straight: Self = Self(1);
                pub const Ignore: Self = Self(2);
            }
            impl windows_core::imp::TypeKind for BitmapAlphaMode {
                type TypeKind = windows_core::imp::CopyType;
            }
            impl windows_core::RuntimeType for BitmapAlphaMode {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::from_slice(b"enum(Windows.Graphics.Imaging.BitmapAlphaMode;i4)");
                const NAME: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::from_slice(b"Windows.Graphics.Imaging.BitmapAlphaMode");
            }
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct BitmapCodecInformation(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                BitmapCodecInformation,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            impl windows_core::RuntimeType for BitmapCodecInformation {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, IBitmapCodecInformation>();
            }
            unsafe impl windows_core::Interface for BitmapCodecInformation {
                type Vtable = <IBitmapCodecInformation as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID = <IBitmapCodecInformation as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for BitmapCodecInformation {
                type Target = IBitmapCodecInformation;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for BitmapCodecInformation {
                const NAME: &'static str = "Windows.Graphics.Imaging.BitmapCodecInformation";
            }
            unsafe impl Send for BitmapCodecInformation {}
            unsafe impl Sync for BitmapCodecInformation {}
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct BitmapDecoder(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(BitmapDecoder, windows_core::IUnknown, windows_core::IInspectable);
            impl windows_core::RuntimeType for BitmapDecoder {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, IBitmapDecoder>();
            }
            unsafe impl windows_core::Interface for BitmapDecoder {
                type Vtable = <IBitmapDecoder as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID = <IBitmapDecoder as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for BitmapDecoder {
                type Target = IBitmapDecoder;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for BitmapDecoder {
                const NAME: &'static str = "Windows.Graphics.Imaging.BitmapDecoder";
            }
            unsafe impl Send for BitmapDecoder {}
            unsafe impl Sync for BitmapDecoder {}
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct BitmapEncoder(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(BitmapEncoder, windows_core::IUnknown, windows_core::IInspectable);
            impl BitmapEncoder {
                pub fn BmpEncoderId() -> windows_core::Result<windows_core::GUID> {
                    Self::IBitmapEncoderStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).BmpEncoderId)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .map(|| result__)
                    })
                }
                pub fn JpegEncoderId() -> windows_core::Result<windows_core::GUID> {
                    Self::IBitmapEncoderStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).JpegEncoderId)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .map(|| result__)
                    })
                }
                pub fn PngEncoderId() -> windows_core::Result<windows_core::GUID> {
                    Self::IBitmapEncoderStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).PngEncoderId)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .map(|| result__)
                    })
                }
                pub fn TiffEncoderId() -> windows_core::Result<windows_core::GUID> {
                    Self::IBitmapEncoderStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).TiffEncoderId)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .map(|| result__)
                    })
                }
                pub fn GifEncoderId() -> windows_core::Result<windows_core::GUID> {
                    Self::IBitmapEncoderStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).GifEncoderId)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .map(|| result__)
                    })
                }
                pub fn JpegXREncoderId() -> windows_core::Result<windows_core::GUID> {
                    Self::IBitmapEncoderStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).JpegXREncoderId)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .map(|| result__)
                    })
                }
                pub fn GetEncoderInformationEnumerator()
                -> windows_core::Result<windows_collections::IVectorView<BitmapCodecInformation>> {
                    Self::IBitmapEncoderStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).GetEncoderInformationEnumerator)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                pub fn CreateAsync<P1>(
                    encoderid: windows_core::GUID,
                    stream: P1,
                ) -> windows_core::Result<windows_future::IAsyncOperation<Self>>
                where
                    P1: windows_core::Param<super::super::Storage::Streams::IRandomAccessStream>,
                {
                    Self::IBitmapEncoderStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).CreateAsync)(
                            windows_core::Interface::as_raw(this),
                            encoderid,
                            stream.param().abi(),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                pub fn CreateWithEncodingOptionsAsync<P1, P2>(
                    encoderid: windows_core::GUID,
                    stream: P1,
                    encodingoptions: P2,
                ) -> windows_core::Result<windows_future::IAsyncOperation<Self>>
                where
                    P1: windows_core::Param<super::super::Storage::Streams::IRandomAccessStream>,
                    P2: windows_core::Param<
                            windows_collections::IIterable<
                                windows_collections::IKeyValuePair<windows_core::HSTRING, BitmapTypedValue>,
                            >,
                        >,
                {
                    Self::IBitmapEncoderStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).CreateWithEncodingOptionsAsync)(
                            windows_core::Interface::as_raw(this),
                            encoderid,
                            stream.param().abi(),
                            encodingoptions.param().abi(),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                pub fn CreateForTranscodingAsync<P0, P1>(
                    stream: P0,
                    bitmapdecoder: P1,
                ) -> windows_core::Result<windows_future::IAsyncOperation<Self>>
                where
                    P0: windows_core::Param<super::super::Storage::Streams::IRandomAccessStream>,
                    P1: windows_core::Param<BitmapDecoder>,
                {
                    Self::IBitmapEncoderStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).CreateForTranscodingAsync)(
                            windows_core::Interface::as_raw(this),
                            stream.param().abi(),
                            bitmapdecoder.param().abi(),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                pub fn CreateForInPlacePropertyEncodingAsync<P0>(
                    bitmapdecoder: P0,
                ) -> windows_core::Result<windows_future::IAsyncOperation<Self>>
                where
                    P0: windows_core::Param<BitmapDecoder>,
                {
                    Self::IBitmapEncoderStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).CreateForInPlacePropertyEncodingAsync)(
                            windows_core::Interface::as_raw(this),
                            bitmapdecoder.param().abi(),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                pub fn HeifEncoderId() -> windows_core::Result<windows_core::GUID> {
                    Self::IBitmapEncoderStatics2(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).HeifEncoderId)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .map(|| result__)
                    })
                }
                fn IBitmapEncoderStatics<R, F: FnOnce(&IBitmapEncoderStatics) -> windows_core::Result<R>>(
                    callback: F,
                ) -> windows_core::Result<R> {
                    static SHARED: windows_core::imp::FactoryCache<BitmapEncoder, IBitmapEncoderStatics> =
                        windows_core::imp::FactoryCache::new();
                    SHARED.call(callback)
                }
                fn IBitmapEncoderStatics2<R, F: FnOnce(&IBitmapEncoderStatics2) -> windows_core::Result<R>>(
                    callback: F,
                ) -> windows_core::Result<R> {
                    static SHARED: windows_core::imp::FactoryCache<BitmapEncoder, IBitmapEncoderStatics2> =
                        windows_core::imp::FactoryCache::new();
                    SHARED.call(callback)
                }
            }
            impl windows_core::RuntimeType for BitmapEncoder {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, IBitmapEncoder>();
            }
            unsafe impl windows_core::Interface for BitmapEncoder {
                type Vtable = <IBitmapEncoder as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID = <IBitmapEncoder as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for BitmapEncoder {
                type Target = IBitmapEncoder;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for BitmapEncoder {
                const NAME: &'static str = "Windows.Graphics.Imaging.BitmapEncoder";
            }
            unsafe impl Send for BitmapEncoder {}
            unsafe impl Sync for BitmapEncoder {}
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct BitmapPixelFormat(pub i32);
            impl BitmapPixelFormat {
                pub const Unknown: Self = Self(0);
                pub const Rgba16: Self = Self(12);
                pub const Rgba8: Self = Self(30);
                pub const Gray16: Self = Self(57);
                pub const Gray8: Self = Self(62);
                pub const Bgra8: Self = Self(87);
                pub const Nv12: Self = Self(103);
                pub const P010: Self = Self(104);
                pub const Yuy2: Self = Self(107);
            }
            impl windows_core::imp::TypeKind for BitmapPixelFormat {
                type TypeKind = windows_core::imp::CopyType;
            }
            impl windows_core::RuntimeType for BitmapPixelFormat {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::from_slice(b"enum(Windows.Graphics.Imaging.BitmapPixelFormat;i4)");
                const NAME: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::from_slice(b"Windows.Graphics.Imaging.BitmapPixelFormat");
            }
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct BitmapProperties(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                BitmapProperties,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            impl windows_core::RuntimeType for BitmapProperties {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, IBitmapProperties>();
            }
            unsafe impl windows_core::Interface for BitmapProperties {
                type Vtable = <IBitmapProperties as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID = <IBitmapProperties as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for BitmapProperties {
                type Target = IBitmapProperties;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for BitmapProperties {
                const NAME: &'static str = "Windows.Graphics.Imaging.BitmapProperties";
            }
            unsafe impl Send for BitmapProperties {}
            unsafe impl Sync for BitmapProperties {}
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct BitmapTransform(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                BitmapTransform,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            impl windows_core::RuntimeType for BitmapTransform {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, IBitmapTransform>();
            }
            unsafe impl windows_core::Interface for BitmapTransform {
                type Vtable = <IBitmapTransform as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID = <IBitmapTransform as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for BitmapTransform {
                type Target = IBitmapTransform;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for BitmapTransform {
                const NAME: &'static str = "Windows.Graphics.Imaging.BitmapTransform";
            }
            unsafe impl Send for BitmapTransform {}
            unsafe impl Sync for BitmapTransform {}
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct BitmapTypedValue(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                BitmapTypedValue,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            impl windows_core::RuntimeType for BitmapTypedValue {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, IBitmapTypedValue>();
            }
            unsafe impl windows_core::Interface for BitmapTypedValue {
                type Vtable = <IBitmapTypedValue as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID = <IBitmapTypedValue as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for BitmapTypedValue {
                type Target = IBitmapTypedValue;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for BitmapTypedValue {
                const NAME: &'static str = "Windows.Graphics.Imaging.BitmapTypedValue";
            }
            unsafe impl Send for BitmapTypedValue {}
            unsafe impl Sync for BitmapTypedValue {}
            windows_core::imp::define_winrt_interface!(
                IBitmapCodecInformation,
                IBitmapCodecInformation_Vtbl,
                0x400caaf2_c4b0_4392_a3b0_6f6f9ba95cb4
            );
            #[repr(C)]
            pub struct IBitmapCodecInformation_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
            }
            windows_core::imp::define_winrt_interface!(
                IBitmapDecoder,
                IBitmapDecoder_Vtbl,
                0xacef22ba_1d74_4c91_9dfc_9620745233e6
            );
            #[repr(C)]
            pub struct IBitmapDecoder_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
            }
            windows_core::imp::define_winrt_interface!(
                IBitmapEncoder,
                IBitmapEncoder_Vtbl,
                0x2bc468e3_e1f8_4b54_95e8_32919551ce62
            );
            impl IBitmapEncoder {
                pub fn EncoderInformation(&self) -> windows_core::Result<BitmapCodecInformation> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).EncoderInformation)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
                pub fn BitmapProperties(&self) -> windows_core::Result<BitmapProperties> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).BitmapProperties)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
                pub fn BitmapContainerProperties(&self) -> windows_core::Result<BitmapProperties> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).BitmapContainerProperties)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
                pub fn IsThumbnailGenerated(&self) -> windows_core::Result<bool> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).IsThumbnailGenerated)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn SetIsThumbnailGenerated(&self, value: bool) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetIsThumbnailGenerated)(
                            windows_core::Interface::as_raw(self),
                            value,
                        )
                        .ok()
                    }
                }
                pub fn GeneratedThumbnailWidth(&self) -> windows_core::Result<u32> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).GeneratedThumbnailWidth)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn SetGeneratedThumbnailWidth(&self, value: u32) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetGeneratedThumbnailWidth)(
                            windows_core::Interface::as_raw(self),
                            value,
                        )
                        .ok()
                    }
                }
                pub fn GeneratedThumbnailHeight(&self) -> windows_core::Result<u32> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).GeneratedThumbnailHeight)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn SetGeneratedThumbnailHeight(&self, value: u32) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetGeneratedThumbnailHeight)(
                            windows_core::Interface::as_raw(self),
                            value,
                        )
                        .ok()
                    }
                }
                pub fn BitmapTransform(&self) -> windows_core::Result<BitmapTransform> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).BitmapTransform)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
                pub fn SetPixelData(
                    &self,
                    pixelformat: BitmapPixelFormat,
                    alphamode: BitmapAlphaMode,
                    width: u32,
                    height: u32,
                    dpix: f64,
                    dpiy: f64,
                    pixels: &[u8],
                ) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetPixelData)(
                            windows_core::Interface::as_raw(self),
                            pixelformat,
                            alphamode,
                            width,
                            height,
                            dpix,
                            dpiy,
                            pixels.len().try_into().unwrap(),
                            pixels.as_ptr(),
                        )
                        .ok()
                    }
                }
                pub fn GoToNextFrameAsync(&self) -> windows_core::Result<windows_future::IAsyncAction> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).GoToNextFrameAsync)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
                pub fn GoToNextFrameWithEncodingOptionsAsync<P0>(
                    &self,
                    encodingoptions: P0,
                ) -> windows_core::Result<windows_future::IAsyncAction>
                where
                    P0: windows_core::Param<
                            windows_collections::IIterable<
                                windows_collections::IKeyValuePair<windows_core::HSTRING, BitmapTypedValue>,
                            >,
                        >,
                {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).GoToNextFrameWithEncodingOptionsAsync)(
                            windows_core::Interface::as_raw(self),
                            encodingoptions.param().abi(),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
                pub fn FlushAsync(&self) -> windows_core::Result<windows_future::IAsyncAction> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).FlushAsync)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
            }
            #[repr(C)]
            pub struct IBitmapEncoder_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub EncoderInformation: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub BitmapProperties: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub BitmapContainerProperties: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub IsThumbnailGenerated:
                    unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
                pub SetIsThumbnailGenerated:
                    unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
                pub GeneratedThumbnailWidth:
                    unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
                pub SetGeneratedThumbnailWidth:
                    unsafe extern "system" fn(*mut core::ffi::c_void, u32) -> windows_core::HRESULT,
                pub GeneratedThumbnailHeight:
                    unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
                pub SetGeneratedThumbnailHeight:
                    unsafe extern "system" fn(*mut core::ffi::c_void, u32) -> windows_core::HRESULT,
                pub BitmapTransform: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub SetPixelData: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    BitmapPixelFormat,
                    BitmapAlphaMode,
                    u32,
                    u32,
                    f64,
                    f64,
                    u32,
                    *const u8,
                ) -> windows_core::HRESULT,
                pub GoToNextFrameAsync: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub GoToNextFrameWithEncodingOptionsAsync: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                )
                    -> windows_core::HRESULT,
                pub FlushAsync: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IBitmapEncoderStatics,
                IBitmapEncoderStatics_Vtbl,
                0xa74356a7_a4e4_4eb9_8e40_564de7e1ccb2
            );
            #[repr(C)]
            pub struct IBitmapEncoderStatics_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub BmpEncoderId:
                    unsafe extern "system" fn(*mut core::ffi::c_void, *mut windows_core::GUID) -> windows_core::HRESULT,
                pub JpegEncoderId:
                    unsafe extern "system" fn(*mut core::ffi::c_void, *mut windows_core::GUID) -> windows_core::HRESULT,
                pub PngEncoderId:
                    unsafe extern "system" fn(*mut core::ffi::c_void, *mut windows_core::GUID) -> windows_core::HRESULT,
                pub TiffEncoderId:
                    unsafe extern "system" fn(*mut core::ffi::c_void, *mut windows_core::GUID) -> windows_core::HRESULT,
                pub GifEncoderId:
                    unsafe extern "system" fn(*mut core::ffi::c_void, *mut windows_core::GUID) -> windows_core::HRESULT,
                pub JpegXREncoderId:
                    unsafe extern "system" fn(*mut core::ffi::c_void, *mut windows_core::GUID) -> windows_core::HRESULT,
                pub GetEncoderInformationEnumerator: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                )
                    -> windows_core::HRESULT,
                pub CreateAsync: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    windows_core::GUID,
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub CreateWithEncodingOptionsAsync: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    windows_core::GUID,
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub CreateForTranscodingAsync: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub CreateForInPlacePropertyEncodingAsync: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                )
                    -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IBitmapEncoderStatics2,
                IBitmapEncoderStatics2_Vtbl,
                0x33cbc259_fe31_41b1_b812_086d21e87e16
            );
            #[repr(C)]
            pub struct IBitmapEncoderStatics2_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub HeifEncoderId:
                    unsafe extern "system" fn(*mut core::ffi::c_void, *mut windows_core::GUID) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IBitmapEncoderWithSoftwareBitmap,
                IBitmapEncoderWithSoftwareBitmap_Vtbl,
                0x686cd241_4330_4c77_ace4_0334968b1768
            );
            impl IBitmapEncoderWithSoftwareBitmap {
                pub fn SetSoftwareBitmap<P0>(&self, bitmap: P0) -> windows_core::Result<()>
                where
                    P0: windows_core::Param<SoftwareBitmap>,
                {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetSoftwareBitmap)(
                            windows_core::Interface::as_raw(self),
                            bitmap.param().abi(),
                        )
                        .ok()
                    }
                }
            }
            #[repr(C)]
            pub struct IBitmapEncoderWithSoftwareBitmap_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub SetSoftwareBitmap:
                    unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IBitmapProperties,
                IBitmapProperties_Vtbl,
                0xea9f4f1b_b505_4450_a4d1_e8ca94529d8d
            );
            #[repr(C)]
            pub struct IBitmapProperties_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
            }
            windows_core::imp::define_winrt_interface!(
                IBitmapTransform,
                IBitmapTransform_Vtbl,
                0xae755344_e268_4d35_adcf_e995d31a8d34
            );
            #[repr(C)]
            pub struct IBitmapTransform_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
            }
            windows_core::imp::define_winrt_interface!(
                IBitmapTypedValue,
                IBitmapTypedValue_Vtbl,
                0xcd8044a9_2443_4000_b0cd_79316c56f589
            );
            #[repr(C)]
            pub struct IBitmapTypedValue_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
            }
            windows_core::imp::define_winrt_interface!(
                ISoftwareBitmap,
                ISoftwareBitmap_Vtbl,
                0x689e0708_7eef_483f_963f_da938818e073
            );
            #[repr(C)]
            pub struct ISoftwareBitmap_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
            }
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct SoftwareBitmap(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(SoftwareBitmap, windows_core::IUnknown, windows_core::IInspectable);
            impl windows_core::RuntimeType for SoftwareBitmap {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, ISoftwareBitmap>();
            }
            unsafe impl windows_core::Interface for SoftwareBitmap {
                type Vtable = <ISoftwareBitmap as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID = <ISoftwareBitmap as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for SoftwareBitmap {
                type Target = ISoftwareBitmap;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for SoftwareBitmap {
                const NAME: &'static str = "Windows.Graphics.Imaging.SoftwareBitmap";
            }
            unsafe impl Send for SoftwareBitmap {}
            unsafe impl Sync for SoftwareBitmap {}
        }
    }
    pub mod Media {
        pub mod Core {
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct AudioStreamDescriptor(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                AudioStreamDescriptor,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            windows_core::imp::required_hierarchy!(
                AudioStreamDescriptor,
                IMediaStreamDescriptor,
                IMediaStreamDescriptor2
            );
            impl AudioStreamDescriptor {
                pub fn Create<P0>(encodingproperties: P0) -> windows_core::Result<Self>
                where
                    P0: windows_core::Param<super::MediaProperties::AudioEncodingProperties>,
                {
                    Self::IAudioStreamDescriptorFactory(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).Create)(
                            windows_core::Interface::as_raw(this),
                            encodingproperties.param().abi(),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                fn IAudioStreamDescriptorFactory<
                    R,
                    F: FnOnce(&IAudioStreamDescriptorFactory) -> windows_core::Result<R>,
                >(
                    callback: F,
                ) -> windows_core::Result<R> {
                    static SHARED: windows_core::imp::FactoryCache<
                        AudioStreamDescriptor,
                        IAudioStreamDescriptorFactory,
                    > = windows_core::imp::FactoryCache::new();
                    SHARED.call(callback)
                }
            }
            impl windows_core::RuntimeType for AudioStreamDescriptor {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, IAudioStreamDescriptor>();
            }
            unsafe impl windows_core::Interface for AudioStreamDescriptor {
                type Vtable = <IAudioStreamDescriptor as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID = <IAudioStreamDescriptor as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for AudioStreamDescriptor {
                type Target = IAudioStreamDescriptor;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for AudioStreamDescriptor {
                const NAME: &'static str = "Windows.Media.Core.AudioStreamDescriptor";
            }
            unsafe impl Send for AudioStreamDescriptor {}
            unsafe impl Sync for AudioStreamDescriptor {}
            windows_core::imp::define_winrt_interface!(
                IAudioStreamDescriptor,
                IAudioStreamDescriptor_Vtbl,
                0x1e3692e4_4027_4847_a70b_df1d9a2a7b04
            );
            impl IAudioStreamDescriptor {
                pub fn EncodingProperties(
                    &self,
                ) -> windows_core::Result<super::MediaProperties::AudioEncodingProperties> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).EncodingProperties)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
            }
            #[repr(C)]
            pub struct IAudioStreamDescriptor_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub EncodingProperties: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IAudioStreamDescriptor2,
                IAudioStreamDescriptor2_Vtbl,
                0x2e68f1f6_a448_497b_8840_85082665acf9
            );
            impl IAudioStreamDescriptor2 {
                pub fn SetLeadingEncoderPadding(&self, value: Option<u32>) -> windows_core::Result<()> {
                    let value__ = value.map(<windows_reference::IReference<u32> as From<_>>::from);
                    unsafe {
                        (windows_core::Interface::vtable(self).SetLeadingEncoderPadding)(
                            windows_core::Interface::as_raw(self),
                            windows_core::Param::param(value__.as_ref()).abi(),
                        )
                        .ok()
                    }
                }
                pub fn LeadingEncoderPadding(&self) -> windows_core::Result<u32> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).LeadingEncoderPadding)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                        .and_then(|r__: windows_reference::IReference<u32>| r__.Value())
                    }
                }
                pub fn SetTrailingEncoderPadding(&self, value: Option<u32>) -> windows_core::Result<()> {
                    let value__ = value.map(<windows_reference::IReference<u32> as From<_>>::from);
                    unsafe {
                        (windows_core::Interface::vtable(self).SetTrailingEncoderPadding)(
                            windows_core::Interface::as_raw(self),
                            windows_core::Param::param(value__.as_ref()).abi(),
                        )
                        .ok()
                    }
                }
                pub fn TrailingEncoderPadding(&self) -> windows_core::Result<u32> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).TrailingEncoderPadding)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                        .and_then(|r__: windows_reference::IReference<u32>| r__.Value())
                    }
                }
            }
            #[repr(C)]
            pub struct IAudioStreamDescriptor2_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub SetLeadingEncoderPadding:
                    unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> windows_core::HRESULT,
                pub LeadingEncoderPadding: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub SetTrailingEncoderPadding:
                    unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> windows_core::HRESULT,
                pub TrailingEncoderPadding: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IAudioStreamDescriptor3,
                IAudioStreamDescriptor3_Vtbl,
                0x4d220da1_8e83_44ef_8973_2f63e993f36b
            );
            impl IAudioStreamDescriptor3 {
                pub fn Copy(&self) -> windows_core::Result<AudioStreamDescriptor> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).Copy)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
            }
            #[repr(C)]
            pub struct IAudioStreamDescriptor3_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub Copy: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IAudioStreamDescriptorFactory,
                IAudioStreamDescriptorFactory_Vtbl,
                0x4a86ce9e_4cb1_4380_8e0c_83504b7f5bf3
            );
            #[repr(C)]
            pub struct IAudioStreamDescriptorFactory_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub Create: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IMediaSource,
                IMediaSource_Vtbl,
                0xe7bfb599_a09d_4c21_bcdf_20af4f86b3d9
            );
            windows_core::imp::interface_hierarchy!(IMediaSource, windows_core::IUnknown, windows_core::IInspectable);
            #[repr(C)]
            pub struct IMediaSource_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
            }
            windows_core::imp::define_winrt_interface!(
                IMediaStreamDescriptor,
                IMediaStreamDescriptor_Vtbl,
                0x80f16e6e_92f7_451e_97d2_afd80742da70
            );
            windows_core::imp::interface_hierarchy!(
                IMediaStreamDescriptor,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            impl IMediaStreamDescriptor {
                pub fn IsSelected(&self) -> windows_core::Result<bool> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).IsSelected)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn SetName(&self, value: &str) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetName)(
                            windows_core::Interface::as_raw(self),
                            core::mem::transmute_copy(&windows_core::HSTRING::from(value)),
                        )
                        .ok()
                    }
                }
                pub fn Name(&self) -> windows_core::Result<String> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).Name)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                    }
                }
                pub fn SetLanguage(&self, value: &str) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetLanguage)(
                            windows_core::Interface::as_raw(self),
                            core::mem::transmute_copy(&windows_core::HSTRING::from(value)),
                        )
                        .ok()
                    }
                }
                pub fn Language(&self) -> windows_core::Result<String> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).Language)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                    }
                }
            }
            #[repr(C)]
            pub struct IMediaStreamDescriptor_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub IsSelected: unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
                pub SetName:
                    unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> windows_core::HRESULT,
                pub Name: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub SetLanguage:
                    unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> windows_core::HRESULT,
                pub Language: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IMediaStreamDescriptor2,
                IMediaStreamDescriptor2_Vtbl,
                0x5073010f_e8b2_4071_b00b_ebf337a76b58
            );
            windows_core::imp::interface_hierarchy!(
                IMediaStreamDescriptor2,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            impl IMediaStreamDescriptor2 {
                pub fn SetLabel(&self, value: &str) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetLabel)(
                            windows_core::Interface::as_raw(self),
                            core::mem::transmute_copy(&windows_core::HSTRING::from(value)),
                        )
                        .ok()
                    }
                }
                pub fn Label(&self) -> windows_core::Result<String> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).Label)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                    }
                }
            }
            #[repr(C)]
            pub struct IMediaStreamDescriptor2_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub SetLabel:
                    unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> windows_core::HRESULT,
                pub Label: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IMediaStreamSample,
                IMediaStreamSample_Vtbl,
                0x5c8db627_4b80_4361_9837_6cb7481ad9d6
            );
            impl IMediaStreamSample {
                pub fn Processed<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
                where
                    F: Fn(windows_core::Ref<MediaStreamSample>, windows_core::Ref<windows_core::IInspectable>)
                        + Send
                        + Sync
                        + 'static,
                {
                    let handler: super::super::Foundation::TypedEventHandler<
                        MediaStreamSample,
                        windows_core::IInspectable,
                    > = {
                        let com = windows_core::imp::DelegateBox::<
                            super::super::Foundation::TypedEventHandler<MediaStreamSample, windows_core::IInspectable>,
                            F,
                        >::new(
                            &crate::bindings::Windows::Foundation::TypedEventHandlerBox::<MediaStreamSample, windows_core::IInspectable, F>::VTABLE,
                            handler,
                        );
                        unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
                    };
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        let token__ = (windows_core::Interface::vtable(self).Processed)(
                            windows_core::Interface::as_raw(self),
                            windows_core::Interface::as_raw(&handler),
                            &mut result__,
                        )
                        .map(|| result__)?;
                        Ok(windows_core::EventRevoker::new(
                            self.clone(),
                            token__,
                            windows_core::Interface::vtable(self).RemoveProcessed,
                        ))
                    }
                }
                pub fn Buffer(&self) -> windows_core::Result<super::super::Storage::Streams::Buffer> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).Buffer)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
                pub fn Timestamp(&self) -> windows_core::Result<windows_time::TimeSpan> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).Timestamp)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn ExtendedProperties(&self) -> windows_core::Result<MediaStreamSamplePropertySet> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).ExtendedProperties)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
                pub fn Protection(&self) -> windows_core::Result<MediaStreamSampleProtectionProperties> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).Protection)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
                pub fn SetDecodeTimestamp(&self, value: windows_time::TimeSpan) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetDecodeTimestamp)(
                            windows_core::Interface::as_raw(self),
                            value,
                        )
                        .ok()
                    }
                }
                pub fn DecodeTimestamp(&self) -> windows_core::Result<windows_time::TimeSpan> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).DecodeTimestamp)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn SetDuration(&self, value: windows_time::TimeSpan) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetDuration)(
                            windows_core::Interface::as_raw(self),
                            value,
                        )
                        .ok()
                    }
                }
                pub fn Duration(&self) -> windows_core::Result<windows_time::TimeSpan> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).Duration)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn SetKeyFrame(&self, value: bool) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetKeyFrame)(
                            windows_core::Interface::as_raw(self),
                            value,
                        )
                        .ok()
                    }
                }
                pub fn KeyFrame(&self) -> windows_core::Result<bool> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).KeyFrame)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn SetDiscontinuous(&self, value: bool) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetDiscontinuous)(
                            windows_core::Interface::as_raw(self),
                            value,
                        )
                        .ok()
                    }
                }
                pub fn Discontinuous(&self) -> windows_core::Result<bool> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).Discontinuous)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
            }
            #[repr(C)]
            pub struct IMediaStreamSample_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub Processed: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    *mut i64,
                ) -> windows_core::HRESULT,
                pub RemoveProcessed: unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
                pub Buffer: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub Timestamp: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut windows_time::TimeSpan,
                ) -> windows_core::HRESULT,
                pub ExtendedProperties: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub Protection: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub SetDecodeTimestamp:
                    unsafe extern "system" fn(*mut core::ffi::c_void, windows_time::TimeSpan) -> windows_core::HRESULT,
                pub DecodeTimestamp: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut windows_time::TimeSpan,
                ) -> windows_core::HRESULT,
                pub SetDuration:
                    unsafe extern "system" fn(*mut core::ffi::c_void, windows_time::TimeSpan) -> windows_core::HRESULT,
                pub Duration: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut windows_time::TimeSpan,
                ) -> windows_core::HRESULT,
                pub SetKeyFrame: unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
                pub KeyFrame: unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
                pub SetDiscontinuous: unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
                pub Discontinuous:
                    unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IMediaStreamSample2,
                IMediaStreamSample2_Vtbl,
                0x45078691_fce8_4746_a1c8_10c25d3d7cd3
            );
            impl IMediaStreamSample2 {
                pub fn Direct3D11Surface(
                    &self,
                ) -> windows_core::Result<super::super::Graphics::DirectX::Direct3D11::IDirect3DSurface>
                {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).Direct3D11Surface)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
            }
            #[repr(C)]
            pub struct IMediaStreamSample2_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub Direct3D11Surface: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IMediaStreamSampleProtectionProperties,
                IMediaStreamSampleProtectionProperties_Vtbl,
                0x4eb88292_ecdf_493e_841d_dd4add7caca2
            );
            #[repr(C)]
            pub struct IMediaStreamSampleProtectionProperties_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
            }
            windows_core::imp::define_winrt_interface!(
                IMediaStreamSampleStatics,
                IMediaStreamSampleStatics_Vtbl,
                0xdfdf218f_a6cf_4579_be41_73dd941ad972
            );
            #[repr(C)]
            pub struct IMediaStreamSampleStatics_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub CreateFromBuffer: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    windows_time::TimeSpan,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub CreateFromStreamAsync: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    u32,
                    windows_time::TimeSpan,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IMediaStreamSampleStatics2,
                IMediaStreamSampleStatics2_Vtbl,
                0x9efe9521_6d46_494c_a2f8_d662922e2dd7
            );
            #[repr(C)]
            pub struct IMediaStreamSampleStatics2_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub CreateFromDirect3D11Surface: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    windows_time::TimeSpan,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IMediaStreamSource,
                IMediaStreamSource_Vtbl,
                0x3712d543_45eb_4138_aa62_c01e26f3843f
            );
            impl IMediaStreamSource {
                pub fn Closed<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
                where
                    F: Fn(windows_core::Ref<MediaStreamSource>, windows_core::Ref<MediaStreamSourceClosedEventArgs>)
                        + Send
                        + Sync
                        + 'static,
                {
                    let handler: super::super::Foundation::TypedEventHandler<
                        MediaStreamSource,
                        MediaStreamSourceClosedEventArgs,
                    > = {
                        let com = windows_core::imp::DelegateBox::<
                            super::super::Foundation::TypedEventHandler<
                                MediaStreamSource,
                                MediaStreamSourceClosedEventArgs,
                            >,
                            F,
                        >::new(
                            &crate::bindings::Windows::Foundation::TypedEventHandlerBox::<MediaStreamSource, MediaStreamSourceClosedEventArgs, F>::VTABLE,
                            handler,
                        );
                        unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
                    };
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
                pub fn Starting<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
                where
                    F: Fn(windows_core::Ref<MediaStreamSource>, windows_core::Ref<MediaStreamSourceStartingEventArgs>)
                        + Send
                        + Sync
                        + 'static,
                {
                    let handler: super::super::Foundation::TypedEventHandler<
                        MediaStreamSource,
                        MediaStreamSourceStartingEventArgs,
                    > = {
                        let com = windows_core::imp::DelegateBox::<
                            super::super::Foundation::TypedEventHandler<
                                MediaStreamSource,
                                MediaStreamSourceStartingEventArgs,
                            >,
                            F,
                        >::new(
                            &crate::bindings::Windows::Foundation::TypedEventHandlerBox::<MediaStreamSource, MediaStreamSourceStartingEventArgs, F>::VTABLE,
                            handler,
                        );
                        unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
                    };
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        let token__ = (windows_core::Interface::vtable(self).Starting)(
                            windows_core::Interface::as_raw(self),
                            windows_core::Interface::as_raw(&handler),
                            &mut result__,
                        )
                        .map(|| result__)?;
                        Ok(windows_core::EventRevoker::new(
                            self.clone(),
                            token__,
                            windows_core::Interface::vtable(self).RemoveStarting,
                        ))
                    }
                }
                pub fn Paused<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
                where
                    F: Fn(windows_core::Ref<MediaStreamSource>, windows_core::Ref<windows_core::IInspectable>)
                        + Send
                        + Sync
                        + 'static,
                {
                    let handler: super::super::Foundation::TypedEventHandler<
                        MediaStreamSource,
                        windows_core::IInspectable,
                    > = {
                        let com = windows_core::imp::DelegateBox::<
                            super::super::Foundation::TypedEventHandler<MediaStreamSource, windows_core::IInspectable>,
                            F,
                        >::new(
                            &crate::bindings::Windows::Foundation::TypedEventHandlerBox::<MediaStreamSource, windows_core::IInspectable, F>::VTABLE,
                            handler,
                        );
                        unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
                    };
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        let token__ = (windows_core::Interface::vtable(self).Paused)(
                            windows_core::Interface::as_raw(self),
                            windows_core::Interface::as_raw(&handler),
                            &mut result__,
                        )
                        .map(|| result__)?;
                        Ok(windows_core::EventRevoker::new(
                            self.clone(),
                            token__,
                            windows_core::Interface::vtable(self).RemovePaused,
                        ))
                    }
                }
                pub fn SampleRequested<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
                where
                    F: Fn(
                            windows_core::Ref<MediaStreamSource>,
                            windows_core::Ref<MediaStreamSourceSampleRequestedEventArgs>,
                        ) + Send
                        + Sync
                        + 'static,
                {
                    let handler: super::super::Foundation::TypedEventHandler<
                        MediaStreamSource,
                        MediaStreamSourceSampleRequestedEventArgs,
                    > = {
                        let com = windows_core::imp::DelegateBox::< super::super::Foundation::TypedEventHandler < MediaStreamSource , MediaStreamSourceSampleRequestedEventArgs > , F >::new (&crate::bindings::Windows::Foundation::TypedEventHandlerBox::< MediaStreamSource , MediaStreamSourceSampleRequestedEventArgs , F >::VTABLE , handler) ;
                        unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
                    };
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        let token__ = (windows_core::Interface::vtable(self).SampleRequested)(
                            windows_core::Interface::as_raw(self),
                            windows_core::Interface::as_raw(&handler),
                            &mut result__,
                        )
                        .map(|| result__)?;
                        Ok(windows_core::EventRevoker::new(
                            self.clone(),
                            token__,
                            windows_core::Interface::vtable(self).RemoveSampleRequested,
                        ))
                    }
                }
                pub fn SwitchStreamsRequested<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
                where
                    F: Fn(
                            windows_core::Ref<MediaStreamSource>,
                            windows_core::Ref<MediaStreamSourceSwitchStreamsRequestedEventArgs>,
                        ) + Send
                        + Sync
                        + 'static,
                {
                    let handler: super::super::Foundation::TypedEventHandler<
                        MediaStreamSource,
                        MediaStreamSourceSwitchStreamsRequestedEventArgs,
                    > = {
                        let com = windows_core::imp::DelegateBox::<
                            super::super::Foundation::TypedEventHandler<
                                MediaStreamSource,
                                MediaStreamSourceSwitchStreamsRequestedEventArgs,
                            >,
                            F,
                        >::new(
                            &crate::bindings::Windows::Foundation::TypedEventHandlerBox::<
                                MediaStreamSource,
                                MediaStreamSourceSwitchStreamsRequestedEventArgs,
                                F,
                            >::VTABLE,
                            handler,
                        );
                        unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
                    };
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        let token__ = (windows_core::Interface::vtable(self).SwitchStreamsRequested)(
                            windows_core::Interface::as_raw(self),
                            windows_core::Interface::as_raw(&handler),
                            &mut result__,
                        )
                        .map(|| result__)?;
                        Ok(windows_core::EventRevoker::new(
                            self.clone(),
                            token__,
                            windows_core::Interface::vtable(self).RemoveSwitchStreamsRequested,
                        ))
                    }
                }
                pub fn NotifyError(&self, errorstatus: MediaStreamSourceErrorStatus) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).NotifyError)(
                            windows_core::Interface::as_raw(self),
                            errorstatus,
                        )
                        .ok()
                    }
                }
                pub fn AddStreamDescriptor<P0>(&self, descriptor: P0) -> windows_core::Result<()>
                where
                    P0: windows_core::Param<IMediaStreamDescriptor>,
                {
                    unsafe {
                        (windows_core::Interface::vtable(self).AddStreamDescriptor)(
                            windows_core::Interface::as_raw(self),
                            descriptor.param().abi(),
                        )
                        .ok()
                    }
                }
                pub fn SetMediaProtectionManager<P0>(&self, value: P0) -> windows_core::Result<()>
                where
                    P0: windows_core::Param<super::Protection::MediaProtectionManager>,
                {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetMediaProtectionManager)(
                            windows_core::Interface::as_raw(self),
                            value.param().abi(),
                        )
                        .ok()
                    }
                }
                pub fn MediaProtectionManager(
                    &self,
                ) -> windows_core::Result<super::Protection::MediaProtectionManager> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).MediaProtectionManager)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
                pub fn SetDuration(&self, value: windows_time::TimeSpan) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetDuration)(
                            windows_core::Interface::as_raw(self),
                            value,
                        )
                        .ok()
                    }
                }
                pub fn Duration(&self) -> windows_core::Result<windows_time::TimeSpan> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).Duration)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn SetCanSeek(&self, value: bool) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetCanSeek)(windows_core::Interface::as_raw(self), value)
                            .ok()
                    }
                }
                pub fn CanSeek(&self) -> windows_core::Result<bool> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).CanSeek)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn SetBufferTime(&self, value: windows_time::TimeSpan) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetBufferTime)(
                            windows_core::Interface::as_raw(self),
                            value,
                        )
                        .ok()
                    }
                }
                pub fn BufferTime(&self) -> windows_core::Result<windows_time::TimeSpan> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).BufferTime)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn SetBufferedRange(
                    &self,
                    startoffset: windows_time::TimeSpan,
                    endoffset: windows_time::TimeSpan,
                ) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetBufferedRange)(
                            windows_core::Interface::as_raw(self),
                            startoffset,
                            endoffset,
                        )
                        .ok()
                    }
                }
                pub fn MusicProperties(
                    &self,
                ) -> windows_core::Result<super::super::Storage::FileProperties::MusicProperties> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).MusicProperties)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
                pub fn VideoProperties(
                    &self,
                ) -> windows_core::Result<super::super::Storage::FileProperties::VideoProperties> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).VideoProperties)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
                pub fn SetThumbnail<P0>(&self, value: P0) -> windows_core::Result<()>
                where
                    P0: windows_core::Param<super::super::Storage::Streams::IRandomAccessStreamReference>,
                {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetThumbnail)(
                            windows_core::Interface::as_raw(self),
                            value.param().abi(),
                        )
                        .ok()
                    }
                }
                pub fn Thumbnail(
                    &self,
                ) -> windows_core::Result<super::super::Storage::Streams::IRandomAccessStreamReference>
                {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).Thumbnail)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
                pub fn AddProtectionKey<P0>(
                    &self,
                    streamdescriptor: P0,
                    keyidentifier: &[u8],
                    licensedata: &[u8],
                ) -> windows_core::Result<()>
                where
                    P0: windows_core::Param<IMediaStreamDescriptor>,
                {
                    unsafe {
                        (windows_core::Interface::vtable(self).AddProtectionKey)(
                            windows_core::Interface::as_raw(self),
                            streamdescriptor.param().abi(),
                            keyidentifier.len().try_into().unwrap(),
                            keyidentifier.as_ptr(),
                            licensedata.len().try_into().unwrap(),
                            licensedata.as_ptr(),
                        )
                        .ok()
                    }
                }
            }
            #[repr(C)]
            pub struct IMediaStreamSource_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub Closed: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    *mut i64,
                ) -> windows_core::HRESULT,
                pub RemoveClosed: unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
                pub Starting: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    *mut i64,
                ) -> windows_core::HRESULT,
                pub RemoveStarting: unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
                pub Paused: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    *mut i64,
                ) -> windows_core::HRESULT,
                pub RemovePaused: unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
                pub SampleRequested: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    *mut i64,
                ) -> windows_core::HRESULT,
                pub RemoveSampleRequested:
                    unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
                pub SwitchStreamsRequested: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    *mut i64,
                ) -> windows_core::HRESULT,
                pub RemoveSwitchStreamsRequested:
                    unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
                pub NotifyError: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    MediaStreamSourceErrorStatus,
                ) -> windows_core::HRESULT,
                pub AddStreamDescriptor:
                    unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> windows_core::HRESULT,
                pub SetMediaProtectionManager:
                    unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> windows_core::HRESULT,
                pub MediaProtectionManager: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub SetDuration:
                    unsafe extern "system" fn(*mut core::ffi::c_void, windows_time::TimeSpan) -> windows_core::HRESULT,
                pub Duration: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut windows_time::TimeSpan,
                ) -> windows_core::HRESULT,
                pub SetCanSeek: unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
                pub CanSeek: unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
                pub SetBufferTime:
                    unsafe extern "system" fn(*mut core::ffi::c_void, windows_time::TimeSpan) -> windows_core::HRESULT,
                pub BufferTime: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut windows_time::TimeSpan,
                ) -> windows_core::HRESULT,
                pub SetBufferedRange: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    windows_time::TimeSpan,
                    windows_time::TimeSpan,
                ) -> windows_core::HRESULT,
                pub MusicProperties: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub VideoProperties: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub SetThumbnail:
                    unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> windows_core::HRESULT,
                pub Thumbnail: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub AddProtectionKey: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    u32,
                    *const u8,
                    u32,
                    *const u8,
                ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IMediaStreamSource2,
                IMediaStreamSource2_Vtbl,
                0xec55d0ad_2e6a_4f74_adbb_b562d1533849
            );
            impl IMediaStreamSource2 {
                pub fn SampleRendered<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
                where
                    F: Fn(
                            windows_core::Ref<MediaStreamSource>,
                            windows_core::Ref<MediaStreamSourceSampleRenderedEventArgs>,
                        ) + Send
                        + Sync
                        + 'static,
                {
                    let handler: super::super::Foundation::TypedEventHandler<
                        MediaStreamSource,
                        MediaStreamSourceSampleRenderedEventArgs,
                    > = {
                        let com = windows_core::imp::DelegateBox::< super::super::Foundation::TypedEventHandler < MediaStreamSource , MediaStreamSourceSampleRenderedEventArgs > , F >::new (&crate::bindings::Windows::Foundation::TypedEventHandlerBox::< MediaStreamSource , MediaStreamSourceSampleRenderedEventArgs , F >::VTABLE , handler) ;
                        unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
                    };
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        let token__ = (windows_core::Interface::vtable(self).SampleRendered)(
                            windows_core::Interface::as_raw(self),
                            windows_core::Interface::as_raw(&handler),
                            &mut result__,
                        )
                        .map(|| result__)?;
                        Ok(windows_core::EventRevoker::new(
                            self.clone(),
                            token__,
                            windows_core::Interface::vtable(self).RemoveSampleRendered,
                        ))
                    }
                }
            }
            #[repr(C)]
            pub struct IMediaStreamSource2_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub SampleRendered: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    *mut i64,
                ) -> windows_core::HRESULT,
                pub RemoveSampleRendered:
                    unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IMediaStreamSource3,
                IMediaStreamSource3_Vtbl,
                0x6a2a2746_3ddd_4ddf_a121_94045ecf9440
            );
            impl IMediaStreamSource3 {
                pub fn SetMaxSupportedPlaybackRate(&self, value: Option<f64>) -> windows_core::Result<()> {
                    let value__ = value.map(<windows_reference::IReference<f64> as From<_>>::from);
                    unsafe {
                        (windows_core::Interface::vtable(self).SetMaxSupportedPlaybackRate)(
                            windows_core::Interface::as_raw(self),
                            windows_core::Param::param(value__.as_ref()).abi(),
                        )
                        .ok()
                    }
                }
                pub fn MaxSupportedPlaybackRate(&self) -> windows_core::Result<f64> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).MaxSupportedPlaybackRate)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                        .and_then(|r__: windows_reference::IReference<f64>| r__.Value())
                    }
                }
            }
            #[repr(C)]
            pub struct IMediaStreamSource3_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub SetMaxSupportedPlaybackRate:
                    unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> windows_core::HRESULT,
                pub MaxSupportedPlaybackRate: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IMediaStreamSource4,
                IMediaStreamSource4_Vtbl,
                0x1d0cfcab_830d_417c_a3a9_2454fd6415c7
            );
            impl IMediaStreamSource4 {
                pub fn SetIsLive(&self, value: bool) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetIsLive)(windows_core::Interface::as_raw(self), value)
                            .ok()
                    }
                }
                pub fn IsLive(&self) -> windows_core::Result<bool> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).IsLive)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
            }
            #[repr(C)]
            pub struct IMediaStreamSource4_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub SetIsLive: unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
                pub IsLive: unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IMediaStreamSourceClosedEventArgs,
                IMediaStreamSourceClosedEventArgs_Vtbl,
                0xcd8c7eb2_4816_4e24_88f0_491ef7386406
            );
            #[repr(C)]
            pub struct IMediaStreamSourceClosedEventArgs_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
            }
            windows_core::imp::define_winrt_interface!(
                IMediaStreamSourceFactory,
                IMediaStreamSourceFactory_Vtbl,
                0xef77e0d9_d158_4b7a_863f_203342fbfd41
            );
            #[repr(C)]
            pub struct IMediaStreamSourceFactory_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub CreateFromDescriptor: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub CreateFromDescriptors: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IMediaStreamSourceSampleRenderedEventArgs,
                IMediaStreamSourceSampleRenderedEventArgs_Vtbl,
                0x9d697b05_d4f2_4c7a_9dfe_8d6cd0b3ee84
            );
            #[repr(C)]
            pub struct IMediaStreamSourceSampleRenderedEventArgs_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
            }
            windows_core::imp::define_winrt_interface!(
                IMediaStreamSourceSampleRequest,
                IMediaStreamSourceSampleRequest_Vtbl,
                0x4db341a9_3501_4d9b_83f9_8f235c822532
            );
            impl IMediaStreamSourceSampleRequest {
                pub fn StreamDescriptor(&self) -> windows_core::Result<IMediaStreamDescriptor> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).StreamDescriptor)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
                pub fn GetDeferral(&self) -> windows_core::Result<MediaStreamSourceSampleRequestDeferral> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).GetDeferral)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
                pub fn SetSample<P0>(&self, value: P0) -> windows_core::Result<()>
                where
                    P0: windows_core::Param<MediaStreamSample>,
                {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetSample)(
                            windows_core::Interface::as_raw(self),
                            value.param().abi(),
                        )
                        .ok()
                    }
                }
                pub fn Sample(&self) -> windows_core::Result<MediaStreamSample> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).Sample)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
                pub fn ReportSampleProgress(&self, progress: u32) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).ReportSampleProgress)(
                            windows_core::Interface::as_raw(self),
                            progress,
                        )
                        .ok()
                    }
                }
            }
            #[repr(C)]
            pub struct IMediaStreamSourceSampleRequest_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub StreamDescriptor: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub GetDeferral: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub SetSample:
                    unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> windows_core::HRESULT,
                pub Sample: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub ReportSampleProgress:
                    unsafe extern "system" fn(*mut core::ffi::c_void, u32) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IMediaStreamSourceSampleRequestDeferral,
                IMediaStreamSourceSampleRequestDeferral_Vtbl,
                0x7895cc02_f982_43c8_9d16_c62d999319be
            );
            impl IMediaStreamSourceSampleRequestDeferral {
                pub fn Complete(&self) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).Complete)(windows_core::Interface::as_raw(self)).ok()
                    }
                }
            }
            #[repr(C)]
            pub struct IMediaStreamSourceSampleRequestDeferral_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub Complete: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IMediaStreamSourceSampleRequestedEventArgs,
                IMediaStreamSourceSampleRequestedEventArgs_Vtbl,
                0x10f9bb9e_71c5_492f_847f_0da1f35e81f8
            );
            impl IMediaStreamSourceSampleRequestedEventArgs {
                pub fn Request(&self) -> windows_core::Result<MediaStreamSourceSampleRequest> {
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
            #[repr(C)]
            pub struct IMediaStreamSourceSampleRequestedEventArgs_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub Request: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IMediaStreamSourceStartingEventArgs,
                IMediaStreamSourceStartingEventArgs_Vtbl,
                0xf41468f2_c274_4940_a5bb_28a572452fa7
            );
            impl IMediaStreamSourceStartingEventArgs {
                pub fn Request(&self) -> windows_core::Result<MediaStreamSourceStartingRequest> {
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
            #[repr(C)]
            pub struct IMediaStreamSourceStartingEventArgs_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub Request: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IMediaStreamSourceStartingRequest,
                IMediaStreamSourceStartingRequest_Vtbl,
                0x2a9093e4_35c4_4b1b_a791_0d99db56dd1d
            );
            impl IMediaStreamSourceStartingRequest {
                pub fn StartPosition(&self) -> windows_core::Result<windows_time::TimeSpan> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).StartPosition)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                        .and_then(|r__: windows_reference::IReference<windows_time::TimeSpan>| r__.Value())
                    }
                }
                pub fn GetDeferral(&self) -> windows_core::Result<MediaStreamSourceStartingRequestDeferral> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).GetDeferral)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
                pub fn SetActualStartPosition(&self, position: windows_time::TimeSpan) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetActualStartPosition)(
                            windows_core::Interface::as_raw(self),
                            position,
                        )
                        .ok()
                    }
                }
            }
            #[repr(C)]
            pub struct IMediaStreamSourceStartingRequest_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub StartPosition: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub GetDeferral: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub SetActualStartPosition:
                    unsafe extern "system" fn(*mut core::ffi::c_void, windows_time::TimeSpan) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IMediaStreamSourceStartingRequestDeferral,
                IMediaStreamSourceStartingRequestDeferral_Vtbl,
                0x3f1356a5_6340_4dc4_9910_068ed9f598f8
            );
            #[repr(C)]
            pub struct IMediaStreamSourceStartingRequestDeferral_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
            }
            windows_core::imp::define_winrt_interface!(
                IMediaStreamSourceSwitchStreamsRequestedEventArgs,
                IMediaStreamSourceSwitchStreamsRequestedEventArgs_Vtbl,
                0x42202b72_6ea1_4677_981e_350a0da412aa
            );
            #[repr(C)]
            pub struct IMediaStreamSourceSwitchStreamsRequestedEventArgs_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
            }
            windows_core::imp::define_winrt_interface!(
                IVideoStreamDescriptor,
                IVideoStreamDescriptor_Vtbl,
                0x12ee0d55_9c2b_4440_8057_2c7a90f0cbec
            );
            impl IVideoStreamDescriptor {
                pub fn EncodingProperties(
                    &self,
                ) -> windows_core::Result<super::MediaProperties::VideoEncodingProperties> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).EncodingProperties)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
            }
            #[repr(C)]
            pub struct IVideoStreamDescriptor_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub EncodingProperties: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IVideoStreamDescriptor2,
                IVideoStreamDescriptor2_Vtbl,
                0x8b306e10_453e_4088_832d_c36fa4f94af3
            );
            impl IVideoStreamDescriptor2 {
                pub fn Copy(&self) -> windows_core::Result<VideoStreamDescriptor> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).Copy)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
            }
            #[repr(C)]
            pub struct IVideoStreamDescriptor2_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub Copy: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IVideoStreamDescriptorFactory,
                IVideoStreamDescriptorFactory_Vtbl,
                0x494ef6d1_bb75_43d2_9e5e_7b79a3afced4
            );
            #[repr(C)]
            pub struct IVideoStreamDescriptorFactory_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub Create: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct MediaStreamSample(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                MediaStreamSample,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            impl MediaStreamSample {
                pub fn CreateFromBuffer<P0>(buffer: P0, timestamp: windows_time::TimeSpan) -> windows_core::Result<Self>
                where
                    P0: windows_core::Param<super::super::Storage::Streams::IBuffer>,
                {
                    Self::IMediaStreamSampleStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).CreateFromBuffer)(
                            windows_core::Interface::as_raw(this),
                            buffer.param().abi(),
                            timestamp,
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                pub fn CreateFromStreamAsync<P0>(
                    stream: P0,
                    count: u32,
                    timestamp: windows_time::TimeSpan,
                ) -> windows_core::Result<windows_future::IAsyncOperation<Self>>
                where
                    P0: windows_core::Param<super::super::Storage::Streams::IInputStream>,
                {
                    Self::IMediaStreamSampleStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).CreateFromStreamAsync)(
                            windows_core::Interface::as_raw(this),
                            stream.param().abi(),
                            count,
                            timestamp,
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                pub fn CreateFromDirect3D11Surface<P0>(
                    surface: P0,
                    timestamp: windows_time::TimeSpan,
                ) -> windows_core::Result<Self>
                where
                    P0: windows_core::Param<super::super::Graphics::DirectX::Direct3D11::IDirect3DSurface>,
                {
                    Self::IMediaStreamSampleStatics2(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).CreateFromDirect3D11Surface)(
                            windows_core::Interface::as_raw(this),
                            surface.param().abi(),
                            timestamp,
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                fn IMediaStreamSampleStatics<R, F: FnOnce(&IMediaStreamSampleStatics) -> windows_core::Result<R>>(
                    callback: F,
                ) -> windows_core::Result<R> {
                    static SHARED: windows_core::imp::FactoryCache<MediaStreamSample, IMediaStreamSampleStatics> =
                        windows_core::imp::FactoryCache::new();
                    SHARED.call(callback)
                }
                fn IMediaStreamSampleStatics2<R, F: FnOnce(&IMediaStreamSampleStatics2) -> windows_core::Result<R>>(
                    callback: F,
                ) -> windows_core::Result<R> {
                    static SHARED: windows_core::imp::FactoryCache<MediaStreamSample, IMediaStreamSampleStatics2> =
                        windows_core::imp::FactoryCache::new();
                    SHARED.call(callback)
                }
            }
            impl windows_core::RuntimeType for MediaStreamSample {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, IMediaStreamSample>();
            }
            unsafe impl windows_core::Interface for MediaStreamSample {
                type Vtable = <IMediaStreamSample as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID = <IMediaStreamSample as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for MediaStreamSample {
                type Target = IMediaStreamSample;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for MediaStreamSample {
                const NAME: &'static str = "Windows.Media.Core.MediaStreamSample";
            }
            unsafe impl Send for MediaStreamSample {}
            unsafe impl Sync for MediaStreamSample {}
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct MediaStreamSamplePropertySet(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(MediaStreamSamplePropertySet, windows_core::IUnknown, windows_core::IInspectable, windows_collections::IMap < windows_core::GUID, windows_core::IInspectable >);
            impl windows_core::RuntimeType for MediaStreamSamplePropertySet {
                const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<
                    Self,
                    windows_collections::IMap<windows_core::GUID, windows_core::IInspectable>,
                >();
            }
            unsafe impl windows_core::Interface for MediaStreamSamplePropertySet {
                type Vtable = < windows_collections::IMap < windows_core::GUID , windows_core::IInspectable > as windows_core::Interface >::Vtable ;
                const IID: windows_core::GUID = <windows_collections::IMap<
                    windows_core::GUID,
                    windows_core::IInspectable,
                > as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for MediaStreamSamplePropertySet {
                type Target = windows_collections::IMap<windows_core::GUID, windows_core::IInspectable>;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for MediaStreamSamplePropertySet {
                const NAME: &'static str = "Windows.Media.Core.MediaStreamSamplePropertySet";
            }
            unsafe impl Send for MediaStreamSamplePropertySet {}
            unsafe impl Sync for MediaStreamSamplePropertySet {}
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct MediaStreamSampleProtectionProperties(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                MediaStreamSampleProtectionProperties,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            impl windows_core::RuntimeType for MediaStreamSampleProtectionProperties {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, IMediaStreamSampleProtectionProperties>();
            }
            unsafe impl windows_core::Interface for MediaStreamSampleProtectionProperties {
                type Vtable = <IMediaStreamSampleProtectionProperties as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID =
                    <IMediaStreamSampleProtectionProperties as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for MediaStreamSampleProtectionProperties {
                type Target = IMediaStreamSampleProtectionProperties;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for MediaStreamSampleProtectionProperties {
                const NAME: &'static str = "Windows.Media.Core.MediaStreamSampleProtectionProperties";
            }
            unsafe impl Send for MediaStreamSampleProtectionProperties {}
            unsafe impl Sync for MediaStreamSampleProtectionProperties {}
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct MediaStreamSource(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                MediaStreamSource,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            windows_core::imp::required_hierarchy!(MediaStreamSource, IMediaSource);
            impl MediaStreamSource {
                pub fn CreateFromDescriptor<P0>(descriptor: P0) -> windows_core::Result<Self>
                where
                    P0: windows_core::Param<IMediaStreamDescriptor>,
                {
                    Self::IMediaStreamSourceFactory(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).CreateFromDescriptor)(
                            windows_core::Interface::as_raw(this),
                            descriptor.param().abi(),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                pub fn CreateFromDescriptors<P0, P1>(descriptor: P0, descriptor2: P1) -> windows_core::Result<Self>
                where
                    P0: windows_core::Param<IMediaStreamDescriptor>,
                    P1: windows_core::Param<IMediaStreamDescriptor>,
                {
                    Self::IMediaStreamSourceFactory(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).CreateFromDescriptors)(
                            windows_core::Interface::as_raw(this),
                            descriptor.param().abi(),
                            descriptor2.param().abi(),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                fn IMediaStreamSourceFactory<R, F: FnOnce(&IMediaStreamSourceFactory) -> windows_core::Result<R>>(
                    callback: F,
                ) -> windows_core::Result<R> {
                    static SHARED: windows_core::imp::FactoryCache<MediaStreamSource, IMediaStreamSourceFactory> =
                        windows_core::imp::FactoryCache::new();
                    SHARED.call(callback)
                }
            }
            impl windows_core::RuntimeType for MediaStreamSource {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, IMediaStreamSource>();
            }
            unsafe impl windows_core::Interface for MediaStreamSource {
                type Vtable = <IMediaStreamSource as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID = <IMediaStreamSource as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for MediaStreamSource {
                type Target = IMediaStreamSource;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for MediaStreamSource {
                const NAME: &'static str = "Windows.Media.Core.MediaStreamSource";
            }
            unsafe impl Send for MediaStreamSource {}
            unsafe impl Sync for MediaStreamSource {}
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct MediaStreamSourceClosedEventArgs(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                MediaStreamSourceClosedEventArgs,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            impl windows_core::RuntimeType for MediaStreamSourceClosedEventArgs {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, IMediaStreamSourceClosedEventArgs>();
            }
            unsafe impl windows_core::Interface for MediaStreamSourceClosedEventArgs {
                type Vtable = <IMediaStreamSourceClosedEventArgs as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID = <IMediaStreamSourceClosedEventArgs as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for MediaStreamSourceClosedEventArgs {
                type Target = IMediaStreamSourceClosedEventArgs;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for MediaStreamSourceClosedEventArgs {
                const NAME: &'static str = "Windows.Media.Core.MediaStreamSourceClosedEventArgs";
            }
            unsafe impl Send for MediaStreamSourceClosedEventArgs {}
            unsafe impl Sync for MediaStreamSourceClosedEventArgs {}
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct MediaStreamSourceErrorStatus(pub i32);
            impl MediaStreamSourceErrorStatus {
                pub const Other: Self = Self(0);
                pub const OutOfMemory: Self = Self(1);
                pub const FailedToOpenFile: Self = Self(2);
                pub const FailedToConnectToServer: Self = Self(3);
                pub const ConnectionToServerLost: Self = Self(4);
                pub const UnspecifiedNetworkError: Self = Self(5);
                pub const DecodeError: Self = Self(6);
                pub const UnsupportedMediaFormat: Self = Self(7);
            }
            impl windows_core::imp::TypeKind for MediaStreamSourceErrorStatus {
                type TypeKind = windows_core::imp::CopyType;
            }
            impl windows_core::RuntimeType for MediaStreamSourceErrorStatus {
                const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
                    b"enum(Windows.Media.Core.MediaStreamSourceErrorStatus;i4)",
                );
                const NAME: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::from_slice(b"Windows.Media.Core.MediaStreamSourceErrorStatus");
            }
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct MediaStreamSourceSampleRenderedEventArgs(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                MediaStreamSourceSampleRenderedEventArgs,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            impl windows_core::RuntimeType for MediaStreamSourceSampleRenderedEventArgs {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, IMediaStreamSourceSampleRenderedEventArgs>();
            }
            unsafe impl windows_core::Interface for MediaStreamSourceSampleRenderedEventArgs {
                type Vtable = <IMediaStreamSourceSampleRenderedEventArgs as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID =
                    <IMediaStreamSourceSampleRenderedEventArgs as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for MediaStreamSourceSampleRenderedEventArgs {
                type Target = IMediaStreamSourceSampleRenderedEventArgs;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for MediaStreamSourceSampleRenderedEventArgs {
                const NAME: &'static str = "Windows.Media.Core.MediaStreamSourceSampleRenderedEventArgs";
            }
            unsafe impl Send for MediaStreamSourceSampleRenderedEventArgs {}
            unsafe impl Sync for MediaStreamSourceSampleRenderedEventArgs {}
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct MediaStreamSourceSampleRequest(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                MediaStreamSourceSampleRequest,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            impl windows_core::RuntimeType for MediaStreamSourceSampleRequest {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, IMediaStreamSourceSampleRequest>();
            }
            unsafe impl windows_core::Interface for MediaStreamSourceSampleRequest {
                type Vtable = <IMediaStreamSourceSampleRequest as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID = <IMediaStreamSourceSampleRequest as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for MediaStreamSourceSampleRequest {
                type Target = IMediaStreamSourceSampleRequest;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for MediaStreamSourceSampleRequest {
                const NAME: &'static str = "Windows.Media.Core.MediaStreamSourceSampleRequest";
            }
            unsafe impl Send for MediaStreamSourceSampleRequest {}
            unsafe impl Sync for MediaStreamSourceSampleRequest {}
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct MediaStreamSourceSampleRequestDeferral(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                MediaStreamSourceSampleRequestDeferral,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            impl windows_core::RuntimeType for MediaStreamSourceSampleRequestDeferral {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, IMediaStreamSourceSampleRequestDeferral>();
            }
            unsafe impl windows_core::Interface for MediaStreamSourceSampleRequestDeferral {
                type Vtable = <IMediaStreamSourceSampleRequestDeferral as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID =
                    <IMediaStreamSourceSampleRequestDeferral as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for MediaStreamSourceSampleRequestDeferral {
                type Target = IMediaStreamSourceSampleRequestDeferral;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for MediaStreamSourceSampleRequestDeferral {
                const NAME: &'static str = "Windows.Media.Core.MediaStreamSourceSampleRequestDeferral";
            }
            unsafe impl Send for MediaStreamSourceSampleRequestDeferral {}
            unsafe impl Sync for MediaStreamSourceSampleRequestDeferral {}
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct MediaStreamSourceSampleRequestedEventArgs(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                MediaStreamSourceSampleRequestedEventArgs,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            impl windows_core::RuntimeType for MediaStreamSourceSampleRequestedEventArgs {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, IMediaStreamSourceSampleRequestedEventArgs>();
            }
            unsafe impl windows_core::Interface for MediaStreamSourceSampleRequestedEventArgs {
                type Vtable = <IMediaStreamSourceSampleRequestedEventArgs as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID =
                    <IMediaStreamSourceSampleRequestedEventArgs as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for MediaStreamSourceSampleRequestedEventArgs {
                type Target = IMediaStreamSourceSampleRequestedEventArgs;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for MediaStreamSourceSampleRequestedEventArgs {
                const NAME: &'static str = "Windows.Media.Core.MediaStreamSourceSampleRequestedEventArgs";
            }
            unsafe impl Send for MediaStreamSourceSampleRequestedEventArgs {}
            unsafe impl Sync for MediaStreamSourceSampleRequestedEventArgs {}
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct MediaStreamSourceStartingEventArgs(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                MediaStreamSourceStartingEventArgs,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            impl windows_core::RuntimeType for MediaStreamSourceStartingEventArgs {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, IMediaStreamSourceStartingEventArgs>();
            }
            unsafe impl windows_core::Interface for MediaStreamSourceStartingEventArgs {
                type Vtable = <IMediaStreamSourceStartingEventArgs as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID = <IMediaStreamSourceStartingEventArgs as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for MediaStreamSourceStartingEventArgs {
                type Target = IMediaStreamSourceStartingEventArgs;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for MediaStreamSourceStartingEventArgs {
                const NAME: &'static str = "Windows.Media.Core.MediaStreamSourceStartingEventArgs";
            }
            unsafe impl Send for MediaStreamSourceStartingEventArgs {}
            unsafe impl Sync for MediaStreamSourceStartingEventArgs {}
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct MediaStreamSourceStartingRequest(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                MediaStreamSourceStartingRequest,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            impl windows_core::RuntimeType for MediaStreamSourceStartingRequest {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, IMediaStreamSourceStartingRequest>();
            }
            unsafe impl windows_core::Interface for MediaStreamSourceStartingRequest {
                type Vtable = <IMediaStreamSourceStartingRequest as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID = <IMediaStreamSourceStartingRequest as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for MediaStreamSourceStartingRequest {
                type Target = IMediaStreamSourceStartingRequest;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for MediaStreamSourceStartingRequest {
                const NAME: &'static str = "Windows.Media.Core.MediaStreamSourceStartingRequest";
            }
            unsafe impl Send for MediaStreamSourceStartingRequest {}
            unsafe impl Sync for MediaStreamSourceStartingRequest {}
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct MediaStreamSourceStartingRequestDeferral(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                MediaStreamSourceStartingRequestDeferral,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            impl windows_core::RuntimeType for MediaStreamSourceStartingRequestDeferral {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, IMediaStreamSourceStartingRequestDeferral>();
            }
            unsafe impl windows_core::Interface for MediaStreamSourceStartingRequestDeferral {
                type Vtable = <IMediaStreamSourceStartingRequestDeferral as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID =
                    <IMediaStreamSourceStartingRequestDeferral as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for MediaStreamSourceStartingRequestDeferral {
                type Target = IMediaStreamSourceStartingRequestDeferral;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for MediaStreamSourceStartingRequestDeferral {
                const NAME: &'static str = "Windows.Media.Core.MediaStreamSourceStartingRequestDeferral";
            }
            unsafe impl Send for MediaStreamSourceStartingRequestDeferral {}
            unsafe impl Sync for MediaStreamSourceStartingRequestDeferral {}
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct MediaStreamSourceSwitchStreamsRequestedEventArgs(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                MediaStreamSourceSwitchStreamsRequestedEventArgs,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            impl windows_core::RuntimeType for MediaStreamSourceSwitchStreamsRequestedEventArgs {
                const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<
                    Self,
                    IMediaStreamSourceSwitchStreamsRequestedEventArgs,
                >();
            }
            unsafe impl windows_core::Interface for MediaStreamSourceSwitchStreamsRequestedEventArgs {
                type Vtable = <IMediaStreamSourceSwitchStreamsRequestedEventArgs as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID =
                    <IMediaStreamSourceSwitchStreamsRequestedEventArgs as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for MediaStreamSourceSwitchStreamsRequestedEventArgs {
                type Target = IMediaStreamSourceSwitchStreamsRequestedEventArgs;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for MediaStreamSourceSwitchStreamsRequestedEventArgs {
                const NAME: &'static str = "Windows.Media.Core.MediaStreamSourceSwitchStreamsRequestedEventArgs";
            }
            unsafe impl Send for MediaStreamSourceSwitchStreamsRequestedEventArgs {}
            unsafe impl Sync for MediaStreamSourceSwitchStreamsRequestedEventArgs {}
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct TimedMetadataStreamDescriptor(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                TimedMetadataStreamDescriptor,
                windows_core::IUnknown,
                windows_core::IInspectable,
                IMediaStreamDescriptor
            );
            impl windows_core::RuntimeType for TimedMetadataStreamDescriptor {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, IMediaStreamDescriptor>();
            }
            unsafe impl windows_core::Interface for TimedMetadataStreamDescriptor {
                type Vtable = <IMediaStreamDescriptor as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID = <IMediaStreamDescriptor as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for TimedMetadataStreamDescriptor {
                type Target = IMediaStreamDescriptor;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for TimedMetadataStreamDescriptor {
                const NAME: &'static str = "Windows.Media.Core.TimedMetadataStreamDescriptor";
            }
            unsafe impl Send for TimedMetadataStreamDescriptor {}
            unsafe impl Sync for TimedMetadataStreamDescriptor {}
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct VideoStreamDescriptor(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                VideoStreamDescriptor,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            windows_core::imp::required_hierarchy!(
                VideoStreamDescriptor,
                IMediaStreamDescriptor,
                IMediaStreamDescriptor2
            );
            impl VideoStreamDescriptor {
                pub fn Create<P0>(encodingproperties: P0) -> windows_core::Result<Self>
                where
                    P0: windows_core::Param<super::MediaProperties::VideoEncodingProperties>,
                {
                    Self::IVideoStreamDescriptorFactory(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).Create)(
                            windows_core::Interface::as_raw(this),
                            encodingproperties.param().abi(),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                fn IVideoStreamDescriptorFactory<
                    R,
                    F: FnOnce(&IVideoStreamDescriptorFactory) -> windows_core::Result<R>,
                >(
                    callback: F,
                ) -> windows_core::Result<R> {
                    static SHARED: windows_core::imp::FactoryCache<
                        VideoStreamDescriptor,
                        IVideoStreamDescriptorFactory,
                    > = windows_core::imp::FactoryCache::new();
                    SHARED.call(callback)
                }
            }
            impl windows_core::RuntimeType for VideoStreamDescriptor {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, IVideoStreamDescriptor>();
            }
            unsafe impl windows_core::Interface for VideoStreamDescriptor {
                type Vtable = <IVideoStreamDescriptor as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID = <IVideoStreamDescriptor as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for VideoStreamDescriptor {
                type Target = IVideoStreamDescriptor;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for VideoStreamDescriptor {
                const NAME: &'static str = "Windows.Media.Core.VideoStreamDescriptor";
            }
            unsafe impl Send for VideoStreamDescriptor {}
            unsafe impl Sync for VideoStreamDescriptor {}
        }
        pub mod MediaProperties {
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct AudioEncodingProperties(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                AudioEncodingProperties,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            windows_core::imp::required_hierarchy!(AudioEncodingProperties, IMediaEncodingProperties);
            impl AudioEncodingProperties {
                pub fn new() -> windows_core::Result<Self> {
                    Self::IActivationFactory(|f| f.ActivateInstance::<Self>())
                }
                fn IActivationFactory<R, F: FnOnce(&windows_core::imp::IGenericFactory) -> windows_core::Result<R>>(
                    callback: F,
                ) -> windows_core::Result<R> {
                    static SHARED: windows_core::imp::FactoryCache<
                        AudioEncodingProperties,
                        windows_core::imp::IGenericFactory,
                    > = windows_core::imp::FactoryCache::new();
                    SHARED.call(callback)
                }
                pub fn CreateAac(samplerate: u32, channelcount: u32, bitrate: u32) -> windows_core::Result<Self> {
                    Self::IAudioEncodingPropertiesStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).CreateAac)(
                            windows_core::Interface::as_raw(this),
                            samplerate,
                            channelcount,
                            bitrate,
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                pub fn CreateAacAdts(samplerate: u32, channelcount: u32, bitrate: u32) -> windows_core::Result<Self> {
                    Self::IAudioEncodingPropertiesStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).CreateAacAdts)(
                            windows_core::Interface::as_raw(this),
                            samplerate,
                            channelcount,
                            bitrate,
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                pub fn CreateMp3(samplerate: u32, channelcount: u32, bitrate: u32) -> windows_core::Result<Self> {
                    Self::IAudioEncodingPropertiesStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).CreateMp3)(
                            windows_core::Interface::as_raw(this),
                            samplerate,
                            channelcount,
                            bitrate,
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                pub fn CreatePcm(samplerate: u32, channelcount: u32, bitspersample: u32) -> windows_core::Result<Self> {
                    Self::IAudioEncodingPropertiesStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).CreatePcm)(
                            windows_core::Interface::as_raw(this),
                            samplerate,
                            channelcount,
                            bitspersample,
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                pub fn CreateWma(samplerate: u32, channelcount: u32, bitrate: u32) -> windows_core::Result<Self> {
                    Self::IAudioEncodingPropertiesStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).CreateWma)(
                            windows_core::Interface::as_raw(this),
                            samplerate,
                            channelcount,
                            bitrate,
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                pub fn CreateAlac(
                    samplerate: u32,
                    channelcount: u32,
                    bitspersample: u32,
                ) -> windows_core::Result<Self> {
                    Self::IAudioEncodingPropertiesStatics2(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).CreateAlac)(
                            windows_core::Interface::as_raw(this),
                            samplerate,
                            channelcount,
                            bitspersample,
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                pub fn CreateFlac(
                    samplerate: u32,
                    channelcount: u32,
                    bitspersample: u32,
                ) -> windows_core::Result<Self> {
                    Self::IAudioEncodingPropertiesStatics2(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).CreateFlac)(
                            windows_core::Interface::as_raw(this),
                            samplerate,
                            channelcount,
                            bitspersample,
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                fn IAudioEncodingPropertiesStatics<
                    R,
                    F: FnOnce(&IAudioEncodingPropertiesStatics) -> windows_core::Result<R>,
                >(
                    callback: F,
                ) -> windows_core::Result<R> {
                    static SHARED: windows_core::imp::FactoryCache<
                        AudioEncodingProperties,
                        IAudioEncodingPropertiesStatics,
                    > = windows_core::imp::FactoryCache::new();
                    SHARED.call(callback)
                }
                fn IAudioEncodingPropertiesStatics2<
                    R,
                    F: FnOnce(&IAudioEncodingPropertiesStatics2) -> windows_core::Result<R>,
                >(
                    callback: F,
                ) -> windows_core::Result<R> {
                    static SHARED: windows_core::imp::FactoryCache<
                        AudioEncodingProperties,
                        IAudioEncodingPropertiesStatics2,
                    > = windows_core::imp::FactoryCache::new();
                    SHARED.call(callback)
                }
            }
            impl windows_core::RuntimeType for AudioEncodingProperties {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, IAudioEncodingProperties>();
            }
            unsafe impl windows_core::Interface for AudioEncodingProperties {
                type Vtable = <IAudioEncodingProperties as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID = <IAudioEncodingProperties as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for AudioEncodingProperties {
                type Target = IAudioEncodingProperties;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for AudioEncodingProperties {
                const NAME: &'static str = "Windows.Media.MediaProperties.AudioEncodingProperties";
            }
            unsafe impl Send for AudioEncodingProperties {}
            unsafe impl Sync for AudioEncodingProperties {}
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct AudioEncodingQuality(pub i32);
            impl AudioEncodingQuality {
                pub const Auto: Self = Self(0);
                pub const High: Self = Self(1);
                pub const Medium: Self = Self(2);
                pub const Low: Self = Self(3);
            }
            impl windows_core::imp::TypeKind for AudioEncodingQuality {
                type TypeKind = windows_core::imp::CopyType;
            }
            impl windows_core::RuntimeType for AudioEncodingQuality {
                const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
                    b"enum(Windows.Media.MediaProperties.AudioEncodingQuality;i4)",
                );
                const NAME: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::from_slice(b"Windows.Media.MediaProperties.AudioEncodingQuality");
            }
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct ContainerEncodingProperties(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                ContainerEncodingProperties,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            windows_core::imp::required_hierarchy!(ContainerEncodingProperties, IMediaEncodingProperties);
            impl ContainerEncodingProperties {
                pub fn new() -> windows_core::Result<Self> {
                    Self::IActivationFactory(|f| f.ActivateInstance::<Self>())
                }
                fn IActivationFactory<R, F: FnOnce(&windows_core::imp::IGenericFactory) -> windows_core::Result<R>>(
                    callback: F,
                ) -> windows_core::Result<R> {
                    static SHARED: windows_core::imp::FactoryCache<
                        ContainerEncodingProperties,
                        windows_core::imp::IGenericFactory,
                    > = windows_core::imp::FactoryCache::new();
                    SHARED.call(callback)
                }
            }
            impl windows_core::RuntimeType for ContainerEncodingProperties {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, IContainerEncodingProperties>();
            }
            unsafe impl windows_core::Interface for ContainerEncodingProperties {
                type Vtable = <IContainerEncodingProperties as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID = <IContainerEncodingProperties as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for ContainerEncodingProperties {
                type Target = IContainerEncodingProperties;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for ContainerEncodingProperties {
                const NAME: &'static str = "Windows.Media.MediaProperties.ContainerEncodingProperties";
            }
            unsafe impl Send for ContainerEncodingProperties {}
            unsafe impl Sync for ContainerEncodingProperties {}
            windows_core::imp::define_winrt_interface!(
                IAudioEncodingProperties,
                IAudioEncodingProperties_Vtbl,
                0x62bc7a16_005c_4b3b_8a0b_0a090e9687f3
            );
            impl IAudioEncodingProperties {
                pub fn SetBitrate(&self, value: u32) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetBitrate)(windows_core::Interface::as_raw(self), value)
                            .ok()
                    }
                }
                pub fn Bitrate(&self) -> windows_core::Result<u32> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).Bitrate)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn SetChannelCount(&self, value: u32) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetChannelCount)(
                            windows_core::Interface::as_raw(self),
                            value,
                        )
                        .ok()
                    }
                }
                pub fn ChannelCount(&self) -> windows_core::Result<u32> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).ChannelCount)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn SetSampleRate(&self, value: u32) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetSampleRate)(
                            windows_core::Interface::as_raw(self),
                            value,
                        )
                        .ok()
                    }
                }
                pub fn SampleRate(&self) -> windows_core::Result<u32> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).SampleRate)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn SetBitsPerSample(&self, value: u32) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetBitsPerSample)(
                            windows_core::Interface::as_raw(self),
                            value,
                        )
                        .ok()
                    }
                }
                pub fn BitsPerSample(&self) -> windows_core::Result<u32> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).BitsPerSample)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
            }
            #[repr(C)]
            pub struct IAudioEncodingProperties_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub SetBitrate: unsafe extern "system" fn(*mut core::ffi::c_void, u32) -> windows_core::HRESULT,
                pub Bitrate: unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
                pub SetChannelCount: unsafe extern "system" fn(*mut core::ffi::c_void, u32) -> windows_core::HRESULT,
                pub ChannelCount: unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
                pub SetSampleRate: unsafe extern "system" fn(*mut core::ffi::c_void, u32) -> windows_core::HRESULT,
                pub SampleRate: unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
                pub SetBitsPerSample: unsafe extern "system" fn(*mut core::ffi::c_void, u32) -> windows_core::HRESULT,
                pub BitsPerSample: unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IAudioEncodingProperties2,
                IAudioEncodingProperties2_Vtbl,
                0xc45d54da_80bd_4c23_80d5_72d4a181e894
            );
            impl IAudioEncodingProperties2 {
                pub fn IsSpatial(&self) -> windows_core::Result<bool> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).IsSpatial)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
            }
            #[repr(C)]
            pub struct IAudioEncodingProperties2_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub IsSpatial: unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IAudioEncodingProperties3,
                IAudioEncodingProperties3_Vtbl,
                0x87600341_748c_4f8d_b0fd_10caf08ff087
            );
            impl IAudioEncodingProperties3 {
                pub fn Copy(&self) -> windows_core::Result<AudioEncodingProperties> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).Copy)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
            }
            #[repr(C)]
            pub struct IAudioEncodingProperties3_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub Copy: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IAudioEncodingPropertiesStatics,
                IAudioEncodingPropertiesStatics_Vtbl,
                0x0cad332c_ebe9_4527_b36d_e42a13cf38db
            );
            #[repr(C)]
            pub struct IAudioEncodingPropertiesStatics_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub CreateAac: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    u32,
                    u32,
                    u32,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub CreateAacAdts: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    u32,
                    u32,
                    u32,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub CreateMp3: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    u32,
                    u32,
                    u32,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub CreatePcm: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    u32,
                    u32,
                    u32,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub CreateWma: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    u32,
                    u32,
                    u32,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IAudioEncodingPropertiesStatics2,
                IAudioEncodingPropertiesStatics2_Vtbl,
                0x7489316f_77a0_433d_8ed5_4040280e8665
            );
            #[repr(C)]
            pub struct IAudioEncodingPropertiesStatics2_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub CreateAlac: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    u32,
                    u32,
                    u32,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub CreateFlac: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    u32,
                    u32,
                    u32,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IAudioEncodingPropertiesWithFormatUserData,
                IAudioEncodingPropertiesWithFormatUserData_Vtbl,
                0x98f10d79_13ea_49ff_be70_2673db69702c
            );
            impl IAudioEncodingPropertiesWithFormatUserData {
                pub fn SetFormatUserData(&self, value: &[u8]) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetFormatUserData)(
                            windows_core::Interface::as_raw(self),
                            value.len().try_into().unwrap(),
                            value.as_ptr(),
                        )
                        .ok()
                    }
                }
                pub fn GetFormatUserData(&self, value: &mut windows_core::Array<u8>) -> windows_core::Result<()> {
                    value.clear();
                    unsafe {
                        (windows_core::Interface::vtable(self).GetFormatUserData)(
                            windows_core::Interface::as_raw(self),
                            value.set_abi_len(),
                            value as *mut _ as _,
                        )
                        .ok()
                    }
                }
            }
            #[repr(C)]
            pub struct IAudioEncodingPropertiesWithFormatUserData_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub SetFormatUserData:
                    unsafe extern "system" fn(*mut core::ffi::c_void, u32, *const u8) -> windows_core::HRESULT,
                pub GetFormatUserData:
                    unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32, *mut *mut u8) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IContainerEncodingProperties,
                IContainerEncodingProperties_Vtbl,
                0x59ac2a57_b32a_479e_8a61_4b7f2e9e7ea0
            );
            #[repr(C)]
            pub struct IContainerEncodingProperties_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
            }
            windows_core::imp::define_winrt_interface!(
                IContainerEncodingProperties2,
                IContainerEncodingProperties2_Vtbl,
                0xb272c029_ae26_4819_baad_ad7a49b0a876
            );
            impl IContainerEncodingProperties2 {
                pub fn Copy(&self) -> windows_core::Result<ContainerEncodingProperties> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).Copy)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
            }
            #[repr(C)]
            pub struct IContainerEncodingProperties2_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub Copy: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IMediaEncodingProfile,
                IMediaEncodingProfile_Vtbl,
                0xe7dbf5a8_1db9_4783_876b_3dfe12acfdb3
            );
            impl IMediaEncodingProfile {
                pub fn SetAudio<P0>(&self, value: P0) -> windows_core::Result<()>
                where
                    P0: windows_core::Param<AudioEncodingProperties>,
                {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetAudio)(
                            windows_core::Interface::as_raw(self),
                            value.param().abi(),
                        )
                        .ok()
                    }
                }
                pub fn Audio(&self) -> windows_core::Result<AudioEncodingProperties> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).Audio)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
                pub fn SetVideo<P0>(&self, value: P0) -> windows_core::Result<()>
                where
                    P0: windows_core::Param<VideoEncodingProperties>,
                {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetVideo)(
                            windows_core::Interface::as_raw(self),
                            value.param().abi(),
                        )
                        .ok()
                    }
                }
                pub fn Video(&self) -> windows_core::Result<VideoEncodingProperties> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).Video)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
                pub fn SetContainer<P0>(&self, value: P0) -> windows_core::Result<()>
                where
                    P0: windows_core::Param<ContainerEncodingProperties>,
                {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetContainer)(
                            windows_core::Interface::as_raw(self),
                            value.param().abi(),
                        )
                        .ok()
                    }
                }
                pub fn Container(&self) -> windows_core::Result<ContainerEncodingProperties> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).Container)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
            }
            #[repr(C)]
            pub struct IMediaEncodingProfile_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub SetAudio:
                    unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> windows_core::HRESULT,
                pub Audio: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub SetVideo:
                    unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> windows_core::HRESULT,
                pub Video: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub SetContainer:
                    unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> windows_core::HRESULT,
                pub Container: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IMediaEncodingProfile2,
                IMediaEncodingProfile2_Vtbl,
                0x349b3e0a_4035_488e_9877_85632865ed10
            );
            impl IMediaEncodingProfile2 {
                pub fn SetAudioTracks<P0>(&self, value: P0) -> windows_core::Result<()>
                where
                    P0: windows_core::Param<windows_collections::IIterable<super::Core::AudioStreamDescriptor>>,
                {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetAudioTracks)(
                            windows_core::Interface::as_raw(self),
                            value.param().abi(),
                        )
                        .ok()
                    }
                }
                pub fn GetAudioTracks(
                    &self,
                ) -> windows_core::Result<windows_collections::IVector<super::Core::AudioStreamDescriptor>>
                {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).GetAudioTracks)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
                pub fn SetVideoTracks<P0>(&self, value: P0) -> windows_core::Result<()>
                where
                    P0: windows_core::Param<windows_collections::IIterable<super::Core::VideoStreamDescriptor>>,
                {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetVideoTracks)(
                            windows_core::Interface::as_raw(self),
                            value.param().abi(),
                        )
                        .ok()
                    }
                }
                pub fn GetVideoTracks(
                    &self,
                ) -> windows_core::Result<windows_collections::IVector<super::Core::VideoStreamDescriptor>>
                {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).GetVideoTracks)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
            }
            #[repr(C)]
            pub struct IMediaEncodingProfile2_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub SetAudioTracks:
                    unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> windows_core::HRESULT,
                pub GetAudioTracks: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub SetVideoTracks:
                    unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> windows_core::HRESULT,
                pub GetVideoTracks: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IMediaEncodingProfile3,
                IMediaEncodingProfile3_Vtbl,
                0xba6ebe88_7570_4e69_accf_5611ad015f88
            );
            impl IMediaEncodingProfile3 {
                pub fn SetTimedMetadataTracks<P0>(&self, value: P0) -> windows_core::Result<()>
                where
                    P0: windows_core::Param<windows_collections::IIterable<super::Core::TimedMetadataStreamDescriptor>>,
                {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetTimedMetadataTracks)(
                            windows_core::Interface::as_raw(self),
                            value.param().abi(),
                        )
                        .ok()
                    }
                }
                pub fn GetTimedMetadataTracks(
                    &self,
                ) -> windows_core::Result<windows_collections::IVector<super::Core::TimedMetadataStreamDescriptor>>
                {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).GetTimedMetadataTracks)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
            }
            #[repr(C)]
            pub struct IMediaEncodingProfile3_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub SetTimedMetadataTracks:
                    unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> windows_core::HRESULT,
                pub GetTimedMetadataTracks: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IMediaEncodingProfileStatics,
                IMediaEncodingProfileStatics_Vtbl,
                0x197f352c_2ede_4a45_a896_817a4854f8fe
            );
            #[repr(C)]
            pub struct IMediaEncodingProfileStatics_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub CreateM4a: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    AudioEncodingQuality,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub CreateMp3: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    AudioEncodingQuality,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub CreateWma: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    AudioEncodingQuality,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub CreateMp4: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    VideoEncodingQuality,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub CreateWmv: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    VideoEncodingQuality,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub CreateFromFileAsync: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub CreateFromStreamAsync: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IMediaEncodingProfileStatics2,
                IMediaEncodingProfileStatics2_Vtbl,
                0xce8de74f_6af4_4288_8fe2_79adf1f79a43
            );
            #[repr(C)]
            pub struct IMediaEncodingProfileStatics2_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub CreateWav: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    AudioEncodingQuality,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub CreateAvi: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    VideoEncodingQuality,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IMediaEncodingProfileStatics3,
                IMediaEncodingProfileStatics3_Vtbl,
                0x90dac5aa_cf76_4294_a9ed_1a1420f51f6b
            );
            #[repr(C)]
            pub struct IMediaEncodingProfileStatics3_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub CreateAlac: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    AudioEncodingQuality,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub CreateFlac: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    AudioEncodingQuality,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub CreateHevc: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    VideoEncodingQuality,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IMediaEncodingProfileStatics4,
                IMediaEncodingProfileStatics4_Vtbl,
                0x6fafd7b5_9404_514a_81dd_c9444d648af0
            );
            #[repr(C)]
            pub struct IMediaEncodingProfileStatics4_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub CreateVp9: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    VideoEncodingQuality,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub CreateAv1: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    VideoEncodingQuality,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IMediaEncodingProperties,
                IMediaEncodingProperties_Vtbl,
                0xb4002af6_acd4_4e5a_a24b_5d7498a8b8c4
            );
            windows_core::imp::interface_hierarchy!(
                IMediaEncodingProperties,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            impl IMediaEncodingProperties {
                pub fn Properties(&self) -> windows_core::Result<MediaPropertySet> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).Properties)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
                pub fn Type(&self) -> windows_core::Result<String> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).Type)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                    }
                }
                pub fn SetSubtype(&self, value: &str) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetSubtype)(
                            windows_core::Interface::as_raw(self),
                            core::mem::transmute_copy(&windows_core::HSTRING::from(value)),
                        )
                        .ok()
                    }
                }
                pub fn Subtype(&self) -> windows_core::Result<String> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).Subtype)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                    }
                }
            }
            #[repr(C)]
            pub struct IMediaEncodingProperties_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub Properties: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub Type: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub SetSubtype:
                    unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> windows_core::HRESULT,
                pub Subtype: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IMediaEncodingSubtypesStatics,
                IMediaEncodingSubtypesStatics_Vtbl,
                0x37b6580e_a171_4464_ba5a_53189e48c1c8
            );
            #[repr(C)]
            pub struct IMediaEncodingSubtypesStatics_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub Aac: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub AacAdts: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub Ac3: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub AmrNb: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub AmrWb: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub Argb32: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub Asf: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub Avi: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub Bgra8: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub Bmp: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub Eac3: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub Float: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub Gif: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub H263: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub H264: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub H264Es: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub Hevc: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub HevcEs: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub Iyuv: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub Jpeg: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub JpegXr: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub Mjpg: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub Mpeg: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub Mpeg1: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub Mpeg2: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub Mp3: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub Mpeg4: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub Nv12: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub Pcm: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub Png: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub Rgb24: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub Rgb32: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub Tiff: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub Wave: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub Wma8: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub Wma9: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub Wmv3: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub Wvc1: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub Yuy2: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub Yv12: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IMediaEncodingSubtypesStatics2,
                IMediaEncodingSubtypesStatics2_Vtbl,
                0x4b7cd23d_42ff_4d33_8531_0626bee4b52d
            );
            #[repr(C)]
            pub struct IMediaEncodingSubtypesStatics2_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub Vp9: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub L8: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub L16: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub D16: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IMediaEncodingSubtypesStatics3,
                IMediaEncodingSubtypesStatics3_Vtbl,
                0xba2414e4_883d_464e_a44f_097da08ef7ff
            );
            #[repr(C)]
            pub struct IMediaEncodingSubtypesStatics3_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub Alac: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub Flac: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IMediaEncodingSubtypesStatics4,
                IMediaEncodingSubtypesStatics4_Vtbl,
                0xddece58a_3949_4644_8a2c_59ef02c642fa
            );
            #[repr(C)]
            pub struct IMediaEncodingSubtypesStatics4_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub P010: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IMediaEncodingSubtypesStatics5,
                IMediaEncodingSubtypesStatics5_Vtbl,
                0x5ad4a007_ffce_4760_9828_5d0c99637e6a
            );
            #[repr(C)]
            pub struct IMediaEncodingSubtypesStatics5_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub Heif: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IMediaEncodingSubtypesStatics6,
                IMediaEncodingSubtypesStatics6_Vtbl,
                0xa1252973_a984_5912_93bb_54e7e569e053
            );
            #[repr(C)]
            pub struct IMediaEncodingSubtypesStatics6_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub Pgs: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub Srt: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub Ssa: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub VobSub: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IMediaEncodingSubtypesStatics7,
                IMediaEncodingSubtypesStatics7_Vtbl,
                0x92f2dca7_9937_52a1_b619_ddfad81cd99c
            );
            #[repr(C)]
            pub struct IMediaEncodingSubtypesStatics7_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub Av1: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IMediaRatio,
                IMediaRatio_Vtbl,
                0xd2d0fee5_8929_401d_ac78_7d357e378163
            );
            impl IMediaRatio {
                pub fn SetNumerator(&self, value: u32) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetNumerator)(
                            windows_core::Interface::as_raw(self),
                            value,
                        )
                        .ok()
                    }
                }
                pub fn Numerator(&self) -> windows_core::Result<u32> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).Numerator)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn SetDenominator(&self, value: u32) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetDenominator)(
                            windows_core::Interface::as_raw(self),
                            value,
                        )
                        .ok()
                    }
                }
                pub fn Denominator(&self) -> windows_core::Result<u32> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).Denominator)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
            }
            #[repr(C)]
            pub struct IMediaRatio_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub SetNumerator: unsafe extern "system" fn(*mut core::ffi::c_void, u32) -> windows_core::HRESULT,
                pub Numerator: unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
                pub SetDenominator: unsafe extern "system" fn(*mut core::ffi::c_void, u32) -> windows_core::HRESULT,
                pub Denominator: unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IVideoEncodingProperties,
                IVideoEncodingProperties_Vtbl,
                0x76ee6c9a_37c2_4f2a_880a_1282bbb4373d
            );
            impl IVideoEncodingProperties {
                pub fn SetBitrate(&self, value: u32) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetBitrate)(windows_core::Interface::as_raw(self), value)
                            .ok()
                    }
                }
                pub fn Bitrate(&self) -> windows_core::Result<u32> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).Bitrate)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn SetWidth(&self, value: u32) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetWidth)(windows_core::Interface::as_raw(self), value)
                            .ok()
                    }
                }
                pub fn Width(&self) -> windows_core::Result<u32> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).Width)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn SetHeight(&self, value: u32) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetHeight)(windows_core::Interface::as_raw(self), value)
                            .ok()
                    }
                }
                pub fn Height(&self) -> windows_core::Result<u32> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).Height)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn FrameRate(&self) -> windows_core::Result<MediaRatio> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).FrameRate)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
                pub fn PixelAspectRatio(&self) -> windows_core::Result<MediaRatio> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).PixelAspectRatio)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
            }
            #[repr(C)]
            pub struct IVideoEncodingProperties_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub SetBitrate: unsafe extern "system" fn(*mut core::ffi::c_void, u32) -> windows_core::HRESULT,
                pub Bitrate: unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
                pub SetWidth: unsafe extern "system" fn(*mut core::ffi::c_void, u32) -> windows_core::HRESULT,
                pub Width: unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
                pub SetHeight: unsafe extern "system" fn(*mut core::ffi::c_void, u32) -> windows_core::HRESULT,
                pub Height: unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
                pub FrameRate: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub PixelAspectRatio: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IVideoEncodingProperties2,
                IVideoEncodingProperties2_Vtbl,
                0xf743a1ef_d465_4290_a94b_ef0f1528f8e3
            );
            impl IVideoEncodingProperties2 {
                pub fn SetFormatUserData(&self, value: &[u8]) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetFormatUserData)(
                            windows_core::Interface::as_raw(self),
                            value.len().try_into().unwrap(),
                            value.as_ptr(),
                        )
                        .ok()
                    }
                }
                pub fn GetFormatUserData(&self, value: &mut windows_core::Array<u8>) -> windows_core::Result<()> {
                    value.clear();
                    unsafe {
                        (windows_core::Interface::vtable(self).GetFormatUserData)(
                            windows_core::Interface::as_raw(self),
                            value.set_abi_len(),
                            value as *mut _ as _,
                        )
                        .ok()
                    }
                }
                pub fn SetProfileId(&self, value: i32) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetProfileId)(
                            windows_core::Interface::as_raw(self),
                            value,
                        )
                        .ok()
                    }
                }
                pub fn ProfileId(&self) -> windows_core::Result<i32> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).ProfileId)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
            }
            #[repr(C)]
            pub struct IVideoEncodingProperties2_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub SetFormatUserData:
                    unsafe extern "system" fn(*mut core::ffi::c_void, u32, *const u8) -> windows_core::HRESULT,
                pub GetFormatUserData:
                    unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32, *mut *mut u8) -> windows_core::HRESULT,
                pub SetProfileId: unsafe extern "system" fn(*mut core::ffi::c_void, i32) -> windows_core::HRESULT,
                pub ProfileId: unsafe extern "system" fn(*mut core::ffi::c_void, *mut i32) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IVideoEncodingProperties3,
                IVideoEncodingProperties3_Vtbl,
                0x386bcdc4_873a_479f_b3eb_56c1fcbec6d7
            );
            impl IVideoEncodingProperties3 {
                pub fn StereoscopicVideoPackingMode(&self) -> windows_core::Result<StereoscopicVideoPackingMode> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).StereoscopicVideoPackingMode)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
            }
            #[repr(C)]
            pub struct IVideoEncodingProperties3_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub StereoscopicVideoPackingMode: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut StereoscopicVideoPackingMode,
                ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IVideoEncodingProperties4,
                IVideoEncodingProperties4_Vtbl,
                0x724ef014_c10c_40f2_9d72_3ee13b45fa8e
            );
            impl IVideoEncodingProperties4 {
                pub fn SphericalVideoFrameFormat(&self) -> windows_core::Result<SphericalVideoFrameFormat> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).SphericalVideoFrameFormat)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
            }
            #[repr(C)]
            pub struct IVideoEncodingProperties4_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub SphericalVideoFrameFormat: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut SphericalVideoFrameFormat,
                ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IVideoEncodingProperties5,
                IVideoEncodingProperties5_Vtbl,
                0x4959080f_272f_4ece_a4df_c0ccdb33d840
            );
            impl IVideoEncodingProperties5 {
                pub fn Copy(&self) -> windows_core::Result<VideoEncodingProperties> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).Copy)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
            }
            #[repr(C)]
            pub struct IVideoEncodingProperties5_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub Copy: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IVideoEncodingPropertiesStatics,
                IVideoEncodingPropertiesStatics_Vtbl,
                0x3ce14d44_1dc5_43db_9f38_ebebf90152cb
            );
            #[repr(C)]
            pub struct IVideoEncodingPropertiesStatics_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub CreateH264: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub CreateMpeg2: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub CreateUncompressed: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    u32,
                    u32,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IVideoEncodingPropertiesStatics2,
                IVideoEncodingPropertiesStatics2_Vtbl,
                0xcf1ebd5d_49fe_4d00_b59a_cfa4dfc51944
            );
            #[repr(C)]
            pub struct IVideoEncodingPropertiesStatics2_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub CreateHevc: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IVideoEncodingPropertiesStatics3,
                IVideoEncodingPropertiesStatics3_Vtbl,
                0x65b46685_60da_5e51_91a2_b38c4763b872
            );
            #[repr(C)]
            pub struct IVideoEncodingPropertiesStatics3_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub CreateVp9: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub CreateAv1: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct MediaEncodingProfile(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                MediaEncodingProfile,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            impl MediaEncodingProfile {
                pub fn new() -> windows_core::Result<Self> {
                    Self::IActivationFactory(|f| f.ActivateInstance::<Self>())
                }
                fn IActivationFactory<R, F: FnOnce(&windows_core::imp::IGenericFactory) -> windows_core::Result<R>>(
                    callback: F,
                ) -> windows_core::Result<R> {
                    static SHARED: windows_core::imp::FactoryCache<
                        MediaEncodingProfile,
                        windows_core::imp::IGenericFactory,
                    > = windows_core::imp::FactoryCache::new();
                    SHARED.call(callback)
                }
                pub fn CreateM4a(quality: AudioEncodingQuality) -> windows_core::Result<Self> {
                    Self::IMediaEncodingProfileStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).CreateM4a)(
                            windows_core::Interface::as_raw(this),
                            quality,
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                pub fn CreateMp3(quality: AudioEncodingQuality) -> windows_core::Result<Self> {
                    Self::IMediaEncodingProfileStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).CreateMp3)(
                            windows_core::Interface::as_raw(this),
                            quality,
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                pub fn CreateWma(quality: AudioEncodingQuality) -> windows_core::Result<Self> {
                    Self::IMediaEncodingProfileStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).CreateWma)(
                            windows_core::Interface::as_raw(this),
                            quality,
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                pub fn CreateMp4(quality: VideoEncodingQuality) -> windows_core::Result<Self> {
                    Self::IMediaEncodingProfileStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).CreateMp4)(
                            windows_core::Interface::as_raw(this),
                            quality,
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                pub fn CreateWmv(quality: VideoEncodingQuality) -> windows_core::Result<Self> {
                    Self::IMediaEncodingProfileStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).CreateWmv)(
                            windows_core::Interface::as_raw(this),
                            quality,
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                pub fn CreateFromFileAsync<P0>(file: P0) -> windows_core::Result<windows_future::IAsyncOperation<Self>>
                where
                    P0: windows_core::Param<super::super::Storage::IStorageFile>,
                {
                    Self::IMediaEncodingProfileStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).CreateFromFileAsync)(
                            windows_core::Interface::as_raw(this),
                            file.param().abi(),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                pub fn CreateFromStreamAsync<P0>(
                    stream: P0,
                ) -> windows_core::Result<windows_future::IAsyncOperation<Self>>
                where
                    P0: windows_core::Param<super::super::Storage::Streams::IRandomAccessStream>,
                {
                    Self::IMediaEncodingProfileStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).CreateFromStreamAsync)(
                            windows_core::Interface::as_raw(this),
                            stream.param().abi(),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                pub fn CreateWav(quality: AudioEncodingQuality) -> windows_core::Result<Self> {
                    Self::IMediaEncodingProfileStatics2(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).CreateWav)(
                            windows_core::Interface::as_raw(this),
                            quality,
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                pub fn CreateAvi(quality: VideoEncodingQuality) -> windows_core::Result<Self> {
                    Self::IMediaEncodingProfileStatics2(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).CreateAvi)(
                            windows_core::Interface::as_raw(this),
                            quality,
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                pub fn CreateAlac(quality: AudioEncodingQuality) -> windows_core::Result<Self> {
                    Self::IMediaEncodingProfileStatics3(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).CreateAlac)(
                            windows_core::Interface::as_raw(this),
                            quality,
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                pub fn CreateFlac(quality: AudioEncodingQuality) -> windows_core::Result<Self> {
                    Self::IMediaEncodingProfileStatics3(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).CreateFlac)(
                            windows_core::Interface::as_raw(this),
                            quality,
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                pub fn CreateHevc(quality: VideoEncodingQuality) -> windows_core::Result<Self> {
                    Self::IMediaEncodingProfileStatics3(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).CreateHevc)(
                            windows_core::Interface::as_raw(this),
                            quality,
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                pub fn CreateVp9(quality: VideoEncodingQuality) -> windows_core::Result<Self> {
                    Self::IMediaEncodingProfileStatics4(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).CreateVp9)(
                            windows_core::Interface::as_raw(this),
                            quality,
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                pub fn CreateAv1(quality: VideoEncodingQuality) -> windows_core::Result<Self> {
                    Self::IMediaEncodingProfileStatics4(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).CreateAv1)(
                            windows_core::Interface::as_raw(this),
                            quality,
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                fn IMediaEncodingProfileStatics<
                    R,
                    F: FnOnce(&IMediaEncodingProfileStatics) -> windows_core::Result<R>,
                >(
                    callback: F,
                ) -> windows_core::Result<R> {
                    static SHARED: windows_core::imp::FactoryCache<MediaEncodingProfile, IMediaEncodingProfileStatics> =
                        windows_core::imp::FactoryCache::new();
                    SHARED.call(callback)
                }
                fn IMediaEncodingProfileStatics2<
                    R,
                    F: FnOnce(&IMediaEncodingProfileStatics2) -> windows_core::Result<R>,
                >(
                    callback: F,
                ) -> windows_core::Result<R> {
                    static SHARED: windows_core::imp::FactoryCache<
                        MediaEncodingProfile,
                        IMediaEncodingProfileStatics2,
                    > = windows_core::imp::FactoryCache::new();
                    SHARED.call(callback)
                }
                fn IMediaEncodingProfileStatics3<
                    R,
                    F: FnOnce(&IMediaEncodingProfileStatics3) -> windows_core::Result<R>,
                >(
                    callback: F,
                ) -> windows_core::Result<R> {
                    static SHARED: windows_core::imp::FactoryCache<
                        MediaEncodingProfile,
                        IMediaEncodingProfileStatics3,
                    > = windows_core::imp::FactoryCache::new();
                    SHARED.call(callback)
                }
                fn IMediaEncodingProfileStatics4<
                    R,
                    F: FnOnce(&IMediaEncodingProfileStatics4) -> windows_core::Result<R>,
                >(
                    callback: F,
                ) -> windows_core::Result<R> {
                    static SHARED: windows_core::imp::FactoryCache<
                        MediaEncodingProfile,
                        IMediaEncodingProfileStatics4,
                    > = windows_core::imp::FactoryCache::new();
                    SHARED.call(callback)
                }
            }
            impl windows_core::RuntimeType for MediaEncodingProfile {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, IMediaEncodingProfile>();
            }
            unsafe impl windows_core::Interface for MediaEncodingProfile {
                type Vtable = <IMediaEncodingProfile as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID = <IMediaEncodingProfile as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for MediaEncodingProfile {
                type Target = IMediaEncodingProfile;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for MediaEncodingProfile {
                const NAME: &'static str = "Windows.Media.MediaProperties.MediaEncodingProfile";
            }
            unsafe impl Send for MediaEncodingProfile {}
            unsafe impl Sync for MediaEncodingProfile {}
            pub struct MediaEncodingSubtypes;
            impl MediaEncodingSubtypes {
                pub fn Aac() -> windows_core::Result<String> {
                    Self::IMediaEncodingSubtypesStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).Aac)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                    })
                }
                pub fn AacAdts() -> windows_core::Result<String> {
                    Self::IMediaEncodingSubtypesStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).AacAdts)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                    })
                }
                pub fn Ac3() -> windows_core::Result<String> {
                    Self::IMediaEncodingSubtypesStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).Ac3)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                    })
                }
                pub fn AmrNb() -> windows_core::Result<String> {
                    Self::IMediaEncodingSubtypesStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).AmrNb)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                    })
                }
                pub fn AmrWb() -> windows_core::Result<String> {
                    Self::IMediaEncodingSubtypesStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).AmrWb)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                    })
                }
                pub fn Argb32() -> windows_core::Result<String> {
                    Self::IMediaEncodingSubtypesStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).Argb32)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                    })
                }
                pub fn Asf() -> windows_core::Result<String> {
                    Self::IMediaEncodingSubtypesStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).Asf)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                    })
                }
                pub fn Avi() -> windows_core::Result<String> {
                    Self::IMediaEncodingSubtypesStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).Avi)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                    })
                }
                pub fn Bgra8() -> windows_core::Result<String> {
                    Self::IMediaEncodingSubtypesStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).Bgra8)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                    })
                }
                pub fn Bmp() -> windows_core::Result<String> {
                    Self::IMediaEncodingSubtypesStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).Bmp)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                    })
                }
                pub fn Eac3() -> windows_core::Result<String> {
                    Self::IMediaEncodingSubtypesStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).Eac3)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                    })
                }
                pub fn Float() -> windows_core::Result<String> {
                    Self::IMediaEncodingSubtypesStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).Float)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                    })
                }
                pub fn Gif() -> windows_core::Result<String> {
                    Self::IMediaEncodingSubtypesStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).Gif)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                    })
                }
                pub fn H263() -> windows_core::Result<String> {
                    Self::IMediaEncodingSubtypesStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).H263)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                    })
                }
                pub fn H264() -> windows_core::Result<String> {
                    Self::IMediaEncodingSubtypesStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).H264)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                    })
                }
                pub fn H264Es() -> windows_core::Result<String> {
                    Self::IMediaEncodingSubtypesStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).H264Es)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                    })
                }
                pub fn Hevc() -> windows_core::Result<String> {
                    Self::IMediaEncodingSubtypesStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).Hevc)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                    })
                }
                pub fn HevcEs() -> windows_core::Result<String> {
                    Self::IMediaEncodingSubtypesStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).HevcEs)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                    })
                }
                pub fn Iyuv() -> windows_core::Result<String> {
                    Self::IMediaEncodingSubtypesStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).Iyuv)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                    })
                }
                pub fn Jpeg() -> windows_core::Result<String> {
                    Self::IMediaEncodingSubtypesStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).Jpeg)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                    })
                }
                pub fn JpegXr() -> windows_core::Result<String> {
                    Self::IMediaEncodingSubtypesStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).JpegXr)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                    })
                }
                pub fn Mjpg() -> windows_core::Result<String> {
                    Self::IMediaEncodingSubtypesStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).Mjpg)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                    })
                }
                pub fn Mpeg() -> windows_core::Result<String> {
                    Self::IMediaEncodingSubtypesStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).Mpeg)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                    })
                }
                pub fn Mpeg1() -> windows_core::Result<String> {
                    Self::IMediaEncodingSubtypesStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).Mpeg1)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                    })
                }
                pub fn Mpeg2() -> windows_core::Result<String> {
                    Self::IMediaEncodingSubtypesStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).Mpeg2)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                    })
                }
                pub fn Mp3() -> windows_core::Result<String> {
                    Self::IMediaEncodingSubtypesStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).Mp3)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                    })
                }
                pub fn Mpeg4() -> windows_core::Result<String> {
                    Self::IMediaEncodingSubtypesStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).Mpeg4)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                    })
                }
                pub fn Nv12() -> windows_core::Result<String> {
                    Self::IMediaEncodingSubtypesStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).Nv12)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                    })
                }
                pub fn Pcm() -> windows_core::Result<String> {
                    Self::IMediaEncodingSubtypesStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).Pcm)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                    })
                }
                pub fn Png() -> windows_core::Result<String> {
                    Self::IMediaEncodingSubtypesStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).Png)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                    })
                }
                pub fn Rgb24() -> windows_core::Result<String> {
                    Self::IMediaEncodingSubtypesStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).Rgb24)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                    })
                }
                pub fn Rgb32() -> windows_core::Result<String> {
                    Self::IMediaEncodingSubtypesStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).Rgb32)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                    })
                }
                pub fn Tiff() -> windows_core::Result<String> {
                    Self::IMediaEncodingSubtypesStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).Tiff)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                    })
                }
                pub fn Wave() -> windows_core::Result<String> {
                    Self::IMediaEncodingSubtypesStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).Wave)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                    })
                }
                pub fn Wma8() -> windows_core::Result<String> {
                    Self::IMediaEncodingSubtypesStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).Wma8)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                    })
                }
                pub fn Wma9() -> windows_core::Result<String> {
                    Self::IMediaEncodingSubtypesStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).Wma9)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                    })
                }
                pub fn Wmv3() -> windows_core::Result<String> {
                    Self::IMediaEncodingSubtypesStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).Wmv3)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                    })
                }
                pub fn Wvc1() -> windows_core::Result<String> {
                    Self::IMediaEncodingSubtypesStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).Wvc1)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                    })
                }
                pub fn Yuy2() -> windows_core::Result<String> {
                    Self::IMediaEncodingSubtypesStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).Yuy2)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                    })
                }
                pub fn Yv12() -> windows_core::Result<String> {
                    Self::IMediaEncodingSubtypesStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).Yv12)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                    })
                }
                pub fn Vp9() -> windows_core::Result<String> {
                    Self::IMediaEncodingSubtypesStatics2(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).Vp9)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                    })
                }
                pub fn L8() -> windows_core::Result<String> {
                    Self::IMediaEncodingSubtypesStatics2(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).L8)(windows_core::Interface::as_raw(this), &mut result__)
                            .map(|| {
                                let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                                hstring.to_string_lossy()
                            })
                    })
                }
                pub fn L16() -> windows_core::Result<String> {
                    Self::IMediaEncodingSubtypesStatics2(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).L16)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                    })
                }
                pub fn D16() -> windows_core::Result<String> {
                    Self::IMediaEncodingSubtypesStatics2(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).D16)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                    })
                }
                pub fn Alac() -> windows_core::Result<String> {
                    Self::IMediaEncodingSubtypesStatics3(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).Alac)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                    })
                }
                pub fn Flac() -> windows_core::Result<String> {
                    Self::IMediaEncodingSubtypesStatics3(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).Flac)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                    })
                }
                pub fn P010() -> windows_core::Result<String> {
                    Self::IMediaEncodingSubtypesStatics4(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).P010)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                    })
                }
                pub fn Heif() -> windows_core::Result<String> {
                    Self::IMediaEncodingSubtypesStatics5(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).Heif)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                    })
                }
                pub fn Pgs() -> windows_core::Result<String> {
                    Self::IMediaEncodingSubtypesStatics6(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).Pgs)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                    })
                }
                pub fn Srt() -> windows_core::Result<String> {
                    Self::IMediaEncodingSubtypesStatics6(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).Srt)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                    })
                }
                pub fn Ssa() -> windows_core::Result<String> {
                    Self::IMediaEncodingSubtypesStatics6(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).Ssa)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                    })
                }
                pub fn VobSub() -> windows_core::Result<String> {
                    Self::IMediaEncodingSubtypesStatics6(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).VobSub)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                    })
                }
                pub fn Av1() -> windows_core::Result<String> {
                    Self::IMediaEncodingSubtypesStatics7(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).Av1)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                    })
                }
                fn IMediaEncodingSubtypesStatics<
                    R,
                    F: FnOnce(&IMediaEncodingSubtypesStatics) -> windows_core::Result<R>,
                >(
                    callback: F,
                ) -> windows_core::Result<R> {
                    static SHARED: windows_core::imp::FactoryCache<
                        MediaEncodingSubtypes,
                        IMediaEncodingSubtypesStatics,
                    > = windows_core::imp::FactoryCache::new();
                    SHARED.call(callback)
                }
                fn IMediaEncodingSubtypesStatics2<
                    R,
                    F: FnOnce(&IMediaEncodingSubtypesStatics2) -> windows_core::Result<R>,
                >(
                    callback: F,
                ) -> windows_core::Result<R> {
                    static SHARED: windows_core::imp::FactoryCache<
                        MediaEncodingSubtypes,
                        IMediaEncodingSubtypesStatics2,
                    > = windows_core::imp::FactoryCache::new();
                    SHARED.call(callback)
                }
                fn IMediaEncodingSubtypesStatics3<
                    R,
                    F: FnOnce(&IMediaEncodingSubtypesStatics3) -> windows_core::Result<R>,
                >(
                    callback: F,
                ) -> windows_core::Result<R> {
                    static SHARED: windows_core::imp::FactoryCache<
                        MediaEncodingSubtypes,
                        IMediaEncodingSubtypesStatics3,
                    > = windows_core::imp::FactoryCache::new();
                    SHARED.call(callback)
                }
                fn IMediaEncodingSubtypesStatics4<
                    R,
                    F: FnOnce(&IMediaEncodingSubtypesStatics4) -> windows_core::Result<R>,
                >(
                    callback: F,
                ) -> windows_core::Result<R> {
                    static SHARED: windows_core::imp::FactoryCache<
                        MediaEncodingSubtypes,
                        IMediaEncodingSubtypesStatics4,
                    > = windows_core::imp::FactoryCache::new();
                    SHARED.call(callback)
                }
                fn IMediaEncodingSubtypesStatics5<
                    R,
                    F: FnOnce(&IMediaEncodingSubtypesStatics5) -> windows_core::Result<R>,
                >(
                    callback: F,
                ) -> windows_core::Result<R> {
                    static SHARED: windows_core::imp::FactoryCache<
                        MediaEncodingSubtypes,
                        IMediaEncodingSubtypesStatics5,
                    > = windows_core::imp::FactoryCache::new();
                    SHARED.call(callback)
                }
                fn IMediaEncodingSubtypesStatics6<
                    R,
                    F: FnOnce(&IMediaEncodingSubtypesStatics6) -> windows_core::Result<R>,
                >(
                    callback: F,
                ) -> windows_core::Result<R> {
                    static SHARED: windows_core::imp::FactoryCache<
                        MediaEncodingSubtypes,
                        IMediaEncodingSubtypesStatics6,
                    > = windows_core::imp::FactoryCache::new();
                    SHARED.call(callback)
                }
                fn IMediaEncodingSubtypesStatics7<
                    R,
                    F: FnOnce(&IMediaEncodingSubtypesStatics7) -> windows_core::Result<R>,
                >(
                    callback: F,
                ) -> windows_core::Result<R> {
                    static SHARED: windows_core::imp::FactoryCache<
                        MediaEncodingSubtypes,
                        IMediaEncodingSubtypesStatics7,
                    > = windows_core::imp::FactoryCache::new();
                    SHARED.call(callback)
                }
            }
            impl windows_core::RuntimeName for MediaEncodingSubtypes {
                const NAME: &'static str = "Windows.Media.MediaProperties.MediaEncodingSubtypes";
            }
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct MediaPropertySet(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(MediaPropertySet, windows_core::IUnknown, windows_core::IInspectable, windows_collections::IMap < windows_core::GUID, windows_core::IInspectable >);
            windows_core::imp::required_hierarchy!(
                MediaPropertySet,
                windows_collections::IIterable<
                    windows_collections::IKeyValuePair<windows_core::GUID, windows_core::IInspectable>,
                >
            );
            impl MediaPropertySet {
                pub fn new() -> windows_core::Result<Self> {
                    Self::IActivationFactory(|f| f.ActivateInstance::<Self>())
                }
                fn IActivationFactory<R, F: FnOnce(&windows_core::imp::IGenericFactory) -> windows_core::Result<R>>(
                    callback: F,
                ) -> windows_core::Result<R> {
                    static SHARED: windows_core::imp::FactoryCache<
                        MediaPropertySet,
                        windows_core::imp::IGenericFactory,
                    > = windows_core::imp::FactoryCache::new();
                    SHARED.call(callback)
                }
            }
            impl windows_core::RuntimeType for MediaPropertySet {
                const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<
                    Self,
                    windows_collections::IMap<windows_core::GUID, windows_core::IInspectable>,
                >();
            }
            unsafe impl windows_core::Interface for MediaPropertySet {
                type Vtable = < windows_collections::IMap < windows_core::GUID , windows_core::IInspectable > as windows_core::Interface >::Vtable ;
                const IID: windows_core::GUID = <windows_collections::IMap<
                    windows_core::GUID,
                    windows_core::IInspectable,
                > as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for MediaPropertySet {
                type Target = windows_collections::IMap<windows_core::GUID, windows_core::IInspectable>;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for MediaPropertySet {
                const NAME: &'static str = "Windows.Media.MediaProperties.MediaPropertySet";
            }
            unsafe impl Send for MediaPropertySet {}
            unsafe impl Sync for MediaPropertySet {}
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct MediaRatio(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(MediaRatio, windows_core::IUnknown, windows_core::IInspectable);
            impl windows_core::RuntimeType for MediaRatio {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, IMediaRatio>();
            }
            unsafe impl windows_core::Interface for MediaRatio {
                type Vtable = <IMediaRatio as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID = <IMediaRatio as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for MediaRatio {
                type Target = IMediaRatio;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for MediaRatio {
                const NAME: &'static str = "Windows.Media.MediaProperties.MediaRatio";
            }
            unsafe impl Send for MediaRatio {}
            unsafe impl Sync for MediaRatio {}
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct SphericalVideoFrameFormat(pub i32);
            impl SphericalVideoFrameFormat {
                pub const None: Self = Self(0);
                pub const Unsupported: Self = Self(1);
                pub const Equirectangular: Self = Self(2);
            }
            impl windows_core::imp::TypeKind for SphericalVideoFrameFormat {
                type TypeKind = windows_core::imp::CopyType;
            }
            impl windows_core::RuntimeType for SphericalVideoFrameFormat {
                const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
                    b"enum(Windows.Media.MediaProperties.SphericalVideoFrameFormat;i4)",
                );
                const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
                    b"Windows.Media.MediaProperties.SphericalVideoFrameFormat",
                );
            }
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct StereoscopicVideoPackingMode(pub i32);
            impl StereoscopicVideoPackingMode {
                pub const None: Self = Self(0);
                pub const SideBySide: Self = Self(1);
                pub const TopBottom: Self = Self(2);
            }
            impl windows_core::imp::TypeKind for StereoscopicVideoPackingMode {
                type TypeKind = windows_core::imp::CopyType;
            }
            impl windows_core::RuntimeType for StereoscopicVideoPackingMode {
                const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
                    b"enum(Windows.Media.MediaProperties.StereoscopicVideoPackingMode;i4)",
                );
                const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
                    b"Windows.Media.MediaProperties.StereoscopicVideoPackingMode",
                );
            }
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct VideoEncodingProperties(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                VideoEncodingProperties,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            windows_core::imp::required_hierarchy!(VideoEncodingProperties, IMediaEncodingProperties);
            impl VideoEncodingProperties {
                pub fn new() -> windows_core::Result<Self> {
                    Self::IActivationFactory(|f| f.ActivateInstance::<Self>())
                }
                fn IActivationFactory<R, F: FnOnce(&windows_core::imp::IGenericFactory) -> windows_core::Result<R>>(
                    callback: F,
                ) -> windows_core::Result<R> {
                    static SHARED: windows_core::imp::FactoryCache<
                        VideoEncodingProperties,
                        windows_core::imp::IGenericFactory,
                    > = windows_core::imp::FactoryCache::new();
                    SHARED.call(callback)
                }
                pub fn CreateH264() -> windows_core::Result<Self> {
                    Self::IVideoEncodingPropertiesStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).CreateH264)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                pub fn CreateMpeg2() -> windows_core::Result<Self> {
                    Self::IVideoEncodingPropertiesStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).CreateMpeg2)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                pub fn CreateUncompressed(subtype: &str, width: u32, height: u32) -> windows_core::Result<Self> {
                    Self::IVideoEncodingPropertiesStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).CreateUncompressed)(
                            windows_core::Interface::as_raw(this),
                            core::mem::transmute_copy(&windows_core::HSTRING::from(subtype)),
                            width,
                            height,
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                pub fn CreateHevc() -> windows_core::Result<Self> {
                    Self::IVideoEncodingPropertiesStatics2(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).CreateHevc)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                pub fn CreateVp9() -> windows_core::Result<Self> {
                    Self::IVideoEncodingPropertiesStatics3(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).CreateVp9)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                pub fn CreateAv1() -> windows_core::Result<Self> {
                    Self::IVideoEncodingPropertiesStatics3(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).CreateAv1)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                fn IVideoEncodingPropertiesStatics<
                    R,
                    F: FnOnce(&IVideoEncodingPropertiesStatics) -> windows_core::Result<R>,
                >(
                    callback: F,
                ) -> windows_core::Result<R> {
                    static SHARED: windows_core::imp::FactoryCache<
                        VideoEncodingProperties,
                        IVideoEncodingPropertiesStatics,
                    > = windows_core::imp::FactoryCache::new();
                    SHARED.call(callback)
                }
                fn IVideoEncodingPropertiesStatics2<
                    R,
                    F: FnOnce(&IVideoEncodingPropertiesStatics2) -> windows_core::Result<R>,
                >(
                    callback: F,
                ) -> windows_core::Result<R> {
                    static SHARED: windows_core::imp::FactoryCache<
                        VideoEncodingProperties,
                        IVideoEncodingPropertiesStatics2,
                    > = windows_core::imp::FactoryCache::new();
                    SHARED.call(callback)
                }
                fn IVideoEncodingPropertiesStatics3<
                    R,
                    F: FnOnce(&IVideoEncodingPropertiesStatics3) -> windows_core::Result<R>,
                >(
                    callback: F,
                ) -> windows_core::Result<R> {
                    static SHARED: windows_core::imp::FactoryCache<
                        VideoEncodingProperties,
                        IVideoEncodingPropertiesStatics3,
                    > = windows_core::imp::FactoryCache::new();
                    SHARED.call(callback)
                }
            }
            impl windows_core::RuntimeType for VideoEncodingProperties {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, IVideoEncodingProperties>();
            }
            unsafe impl windows_core::Interface for VideoEncodingProperties {
                type Vtable = <IVideoEncodingProperties as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID = <IVideoEncodingProperties as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for VideoEncodingProperties {
                type Target = IVideoEncodingProperties;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for VideoEncodingProperties {
                const NAME: &'static str = "Windows.Media.MediaProperties.VideoEncodingProperties";
            }
            unsafe impl Send for VideoEncodingProperties {}
            unsafe impl Sync for VideoEncodingProperties {}
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct VideoEncodingQuality(pub i32);
            impl VideoEncodingQuality {
                pub const Auto: Self = Self(0);
                pub const HD1080p: Self = Self(1);
                pub const HD720p: Self = Self(2);
                pub const Wvga: Self = Self(3);
                pub const Ntsc: Self = Self(4);
                pub const Pal: Self = Self(5);
                pub const Vga: Self = Self(6);
                pub const Qvga: Self = Self(7);
                pub const Uhd2160p: Self = Self(8);
                pub const Uhd4320p: Self = Self(9);
            }
            impl windows_core::imp::TypeKind for VideoEncodingQuality {
                type TypeKind = windows_core::imp::CopyType;
            }
            impl windows_core::RuntimeType for VideoEncodingQuality {
                const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
                    b"enum(Windows.Media.MediaProperties.VideoEncodingQuality;i4)",
                );
                const NAME: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::from_slice(b"Windows.Media.MediaProperties.VideoEncodingQuality");
            }
        }
        pub mod Protection {
            windows_core::imp::define_winrt_interface!(
                IMediaProtectionManager,
                IMediaProtectionManager_Vtbl,
                0x45694947_c741_434b_a79e_474c12d93d2f
            );
            #[repr(C)]
            pub struct IMediaProtectionManager_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
            }
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct MediaProtectionManager(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                MediaProtectionManager,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            impl windows_core::RuntimeType for MediaProtectionManager {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, IMediaProtectionManager>();
            }
            unsafe impl windows_core::Interface for MediaProtectionManager {
                type Vtable = <IMediaProtectionManager as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID = <IMediaProtectionManager as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for MediaProtectionManager {
                type Target = IMediaProtectionManager;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for MediaProtectionManager {
                const NAME: &'static str = "Windows.Media.Protection.MediaProtectionManager";
            }
            unsafe impl Send for MediaProtectionManager {}
            unsafe impl Sync for MediaProtectionManager {}
        }
        pub mod Transcoding {
            windows_core::imp::define_winrt_interface!(
                IMediaTranscoder,
                IMediaTranscoder_Vtbl,
                0x190c99d2_a0aa_4d34_86bc_eed1b12c2f5b
            );
            impl IMediaTranscoder {
                pub fn SetTrimStartTime(&self, value: windows_time::TimeSpan) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetTrimStartTime)(
                            windows_core::Interface::as_raw(self),
                            value,
                        )
                        .ok()
                    }
                }
                pub fn TrimStartTime(&self) -> windows_core::Result<windows_time::TimeSpan> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).TrimStartTime)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn SetTrimStopTime(&self, value: windows_time::TimeSpan) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetTrimStopTime)(
                            windows_core::Interface::as_raw(self),
                            value,
                        )
                        .ok()
                    }
                }
                pub fn TrimStopTime(&self) -> windows_core::Result<windows_time::TimeSpan> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).TrimStopTime)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn SetAlwaysReencode(&self, value: bool) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetAlwaysReencode)(
                            windows_core::Interface::as_raw(self),
                            value,
                        )
                        .ok()
                    }
                }
                pub fn AlwaysReencode(&self) -> windows_core::Result<bool> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).AlwaysReencode)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn SetHardwareAccelerationEnabled(&self, value: bool) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetHardwareAccelerationEnabled)(
                            windows_core::Interface::as_raw(self),
                            value,
                        )
                        .ok()
                    }
                }
                pub fn HardwareAccelerationEnabled(&self) -> windows_core::Result<bool> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).HardwareAccelerationEnabled)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn AddAudioEffect(&self, activatableclassid: &str) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).AddAudioEffect)(
                            windows_core::Interface::as_raw(self),
                            core::mem::transmute_copy(&windows_core::HSTRING::from(activatableclassid)),
                        )
                        .ok()
                    }
                }
                pub fn AddAudioEffectWithSettings<P2>(
                    &self,
                    activatableclassid: &str,
                    effectrequired: bool,
                    configuration: P2,
                ) -> windows_core::Result<()>
                where
                    P2: windows_core::Param<super::super::Foundation::Collections::IPropertySet>,
                {
                    unsafe {
                        (windows_core::Interface::vtable(self).AddAudioEffectWithSettings)(
                            windows_core::Interface::as_raw(self),
                            core::mem::transmute_copy(&windows_core::HSTRING::from(activatableclassid)),
                            effectrequired,
                            configuration.param().abi(),
                        )
                        .ok()
                    }
                }
                pub fn AddVideoEffect(&self, activatableclassid: &str) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).AddVideoEffect)(
                            windows_core::Interface::as_raw(self),
                            core::mem::transmute_copy(&windows_core::HSTRING::from(activatableclassid)),
                        )
                        .ok()
                    }
                }
                pub fn AddVideoEffectWithSettings<P2>(
                    &self,
                    activatableclassid: &str,
                    effectrequired: bool,
                    configuration: P2,
                ) -> windows_core::Result<()>
                where
                    P2: windows_core::Param<super::super::Foundation::Collections::IPropertySet>,
                {
                    unsafe {
                        (windows_core::Interface::vtable(self).AddVideoEffectWithSettings)(
                            windows_core::Interface::as_raw(self),
                            core::mem::transmute_copy(&windows_core::HSTRING::from(activatableclassid)),
                            effectrequired,
                            configuration.param().abi(),
                        )
                        .ok()
                    }
                }
                pub fn ClearEffects(&self) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).ClearEffects)(windows_core::Interface::as_raw(self)).ok()
                    }
                }
                pub fn PrepareFileTranscodeAsync<P0, P1, P2>(
                    &self,
                    source: P0,
                    destination: P1,
                    profile: P2,
                ) -> windows_core::Result<windows_future::IAsyncOperation<PrepareTranscodeResult>>
                where
                    P0: windows_core::Param<super::super::Storage::IStorageFile>,
                    P1: windows_core::Param<super::super::Storage::IStorageFile>,
                    P2: windows_core::Param<super::MediaProperties::MediaEncodingProfile>,
                {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).PrepareFileTranscodeAsync)(
                            windows_core::Interface::as_raw(self),
                            source.param().abi(),
                            destination.param().abi(),
                            profile.param().abi(),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
                pub fn PrepareStreamTranscodeAsync<P0, P1, P2>(
                    &self,
                    source: P0,
                    destination: P1,
                    profile: P2,
                ) -> windows_core::Result<windows_future::IAsyncOperation<PrepareTranscodeResult>>
                where
                    P0: windows_core::Param<super::super::Storage::Streams::IRandomAccessStream>,
                    P1: windows_core::Param<super::super::Storage::Streams::IRandomAccessStream>,
                    P2: windows_core::Param<super::MediaProperties::MediaEncodingProfile>,
                {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).PrepareStreamTranscodeAsync)(
                            windows_core::Interface::as_raw(self),
                            source.param().abi(),
                            destination.param().abi(),
                            profile.param().abi(),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
            }
            #[repr(C)]
            pub struct IMediaTranscoder_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub SetTrimStartTime:
                    unsafe extern "system" fn(*mut core::ffi::c_void, windows_time::TimeSpan) -> windows_core::HRESULT,
                pub TrimStartTime: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut windows_time::TimeSpan,
                ) -> windows_core::HRESULT,
                pub SetTrimStopTime:
                    unsafe extern "system" fn(*mut core::ffi::c_void, windows_time::TimeSpan) -> windows_core::HRESULT,
                pub TrimStopTime: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut windows_time::TimeSpan,
                ) -> windows_core::HRESULT,
                pub SetAlwaysReencode: unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
                pub AlwaysReencode:
                    unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
                pub SetHardwareAccelerationEnabled:
                    unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
                pub HardwareAccelerationEnabled:
                    unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
                pub AddAudioEffect:
                    unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> windows_core::HRESULT,
                pub AddAudioEffectWithSettings: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    bool,
                    *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub AddVideoEffect:
                    unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> windows_core::HRESULT,
                pub AddVideoEffectWithSettings: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    bool,
                    *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub ClearEffects: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
                pub PrepareFileTranscodeAsync: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub PrepareStreamTranscodeAsync: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IMediaTranscoder2,
                IMediaTranscoder2_Vtbl,
                0x40531d74_35e0_4f04_8574_ca8bc4e5a082
            );
            impl IMediaTranscoder2 {
                pub fn PrepareMediaStreamSourceTranscodeAsync<P0, P1, P2>(
                    &self,
                    source: P0,
                    destination: P1,
                    profile: P2,
                ) -> windows_core::Result<windows_future::IAsyncOperation<PrepareTranscodeResult>>
                where
                    P0: windows_core::Param<super::Core::IMediaSource>,
                    P1: windows_core::Param<super::super::Storage::Streams::IRandomAccessStream>,
                    P2: windows_core::Param<super::MediaProperties::MediaEncodingProfile>,
                {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).PrepareMediaStreamSourceTranscodeAsync)(
                            windows_core::Interface::as_raw(self),
                            source.param().abi(),
                            destination.param().abi(),
                            profile.param().abi(),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
                pub fn SetVideoProcessingAlgorithm(
                    &self,
                    value: MediaVideoProcessingAlgorithm,
                ) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetVideoProcessingAlgorithm)(
                            windows_core::Interface::as_raw(self),
                            value,
                        )
                        .ok()
                    }
                }
                pub fn VideoProcessingAlgorithm(&self) -> windows_core::Result<MediaVideoProcessingAlgorithm> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).VideoProcessingAlgorithm)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
            }
            #[repr(C)]
            pub struct IMediaTranscoder2_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub PrepareMediaStreamSourceTranscodeAsync: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                )
                    -> windows_core::HRESULT,
                pub SetVideoProcessingAlgorithm: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    MediaVideoProcessingAlgorithm,
                ) -> windows_core::HRESULT,
                pub VideoProcessingAlgorithm: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut MediaVideoProcessingAlgorithm,
                ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IPrepareTranscodeResult,
                IPrepareTranscodeResult_Vtbl,
                0x05f25dce_994f_4a34_9d68_97ccce1730d6
            );
            impl IPrepareTranscodeResult {
                pub fn CanTranscode(&self) -> windows_core::Result<bool> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).CanTranscode)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn FailureReason(&self) -> windows_core::Result<TranscodeFailureReason> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).FailureReason)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn TranscodeAsync(&self) -> windows_core::Result<windows_future::IAsyncActionWithProgress<f64>> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).TranscodeAsync)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
            }
            #[repr(C)]
            pub struct IPrepareTranscodeResult_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub CanTranscode: unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
                pub FailureReason: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut TranscodeFailureReason,
                ) -> windows_core::HRESULT,
                pub TranscodeAsync: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct MediaTranscoder(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                MediaTranscoder,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            impl MediaTranscoder {
                pub fn new() -> windows_core::Result<Self> {
                    Self::IActivationFactory(|f| f.ActivateInstance::<Self>())
                }
                fn IActivationFactory<R, F: FnOnce(&windows_core::imp::IGenericFactory) -> windows_core::Result<R>>(
                    callback: F,
                ) -> windows_core::Result<R> {
                    static SHARED: windows_core::imp::FactoryCache<
                        MediaTranscoder,
                        windows_core::imp::IGenericFactory,
                    > = windows_core::imp::FactoryCache::new();
                    SHARED.call(callback)
                }
            }
            impl windows_core::RuntimeType for MediaTranscoder {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, IMediaTranscoder>();
            }
            unsafe impl windows_core::Interface for MediaTranscoder {
                type Vtable = <IMediaTranscoder as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID = <IMediaTranscoder as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for MediaTranscoder {
                type Target = IMediaTranscoder;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for MediaTranscoder {
                const NAME: &'static str = "Windows.Media.Transcoding.MediaTranscoder";
            }
            unsafe impl Send for MediaTranscoder {}
            unsafe impl Sync for MediaTranscoder {}
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct MediaVideoProcessingAlgorithm(pub i32);
            impl MediaVideoProcessingAlgorithm {
                pub const Default: Self = Self(0);
                pub const MrfCrf444: Self = Self(1);
            }
            impl windows_core::imp::TypeKind for MediaVideoProcessingAlgorithm {
                type TypeKind = windows_core::imp::CopyType;
            }
            impl windows_core::RuntimeType for MediaVideoProcessingAlgorithm {
                const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
                    b"enum(Windows.Media.Transcoding.MediaVideoProcessingAlgorithm;i4)",
                );
                const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
                    b"Windows.Media.Transcoding.MediaVideoProcessingAlgorithm",
                );
            }
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct PrepareTranscodeResult(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                PrepareTranscodeResult,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            impl windows_core::RuntimeType for PrepareTranscodeResult {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, IPrepareTranscodeResult>();
            }
            unsafe impl windows_core::Interface for PrepareTranscodeResult {
                type Vtable = <IPrepareTranscodeResult as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID = <IPrepareTranscodeResult as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for PrepareTranscodeResult {
                type Target = IPrepareTranscodeResult;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for PrepareTranscodeResult {
                const NAME: &'static str = "Windows.Media.Transcoding.PrepareTranscodeResult";
            }
            unsafe impl Send for PrepareTranscodeResult {}
            unsafe impl Sync for PrepareTranscodeResult {}
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct TranscodeFailureReason(pub i32);
            impl TranscodeFailureReason {
                pub const None: Self = Self(0);
                pub const Unknown: Self = Self(1);
                pub const InvalidProfile: Self = Self(2);
                pub const CodecNotFound: Self = Self(3);
            }
            impl windows_core::imp::TypeKind for TranscodeFailureReason {
                type TypeKind = windows_core::imp::CopyType;
            }
            impl windows_core::RuntimeType for TranscodeFailureReason {
                const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
                    b"enum(Windows.Media.Transcoding.TranscodeFailureReason;i4)",
                );
                const NAME: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::from_slice(b"Windows.Media.Transcoding.TranscodeFailureReason");
            }
        }
    }
    pub mod Security {
        pub mod Cryptography {
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct BinaryStringEncoding(pub i32);
            impl BinaryStringEncoding {
                pub const Utf8: Self = Self(0);
                pub const Utf16LE: Self = Self(1);
                pub const Utf16BE: Self = Self(2);
            }
            impl windows_core::imp::TypeKind for BinaryStringEncoding {
                type TypeKind = windows_core::imp::CopyType;
            }
            impl windows_core::RuntimeType for BinaryStringEncoding {
                const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
                    b"enum(Windows.Security.Cryptography.BinaryStringEncoding;i4)",
                );
                const NAME: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::from_slice(b"Windows.Security.Cryptography.BinaryStringEncoding");
            }
            pub struct CryptographicBuffer;
            impl CryptographicBuffer {
                pub fn Compare<P0, P1>(object1: P0, object2: P1) -> windows_core::Result<bool>
                where
                    P0: windows_core::Param<super::super::Storage::Streams::IBuffer>,
                    P1: windows_core::Param<super::super::Storage::Streams::IBuffer>,
                {
                    Self::ICryptographicBufferStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).Compare)(
                            windows_core::Interface::as_raw(this),
                            object1.param().abi(),
                            object2.param().abi(),
                            &mut result__,
                        )
                        .map(|| result__)
                    })
                }
                pub fn GenerateRandom(length: u32) -> windows_core::Result<super::super::Storage::Streams::IBuffer> {
                    Self::ICryptographicBufferStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).GenerateRandom)(
                            windows_core::Interface::as_raw(this),
                            length,
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                pub fn GenerateRandomNumber() -> windows_core::Result<u32> {
                    Self::ICryptographicBufferStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).GenerateRandomNumber)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .map(|| result__)
                    })
                }
                pub fn CreateFromByteArray(
                    value: &[u8],
                ) -> windows_core::Result<super::super::Storage::Streams::IBuffer> {
                    Self::ICryptographicBufferStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).CreateFromByteArray)(
                            windows_core::Interface::as_raw(this),
                            value.len().try_into().unwrap(),
                            value.as_ptr(),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                pub fn CopyToByteArray<P0>(buffer: P0, value: &mut windows_core::Array<u8>) -> windows_core::Result<()>
                where
                    P0: windows_core::Param<super::super::Storage::Streams::IBuffer>,
                {
                    value.clear();
                    Self::ICryptographicBufferStatics(|this| unsafe {
                        (windows_core::Interface::vtable(this).CopyToByteArray)(
                            windows_core::Interface::as_raw(this),
                            buffer.param().abi(),
                            value.set_abi_len(),
                            value as *mut _ as _,
                        )
                        .ok()
                    })
                }
                pub fn DecodeFromHexString(
                    value: &str,
                ) -> windows_core::Result<super::super::Storage::Streams::IBuffer> {
                    Self::ICryptographicBufferStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).DecodeFromHexString)(
                            windows_core::Interface::as_raw(this),
                            core::mem::transmute_copy(&windows_core::HSTRING::from(value)),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                pub fn EncodeToHexString<P0>(buffer: P0) -> windows_core::Result<String>
                where
                    P0: windows_core::Param<super::super::Storage::Streams::IBuffer>,
                {
                    Self::ICryptographicBufferStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).EncodeToHexString)(
                            windows_core::Interface::as_raw(this),
                            buffer.param().abi(),
                            &mut result__,
                        )
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                    })
                }
                pub fn DecodeFromBase64String(
                    value: &str,
                ) -> windows_core::Result<super::super::Storage::Streams::IBuffer> {
                    Self::ICryptographicBufferStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).DecodeFromBase64String)(
                            windows_core::Interface::as_raw(this),
                            core::mem::transmute_copy(&windows_core::HSTRING::from(value)),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                pub fn EncodeToBase64String<P0>(buffer: P0) -> windows_core::Result<String>
                where
                    P0: windows_core::Param<super::super::Storage::Streams::IBuffer>,
                {
                    Self::ICryptographicBufferStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).EncodeToBase64String)(
                            windows_core::Interface::as_raw(this),
                            buffer.param().abi(),
                            &mut result__,
                        )
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                    })
                }
                pub fn ConvertStringToBinary(
                    value: &str,
                    encoding: BinaryStringEncoding,
                ) -> windows_core::Result<super::super::Storage::Streams::IBuffer> {
                    Self::ICryptographicBufferStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).ConvertStringToBinary)(
                            windows_core::Interface::as_raw(this),
                            core::mem::transmute_copy(&windows_core::HSTRING::from(value)),
                            encoding,
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                pub fn ConvertBinaryToString<P1>(
                    encoding: BinaryStringEncoding,
                    buffer: P1,
                ) -> windows_core::Result<String>
                where
                    P1: windows_core::Param<super::super::Storage::Streams::IBuffer>,
                {
                    Self::ICryptographicBufferStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).ConvertBinaryToString)(
                            windows_core::Interface::as_raw(this),
                            encoding,
                            buffer.param().abi(),
                            &mut result__,
                        )
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                    })
                }
                fn ICryptographicBufferStatics<
                    R,
                    F: FnOnce(&ICryptographicBufferStatics) -> windows_core::Result<R>,
                >(
                    callback: F,
                ) -> windows_core::Result<R> {
                    static SHARED: windows_core::imp::FactoryCache<CryptographicBuffer, ICryptographicBufferStatics> =
                        windows_core::imp::FactoryCache::new();
                    SHARED.call(callback)
                }
            }
            impl windows_core::RuntimeName for CryptographicBuffer {
                const NAME: &'static str = "Windows.Security.Cryptography.CryptographicBuffer";
            }
            windows_core::imp::define_winrt_interface!(
                ICryptographicBufferStatics,
                ICryptographicBufferStatics_Vtbl,
                0x320b7e22_3cb0_4cdf_8663_1d28910065eb
            );
            #[repr(C)]
            pub struct ICryptographicBufferStatics_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub Compare: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    *mut bool,
                ) -> windows_core::HRESULT,
                pub GenerateRandom: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    u32,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub GenerateRandomNumber:
                    unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
                pub CreateFromByteArray: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    u32,
                    *const u8,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub CopyToByteArray: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    *mut u32,
                    *mut *mut u8,
                ) -> windows_core::HRESULT,
                pub DecodeFromHexString: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub EncodeToHexString: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub DecodeFromBase64String: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub EncodeToBase64String: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub ConvertStringToBinary: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    BinaryStringEncoding,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub ConvertBinaryToString: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    BinaryStringEncoding,
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
        }
    }
    pub mod Storage {
        #[repr(transparent)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct FileAccessMode(pub i32);
        impl FileAccessMode {
            pub const Read: Self = Self(0);
            pub const ReadWrite: Self = Self(1);
        }
        impl windows_core::imp::TypeKind for FileAccessMode {
            type TypeKind = windows_core::imp::CopyType;
        }
        impl windows_core::RuntimeType for FileAccessMode {
            const SIGNATURE: windows_core::imp::ConstBuffer =
                windows_core::imp::ConstBuffer::from_slice(b"enum(Windows.Storage.FileAccessMode;i4)");
            const NAME: windows_core::imp::ConstBuffer =
                windows_core::imp::ConstBuffer::from_slice(b"Windows.Storage.FileAccessMode");
        }
        #[repr(transparent)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct FileAttributes(pub u32);
        impl FileAttributes {
            pub const Normal: Self = Self(0);
            pub const ReadOnly: Self = Self(1);
            pub const Directory: Self = Self(16);
            pub const Archive: Self = Self(32);
            pub const Temporary: Self = Self(256);
            pub const LocallyIncomplete: Self = Self(512);
        }
        impl windows_core::imp::TypeKind for FileAttributes {
            type TypeKind = windows_core::imp::CopyType;
        }
        impl windows_core::RuntimeType for FileAttributes {
            const SIGNATURE: windows_core::imp::ConstBuffer =
                windows_core::imp::ConstBuffer::from_slice(b"enum(Windows.Storage.FileAttributes;u4)");
            const NAME: windows_core::imp::ConstBuffer =
                windows_core::imp::ConstBuffer::from_slice(b"Windows.Storage.FileAttributes");
        }
        impl FileAttributes {
            pub const fn contains(&self, other: Self) -> bool {
                self.0 & other.0 == other.0
            }
        }
        impl core::ops::BitOr for FileAttributes {
            type Output = Self;
            fn bitor(self, other: Self) -> Self {
                Self(self.0 | other.0)
            }
        }
        impl core::ops::BitAnd for FileAttributes {
            type Output = Self;
            fn bitand(self, other: Self) -> Self {
                Self(self.0 & other.0)
            }
        }
        impl core::ops::BitOrAssign for FileAttributes {
            fn bitor_assign(&mut self, other: Self) {
                self.0.bitor_assign(other.0);
            }
        }
        impl core::ops::BitAndAssign for FileAttributes {
            fn bitand_assign(&mut self, other: Self) {
                self.0.bitand_assign(other.0);
            }
        }
        impl core::ops::Not for FileAttributes {
            type Output = Self;
            fn not(self) -> Self {
                Self(self.0.not())
            }
        }
        windows_core::imp::define_winrt_interface!(
            IStorageFile,
            IStorageFile_Vtbl,
            0xfa3f6186_4214_428c_a64c_14c9ac7315ea
        );
        windows_core::imp::interface_hierarchy!(IStorageFile, windows_core::IUnknown, windows_core::IInspectable);
        impl IStorageFile {
            pub fn FileType(&self) -> windows_core::Result<String> {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).FileType)(
                        windows_core::Interface::as_raw(self),
                        &mut result__,
                    )
                    .map(|| {
                        let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                        hstring.to_string_lossy()
                    })
                }
            }
            pub fn ContentType(&self) -> windows_core::Result<String> {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).ContentType)(
                        windows_core::Interface::as_raw(self),
                        &mut result__,
                    )
                    .map(|| {
                        let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                        hstring.to_string_lossy()
                    })
                }
            }
            pub fn OpenAsync(
                &self,
                accessmode: FileAccessMode,
            ) -> windows_core::Result<windows_future::IAsyncOperation<Streams::IRandomAccessStream>> {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).OpenAsync)(
                        windows_core::Interface::as_raw(self),
                        accessmode,
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                }
            }
            pub fn OpenTransactedWriteAsync(
                &self,
            ) -> windows_core::Result<windows_future::IAsyncOperation<StorageStreamTransaction>> {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).OpenTransactedWriteAsync)(
                        windows_core::Interface::as_raw(self),
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                }
            }
            pub fn CopyOverloadDefaultNameAndOptions<P0>(
                &self,
                destinationfolder: P0,
            ) -> windows_core::Result<windows_future::IAsyncOperation<StorageFile>>
            where
                P0: windows_core::Param<IStorageFolder>,
            {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).CopyOverloadDefaultNameAndOptions)(
                        windows_core::Interface::as_raw(self),
                        destinationfolder.param().abi(),
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                }
            }
            pub fn CopyOverloadDefaultOptions<P0>(
                &self,
                destinationfolder: P0,
                desirednewname: &str,
            ) -> windows_core::Result<windows_future::IAsyncOperation<StorageFile>>
            where
                P0: windows_core::Param<IStorageFolder>,
            {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).CopyOverloadDefaultOptions)(
                        windows_core::Interface::as_raw(self),
                        destinationfolder.param().abi(),
                        core::mem::transmute_copy(&windows_core::HSTRING::from(desirednewname)),
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                }
            }
            pub fn CopyOverload<P0>(
                &self,
                destinationfolder: P0,
                desirednewname: &str,
                option: NameCollisionOption,
            ) -> windows_core::Result<windows_future::IAsyncOperation<StorageFile>>
            where
                P0: windows_core::Param<IStorageFolder>,
            {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).CopyOverload)(
                        windows_core::Interface::as_raw(self),
                        destinationfolder.param().abi(),
                        core::mem::transmute_copy(&windows_core::HSTRING::from(desirednewname)),
                        option,
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                }
            }
            pub fn CopyAndReplaceAsync<P0>(
                &self,
                filetoreplace: P0,
            ) -> windows_core::Result<windows_future::IAsyncAction>
            where
                P0: windows_core::Param<Self>,
            {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).CopyAndReplaceAsync)(
                        windows_core::Interface::as_raw(self),
                        filetoreplace.param().abi(),
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                }
            }
            pub fn MoveOverloadDefaultNameAndOptions<P0>(
                &self,
                destinationfolder: P0,
            ) -> windows_core::Result<windows_future::IAsyncAction>
            where
                P0: windows_core::Param<IStorageFolder>,
            {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).MoveOverloadDefaultNameAndOptions)(
                        windows_core::Interface::as_raw(self),
                        destinationfolder.param().abi(),
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                }
            }
            pub fn MoveOverloadDefaultOptions<P0>(
                &self,
                destinationfolder: P0,
                desirednewname: &str,
            ) -> windows_core::Result<windows_future::IAsyncAction>
            where
                P0: windows_core::Param<IStorageFolder>,
            {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).MoveOverloadDefaultOptions)(
                        windows_core::Interface::as_raw(self),
                        destinationfolder.param().abi(),
                        core::mem::transmute_copy(&windows_core::HSTRING::from(desirednewname)),
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                }
            }
            pub fn MoveOverload<P0>(
                &self,
                destinationfolder: P0,
                desirednewname: &str,
                option: NameCollisionOption,
            ) -> windows_core::Result<windows_future::IAsyncAction>
            where
                P0: windows_core::Param<IStorageFolder>,
            {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).MoveOverload)(
                        windows_core::Interface::as_raw(self),
                        destinationfolder.param().abi(),
                        core::mem::transmute_copy(&windows_core::HSTRING::from(desirednewname)),
                        option,
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                }
            }
            pub fn MoveAndReplaceAsync<P0>(
                &self,
                filetoreplace: P0,
            ) -> windows_core::Result<windows_future::IAsyncAction>
            where
                P0: windows_core::Param<Self>,
            {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).MoveAndReplaceAsync)(
                        windows_core::Interface::as_raw(self),
                        filetoreplace.param().abi(),
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                }
            }
        }
        #[repr(C)]
        pub struct IStorageFile_Vtbl {
            pub base__: windows_core::IInspectable_Vtbl,
            pub FileType:
                unsafe extern "system" fn(*mut core::ffi::c_void, *mut *mut core::ffi::c_void) -> windows_core::HRESULT,
            pub ContentType:
                unsafe extern "system" fn(*mut core::ffi::c_void, *mut *mut core::ffi::c_void) -> windows_core::HRESULT,
            pub OpenAsync: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                FileAccessMode,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub OpenTransactedWriteAsync:
                unsafe extern "system" fn(*mut core::ffi::c_void, *mut *mut core::ffi::c_void) -> windows_core::HRESULT,
            pub CopyOverloadDefaultNameAndOptions: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *mut core::ffi::c_void,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CopyOverloadDefaultOptions: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *mut core::ffi::c_void,
                *mut core::ffi::c_void,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CopyOverload: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *mut core::ffi::c_void,
                *mut core::ffi::c_void,
                NameCollisionOption,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CopyAndReplaceAsync: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *mut core::ffi::c_void,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub MoveOverloadDefaultNameAndOptions: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *mut core::ffi::c_void,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub MoveOverloadDefaultOptions: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *mut core::ffi::c_void,
                *mut core::ffi::c_void,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub MoveOverload: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *mut core::ffi::c_void,
                *mut core::ffi::c_void,
                NameCollisionOption,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub MoveAndReplaceAsync: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *mut core::ffi::c_void,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
        }
        windows_core::imp::define_winrt_interface!(
            IStorageFile2,
            IStorageFile2_Vtbl,
            0x954e4bcf_0a77_42fb_b777_c2ed58a52e44
        );
        windows_core::imp::interface_hierarchy!(IStorageFile2, windows_core::IUnknown, windows_core::IInspectable);
        impl IStorageFile2 {
            pub fn OpenWithOptionsAsync(
                &self,
                accessmode: FileAccessMode,
                options: StorageOpenOptions,
            ) -> windows_core::Result<windows_future::IAsyncOperation<Streams::IRandomAccessStream>> {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).OpenWithOptionsAsync)(
                        windows_core::Interface::as_raw(self),
                        accessmode,
                        options,
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                }
            }
            pub fn OpenTransactedWriteWithOptionsAsync(
                &self,
                options: StorageOpenOptions,
            ) -> windows_core::Result<windows_future::IAsyncOperation<StorageStreamTransaction>> {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).OpenTransactedWriteWithOptionsAsync)(
                        windows_core::Interface::as_raw(self),
                        options,
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                }
            }
        }
        #[repr(C)]
        pub struct IStorageFile2_Vtbl {
            pub base__: windows_core::IInspectable_Vtbl,
            pub OpenWithOptionsAsync: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                FileAccessMode,
                StorageOpenOptions,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub OpenTransactedWriteWithOptionsAsync: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                StorageOpenOptions,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
        }
        windows_core::imp::define_winrt_interface!(
            IStorageFilePropertiesWithAvailability,
            IStorageFilePropertiesWithAvailability_Vtbl,
            0xafcbbe9b_582b_4133_9648_e44ca46ee491
        );
        windows_core::imp::interface_hierarchy!(
            IStorageFilePropertiesWithAvailability,
            windows_core::IUnknown,
            windows_core::IInspectable
        );
        impl IStorageFilePropertiesWithAvailability {
            pub fn IsAvailable(&self) -> windows_core::Result<bool> {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).IsAvailable)(
                        windows_core::Interface::as_raw(self),
                        &mut result__,
                    )
                    .map(|| result__)
                }
            }
        }
        #[repr(C)]
        pub struct IStorageFilePropertiesWithAvailability_Vtbl {
            pub base__: windows_core::IInspectable_Vtbl,
            pub IsAvailable: unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
        }
        windows_core::imp::define_winrt_interface!(
            IStorageFileStatics,
            IStorageFileStatics_Vtbl,
            0x5984c710_daf2_43c8_8bb4_a4d3eacfd03f
        );
        #[repr(C)]
        pub struct IStorageFileStatics_Vtbl {
            pub base__: windows_core::IInspectable_Vtbl,
            pub GetFileFromPathAsync: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *mut core::ffi::c_void,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub GetFileFromApplicationUriAsync: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *mut core::ffi::c_void,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CreateStreamedFileAsync: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *mut core::ffi::c_void,
                *mut core::ffi::c_void,
                *mut core::ffi::c_void,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub ReplaceWithStreamedFileAsync: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *mut core::ffi::c_void,
                *mut core::ffi::c_void,
                *mut core::ffi::c_void,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CreateStreamedFileFromUriAsync: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *mut core::ffi::c_void,
                *mut core::ffi::c_void,
                *mut core::ffi::c_void,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub ReplaceWithStreamedFileFromUriAsync: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *mut core::ffi::c_void,
                *mut core::ffi::c_void,
                *mut core::ffi::c_void,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
        }
        windows_core::imp::define_winrt_interface!(
            IStorageFileStatics2,
            IStorageFileStatics2_Vtbl,
            0x5c76a781_212e_4af9_8f04_740cae108974
        );
        #[repr(C)]
        pub struct IStorageFileStatics2_Vtbl {
            pub base__: windows_core::IInspectable_Vtbl,
            pub GetFileFromPathForUserAsync: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *mut core::ffi::c_void,
                *mut core::ffi::c_void,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
        }
        windows_core::imp::define_winrt_interface!(
            IStorageFolder,
            IStorageFolder_Vtbl,
            0x72d1cb78_b3ef_4f75_a80b_6fd9dae2944b
        );
        windows_core::imp::interface_hierarchy!(IStorageFolder, windows_core::IUnknown, windows_core::IInspectable);
        #[repr(C)]
        pub struct IStorageFolder_Vtbl {
            pub base__: windows_core::IInspectable_Vtbl,
        }
        windows_core::imp::define_winrt_interface!(
            IStorageItem,
            IStorageItem_Vtbl,
            0x4207a996_ca2f_42f7_bde8_8b10457a7f30
        );
        windows_core::imp::interface_hierarchy!(IStorageItem, windows_core::IUnknown, windows_core::IInspectable);
        impl IStorageItem {
            pub fn RenameAsyncOverloadDefaultOptions(
                &self,
                desiredname: &str,
            ) -> windows_core::Result<windows_future::IAsyncAction> {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).RenameAsyncOverloadDefaultOptions)(
                        windows_core::Interface::as_raw(self),
                        core::mem::transmute_copy(&windows_core::HSTRING::from(desiredname)),
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                }
            }
            pub fn RenameAsync(
                &self,
                desiredname: &str,
                option: NameCollisionOption,
            ) -> windows_core::Result<windows_future::IAsyncAction> {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).RenameAsync)(
                        windows_core::Interface::as_raw(self),
                        core::mem::transmute_copy(&windows_core::HSTRING::from(desiredname)),
                        option,
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                }
            }
            pub fn DeleteAsyncOverloadDefaultOptions(&self) -> windows_core::Result<windows_future::IAsyncAction> {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).DeleteAsyncOverloadDefaultOptions)(
                        windows_core::Interface::as_raw(self),
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                }
            }
            pub fn DeleteAsync(
                &self,
                option: StorageDeleteOption,
            ) -> windows_core::Result<windows_future::IAsyncAction> {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).DeleteAsync)(
                        windows_core::Interface::as_raw(self),
                        option,
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                }
            }
            pub fn GetBasicPropertiesAsync(
                &self,
            ) -> windows_core::Result<windows_future::IAsyncOperation<FileProperties::BasicProperties>> {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).GetBasicPropertiesAsync)(
                        windows_core::Interface::as_raw(self),
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                }
            }
            pub fn Name(&self) -> windows_core::Result<String> {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).Name)(windows_core::Interface::as_raw(self), &mut result__)
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                }
            }
            pub fn Path(&self) -> windows_core::Result<String> {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).Path)(windows_core::Interface::as_raw(self), &mut result__)
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                }
            }
            pub fn Attributes(&self) -> windows_core::Result<FileAttributes> {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).Attributes)(
                        windows_core::Interface::as_raw(self),
                        &mut result__,
                    )
                    .map(|| result__)
                }
            }
            pub fn DateCreated(&self) -> windows_core::Result<windows_time::DateTime> {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).DateCreated)(
                        windows_core::Interface::as_raw(self),
                        &mut result__,
                    )
                    .map(|| result__)
                }
            }
            pub fn IsOfType(&self, r#type: StorageItemTypes) -> windows_core::Result<bool> {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).IsOfType)(
                        windows_core::Interface::as_raw(self),
                        r#type,
                        &mut result__,
                    )
                    .map(|| result__)
                }
            }
        }
        #[repr(C)]
        pub struct IStorageItem_Vtbl {
            pub base__: windows_core::IInspectable_Vtbl,
            pub RenameAsyncOverloadDefaultOptions: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *mut core::ffi::c_void,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub RenameAsync: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *mut core::ffi::c_void,
                NameCollisionOption,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub DeleteAsyncOverloadDefaultOptions:
                unsafe extern "system" fn(*mut core::ffi::c_void, *mut *mut core::ffi::c_void) -> windows_core::HRESULT,
            pub DeleteAsync: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                StorageDeleteOption,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub GetBasicPropertiesAsync:
                unsafe extern "system" fn(*mut core::ffi::c_void, *mut *mut core::ffi::c_void) -> windows_core::HRESULT,
            pub Name:
                unsafe extern "system" fn(*mut core::ffi::c_void, *mut *mut core::ffi::c_void) -> windows_core::HRESULT,
            pub Path:
                unsafe extern "system" fn(*mut core::ffi::c_void, *mut *mut core::ffi::c_void) -> windows_core::HRESULT,
            pub Attributes:
                unsafe extern "system" fn(*mut core::ffi::c_void, *mut FileAttributes) -> windows_core::HRESULT,
            pub DateCreated:
                unsafe extern "system" fn(*mut core::ffi::c_void, *mut windows_time::DateTime) -> windows_core::HRESULT,
            pub IsOfType:
                unsafe extern "system" fn(*mut core::ffi::c_void, StorageItemTypes, *mut bool) -> windows_core::HRESULT,
        }
        windows_core::imp::define_winrt_interface!(
            IStorageItem2,
            IStorageItem2_Vtbl,
            0x53f926d2_083c_4283_b45b_81c007237e44
        );
        windows_core::imp::interface_hierarchy!(IStorageItem2, windows_core::IUnknown, windows_core::IInspectable);
        impl IStorageItem2 {
            pub fn GetParentAsync(&self) -> windows_core::Result<windows_future::IAsyncOperation<StorageFolder>> {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).GetParentAsync)(
                        windows_core::Interface::as_raw(self),
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                }
            }
            pub fn IsEqual<P0>(&self, item: P0) -> windows_core::Result<bool>
            where
                P0: windows_core::Param<IStorageItem>,
            {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).IsEqual)(
                        windows_core::Interface::as_raw(self),
                        item.param().abi(),
                        &mut result__,
                    )
                    .map(|| result__)
                }
            }
        }
        #[repr(C)]
        pub struct IStorageItem2_Vtbl {
            pub base__: windows_core::IInspectable_Vtbl,
            pub GetParentAsync:
                unsafe extern "system" fn(*mut core::ffi::c_void, *mut *mut core::ffi::c_void) -> windows_core::HRESULT,
            pub IsEqual: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *mut core::ffi::c_void,
                *mut bool,
            ) -> windows_core::HRESULT,
        }
        windows_core::imp::define_winrt_interface!(
            IStorageItemProperties,
            IStorageItemProperties_Vtbl,
            0x86664478_8029_46fe_a789_1c2f3e2ffb5c
        );
        windows_core::imp::interface_hierarchy!(
            IStorageItemProperties,
            windows_core::IUnknown,
            windows_core::IInspectable
        );
        impl IStorageItemProperties {
            pub fn GetThumbnailAsyncOverloadDefaultSizeDefaultOptions(
                &self,
                mode: FileProperties::ThumbnailMode,
            ) -> windows_core::Result<windows_future::IAsyncOperation<FileProperties::StorageItemThumbnail>>
            {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).GetThumbnailAsyncOverloadDefaultSizeDefaultOptions)(
                        windows_core::Interface::as_raw(self),
                        mode,
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                }
            }
            pub fn GetThumbnailAsyncOverloadDefaultOptions(
                &self,
                mode: FileProperties::ThumbnailMode,
                requestedsize: u32,
            ) -> windows_core::Result<windows_future::IAsyncOperation<FileProperties::StorageItemThumbnail>>
            {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).GetThumbnailAsyncOverloadDefaultOptions)(
                        windows_core::Interface::as_raw(self),
                        mode,
                        requestedsize,
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                }
            }
            pub fn GetThumbnailAsync(
                &self,
                mode: FileProperties::ThumbnailMode,
                requestedsize: u32,
                options: FileProperties::ThumbnailOptions,
            ) -> windows_core::Result<windows_future::IAsyncOperation<FileProperties::StorageItemThumbnail>>
            {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).GetThumbnailAsync)(
                        windows_core::Interface::as_raw(self),
                        mode,
                        requestedsize,
                        options,
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                }
            }
            pub fn DisplayName(&self) -> windows_core::Result<String> {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).DisplayName)(
                        windows_core::Interface::as_raw(self),
                        &mut result__,
                    )
                    .map(|| {
                        let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                        hstring.to_string_lossy()
                    })
                }
            }
            pub fn DisplayType(&self) -> windows_core::Result<String> {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).DisplayType)(
                        windows_core::Interface::as_raw(self),
                        &mut result__,
                    )
                    .map(|| {
                        let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                        hstring.to_string_lossy()
                    })
                }
            }
            pub fn FolderRelativeId(&self) -> windows_core::Result<String> {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).FolderRelativeId)(
                        windows_core::Interface::as_raw(self),
                        &mut result__,
                    )
                    .map(|| {
                        let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                        hstring.to_string_lossy()
                    })
                }
            }
            pub fn Properties(&self) -> windows_core::Result<FileProperties::StorageItemContentProperties> {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).Properties)(
                        windows_core::Interface::as_raw(self),
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                }
            }
        }
        #[repr(C)]
        pub struct IStorageItemProperties_Vtbl {
            pub base__: windows_core::IInspectable_Vtbl,
            pub GetThumbnailAsyncOverloadDefaultSizeDefaultOptions: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                FileProperties::ThumbnailMode,
                *mut *mut core::ffi::c_void,
            )
                -> windows_core::HRESULT,
            pub GetThumbnailAsyncOverloadDefaultOptions: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                FileProperties::ThumbnailMode,
                u32,
                *mut *mut core::ffi::c_void,
            )
                -> windows_core::HRESULT,
            pub GetThumbnailAsync: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                FileProperties::ThumbnailMode,
                u32,
                FileProperties::ThumbnailOptions,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub DisplayName:
                unsafe extern "system" fn(*mut core::ffi::c_void, *mut *mut core::ffi::c_void) -> windows_core::HRESULT,
            pub DisplayType:
                unsafe extern "system" fn(*mut core::ffi::c_void, *mut *mut core::ffi::c_void) -> windows_core::HRESULT,
            pub FolderRelativeId:
                unsafe extern "system" fn(*mut core::ffi::c_void, *mut *mut core::ffi::c_void) -> windows_core::HRESULT,
            pub Properties:
                unsafe extern "system" fn(*mut core::ffi::c_void, *mut *mut core::ffi::c_void) -> windows_core::HRESULT,
        }
        windows_core::imp::define_winrt_interface!(
            IStorageItemProperties2,
            IStorageItemProperties2_Vtbl,
            0x8e86a951_04b9_4bd2_929d_fef3f71621d0
        );
        windows_core::imp::interface_hierarchy!(
            IStorageItemProperties2,
            windows_core::IUnknown,
            windows_core::IInspectable
        );
        impl IStorageItemProperties2 {
            pub fn GetScaledImageAsThumbnailAsyncOverloadDefaultSizeDefaultOptions(
                &self,
                mode: FileProperties::ThumbnailMode,
            ) -> windows_core::Result<windows_future::IAsyncOperation<FileProperties::StorageItemThumbnail>>
            {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self)
                        .GetScaledImageAsThumbnailAsyncOverloadDefaultSizeDefaultOptions)(
                        windows_core::Interface::as_raw(self),
                        mode,
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                }
            }
            pub fn GetScaledImageAsThumbnailAsyncOverloadDefaultOptions(
                &self,
                mode: FileProperties::ThumbnailMode,
                requestedsize: u32,
            ) -> windows_core::Result<windows_future::IAsyncOperation<FileProperties::StorageItemThumbnail>>
            {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).GetScaledImageAsThumbnailAsyncOverloadDefaultOptions)(
                        windows_core::Interface::as_raw(self),
                        mode,
                        requestedsize,
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                }
            }
            pub fn GetScaledImageAsThumbnailAsync(
                &self,
                mode: FileProperties::ThumbnailMode,
                requestedsize: u32,
                options: FileProperties::ThumbnailOptions,
            ) -> windows_core::Result<windows_future::IAsyncOperation<FileProperties::StorageItemThumbnail>>
            {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).GetScaledImageAsThumbnailAsync)(
                        windows_core::Interface::as_raw(self),
                        mode,
                        requestedsize,
                        options,
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                }
            }
        }
        #[repr(C)]
        pub struct IStorageItemProperties2_Vtbl {
            pub base__: windows_core::IInspectable_Vtbl,
            pub GetScaledImageAsThumbnailAsyncOverloadDefaultSizeDefaultOptions:
                unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    FileProperties::ThumbnailMode,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            pub GetScaledImageAsThumbnailAsyncOverloadDefaultOptions:
                unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    FileProperties::ThumbnailMode,
                    u32,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            pub GetScaledImageAsThumbnailAsync: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                FileProperties::ThumbnailMode,
                u32,
                FileProperties::ThumbnailOptions,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
        }
        windows_core::imp::define_winrt_interface!(
            IStorageItemPropertiesWithProvider,
            IStorageItemPropertiesWithProvider_Vtbl,
            0x861bf39b_6368_4dee_b40e_74684a5ce714
        );
        windows_core::imp::interface_hierarchy!(
            IStorageItemPropertiesWithProvider,
            windows_core::IUnknown,
            windows_core::IInspectable
        );
        impl IStorageItemPropertiesWithProvider {
            pub fn Provider(&self) -> windows_core::Result<StorageProvider> {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).Provider)(
                        windows_core::Interface::as_raw(self),
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                }
            }
        }
        #[repr(C)]
        pub struct IStorageItemPropertiesWithProvider_Vtbl {
            pub base__: windows_core::IInspectable_Vtbl,
            pub Provider:
                unsafe extern "system" fn(*mut core::ffi::c_void, *mut *mut core::ffi::c_void) -> windows_core::HRESULT,
        }
        windows_core::imp::define_winrt_interface!(
            IStorageProvider,
            IStorageProvider_Vtbl,
            0xe705eed4_d478_47d6_ba46_1a8ebe114a20
        );
        #[repr(C)]
        pub struct IStorageProvider_Vtbl {
            pub base__: windows_core::IInspectable_Vtbl,
        }
        windows_core::imp::define_winrt_interface!(
            IStorageStreamTransaction,
            IStorageStreamTransaction_Vtbl,
            0xf67cf363_a53d_4d94_ae2c_67232d93acdd
        );
        #[repr(C)]
        pub struct IStorageStreamTransaction_Vtbl {
            pub base__: windows_core::IInspectable_Vtbl,
        }
        #[repr(transparent)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct NameCollisionOption(pub i32);
        impl NameCollisionOption {
            pub const GenerateUniqueName: Self = Self(0);
            pub const ReplaceExisting: Self = Self(1);
            pub const FailIfExists: Self = Self(2);
        }
        impl windows_core::imp::TypeKind for NameCollisionOption {
            type TypeKind = windows_core::imp::CopyType;
        }
        impl windows_core::RuntimeType for NameCollisionOption {
            const SIGNATURE: windows_core::imp::ConstBuffer =
                windows_core::imp::ConstBuffer::from_slice(b"enum(Windows.Storage.NameCollisionOption;i4)");
            const NAME: windows_core::imp::ConstBuffer =
                windows_core::imp::ConstBuffer::from_slice(b"Windows.Storage.NameCollisionOption");
        }
        #[repr(transparent)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct StorageDeleteOption(pub i32);
        impl StorageDeleteOption {
            pub const Default: Self = Self(0);
            pub const PermanentDelete: Self = Self(1);
        }
        impl windows_core::imp::TypeKind for StorageDeleteOption {
            type TypeKind = windows_core::imp::CopyType;
        }
        impl windows_core::RuntimeType for StorageDeleteOption {
            const SIGNATURE: windows_core::imp::ConstBuffer =
                windows_core::imp::ConstBuffer::from_slice(b"enum(Windows.Storage.StorageDeleteOption;i4)");
            const NAME: windows_core::imp::ConstBuffer =
                windows_core::imp::ConstBuffer::from_slice(b"Windows.Storage.StorageDeleteOption");
        }
        #[repr(transparent)]
        #[derive(Clone, Debug, Eq, PartialEq)]
        pub struct StorageFile(windows_core::IUnknown);
        windows_core::imp::interface_hierarchy!(
            StorageFile,
            windows_core::IUnknown,
            windows_core::IInspectable,
            IStorageFile
        );
        windows_core::imp::required_hierarchy!(
            StorageFile,
            Streams::IInputStreamReference,
            Streams::IRandomAccessStreamReference,
            IStorageFile2,
            IStorageFilePropertiesWithAvailability,
            IStorageItem,
            IStorageItem2,
            IStorageItemProperties,
            IStorageItemProperties2,
            IStorageItemPropertiesWithProvider
        );
        impl StorageFile {
            pub fn GetFileFromPathAsync(path: &str) -> windows_core::Result<windows_future::IAsyncOperation<Self>> {
                Self::IStorageFileStatics(|this| unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(this).GetFileFromPathAsync)(
                        windows_core::Interface::as_raw(this),
                        core::mem::transmute_copy(&windows_core::HSTRING::from(path)),
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                })
            }
            pub fn GetFileFromApplicationUriAsync<P0>(
                uri: P0,
            ) -> windows_core::Result<windows_future::IAsyncOperation<Self>>
            where
                P0: windows_core::Param<super::Foundation::Uri>,
            {
                Self::IStorageFileStatics(|this| unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(this).GetFileFromApplicationUriAsync)(
                        windows_core::Interface::as_raw(this),
                        uri.param().abi(),
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                })
            }
            pub fn CreateStreamedFileAsync<P1, P2>(
                displaynamewithextension: &str,
                datarequested: P1,
                thumbnail: P2,
            ) -> windows_core::Result<windows_future::IAsyncOperation<Self>>
            where
                P1: windows_core::Param<StreamedFileDataRequestedHandler>,
                P2: windows_core::Param<Streams::IRandomAccessStreamReference>,
            {
                Self::IStorageFileStatics(|this| unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(this).CreateStreamedFileAsync)(
                        windows_core::Interface::as_raw(this),
                        core::mem::transmute_copy(&windows_core::HSTRING::from(displaynamewithextension)),
                        datarequested.param().abi(),
                        thumbnail.param().abi(),
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                })
            }
            pub fn ReplaceWithStreamedFileAsync<P0, P1, P2>(
                filetoreplace: P0,
                datarequested: P1,
                thumbnail: P2,
            ) -> windows_core::Result<windows_future::IAsyncOperation<Self>>
            where
                P0: windows_core::Param<IStorageFile>,
                P1: windows_core::Param<StreamedFileDataRequestedHandler>,
                P2: windows_core::Param<Streams::IRandomAccessStreamReference>,
            {
                Self::IStorageFileStatics(|this| unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(this).ReplaceWithStreamedFileAsync)(
                        windows_core::Interface::as_raw(this),
                        filetoreplace.param().abi(),
                        datarequested.param().abi(),
                        thumbnail.param().abi(),
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                })
            }
            pub fn CreateStreamedFileFromUriAsync<P1, P2>(
                displaynamewithextension: &str,
                uri: P1,
                thumbnail: P2,
            ) -> windows_core::Result<windows_future::IAsyncOperation<Self>>
            where
                P1: windows_core::Param<super::Foundation::Uri>,
                P2: windows_core::Param<Streams::IRandomAccessStreamReference>,
            {
                Self::IStorageFileStatics(|this| unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(this).CreateStreamedFileFromUriAsync)(
                        windows_core::Interface::as_raw(this),
                        core::mem::transmute_copy(&windows_core::HSTRING::from(displaynamewithextension)),
                        uri.param().abi(),
                        thumbnail.param().abi(),
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                })
            }
            pub fn ReplaceWithStreamedFileFromUriAsync<P0, P1, P2>(
                filetoreplace: P0,
                uri: P1,
                thumbnail: P2,
            ) -> windows_core::Result<windows_future::IAsyncOperation<Self>>
            where
                P0: windows_core::Param<IStorageFile>,
                P1: windows_core::Param<super::Foundation::Uri>,
                P2: windows_core::Param<Streams::IRandomAccessStreamReference>,
            {
                Self::IStorageFileStatics(|this| unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(this).ReplaceWithStreamedFileFromUriAsync)(
                        windows_core::Interface::as_raw(this),
                        filetoreplace.param().abi(),
                        uri.param().abi(),
                        thumbnail.param().abi(),
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                })
            }
            pub fn GetFileFromPathForUserAsync<P0>(
                user: P0,
                path: &str,
            ) -> windows_core::Result<windows_future::IAsyncOperation<Self>>
            where
                P0: windows_core::Param<super::System::User>,
            {
                Self::IStorageFileStatics2(|this| unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(this).GetFileFromPathForUserAsync)(
                        windows_core::Interface::as_raw(this),
                        user.param().abi(),
                        core::mem::transmute_copy(&windows_core::HSTRING::from(path)),
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                })
            }
            fn IStorageFileStatics<R, F: FnOnce(&IStorageFileStatics) -> windows_core::Result<R>>(
                callback: F,
            ) -> windows_core::Result<R> {
                static SHARED: windows_core::imp::FactoryCache<StorageFile, IStorageFileStatics> =
                    windows_core::imp::FactoryCache::new();
                SHARED.call(callback)
            }
            fn IStorageFileStatics2<R, F: FnOnce(&IStorageFileStatics2) -> windows_core::Result<R>>(
                callback: F,
            ) -> windows_core::Result<R> {
                static SHARED: windows_core::imp::FactoryCache<StorageFile, IStorageFileStatics2> =
                    windows_core::imp::FactoryCache::new();
                SHARED.call(callback)
            }
        }
        impl windows_core::RuntimeType for StorageFile {
            const SIGNATURE: windows_core::imp::ConstBuffer =
                windows_core::imp::ConstBuffer::for_class::<Self, IStorageFile>();
        }
        unsafe impl windows_core::Interface for StorageFile {
            type Vtable = <IStorageFile as windows_core::Interface>::Vtable;
            const IID: windows_core::GUID = <IStorageFile as windows_core::Interface>::IID;
            const INSPECTABLE: bool = true;
        }
        impl core::ops::Deref for StorageFile {
            type Target = IStorageFile;
            fn deref(&self) -> &Self::Target {
                unsafe { core::mem::transmute(self) }
            }
        }
        impl windows_core::RuntimeName for StorageFile {
            const NAME: &'static str = "Windows.Storage.StorageFile";
        }
        #[repr(transparent)]
        #[derive(Clone, Debug, Eq, PartialEq)]
        pub struct StorageFolder(windows_core::IUnknown);
        windows_core::imp::interface_hierarchy!(
            StorageFolder,
            windows_core::IUnknown,
            windows_core::IInspectable,
            IStorageFolder
        );
        impl windows_core::RuntimeType for StorageFolder {
            const SIGNATURE: windows_core::imp::ConstBuffer =
                windows_core::imp::ConstBuffer::for_class::<Self, IStorageFolder>();
        }
        unsafe impl windows_core::Interface for StorageFolder {
            type Vtable = <IStorageFolder as windows_core::Interface>::Vtable;
            const IID: windows_core::GUID = <IStorageFolder as windows_core::Interface>::IID;
            const INSPECTABLE: bool = true;
        }
        impl core::ops::Deref for StorageFolder {
            type Target = IStorageFolder;
            fn deref(&self) -> &Self::Target {
                unsafe { core::mem::transmute(self) }
            }
        }
        impl windows_core::RuntimeName for StorageFolder {
            const NAME: &'static str = "Windows.Storage.StorageFolder";
        }
        #[repr(transparent)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct StorageItemTypes(pub u32);
        impl StorageItemTypes {
            pub const None: Self = Self(0);
            pub const File: Self = Self(1);
            pub const Folder: Self = Self(2);
        }
        impl windows_core::imp::TypeKind for StorageItemTypes {
            type TypeKind = windows_core::imp::CopyType;
        }
        impl windows_core::RuntimeType for StorageItemTypes {
            const SIGNATURE: windows_core::imp::ConstBuffer =
                windows_core::imp::ConstBuffer::from_slice(b"enum(Windows.Storage.StorageItemTypes;u4)");
            const NAME: windows_core::imp::ConstBuffer =
                windows_core::imp::ConstBuffer::from_slice(b"Windows.Storage.StorageItemTypes");
        }
        impl StorageItemTypes {
            pub const fn contains(&self, other: Self) -> bool {
                self.0 & other.0 == other.0
            }
        }
        impl core::ops::BitOr for StorageItemTypes {
            type Output = Self;
            fn bitor(self, other: Self) -> Self {
                Self(self.0 | other.0)
            }
        }
        impl core::ops::BitAnd for StorageItemTypes {
            type Output = Self;
            fn bitand(self, other: Self) -> Self {
                Self(self.0 & other.0)
            }
        }
        impl core::ops::BitOrAssign for StorageItemTypes {
            fn bitor_assign(&mut self, other: Self) {
                self.0.bitor_assign(other.0);
            }
        }
        impl core::ops::BitAndAssign for StorageItemTypes {
            fn bitand_assign(&mut self, other: Self) {
                self.0.bitand_assign(other.0);
            }
        }
        impl core::ops::Not for StorageItemTypes {
            type Output = Self;
            fn not(self) -> Self {
                Self(self.0.not())
            }
        }
        #[repr(transparent)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct StorageOpenOptions(pub u32);
        impl StorageOpenOptions {
            pub const None: Self = Self(0);
            pub const AllowOnlyReaders: Self = Self(1);
            pub const AllowReadersAndWriters: Self = Self(2);
        }
        impl windows_core::imp::TypeKind for StorageOpenOptions {
            type TypeKind = windows_core::imp::CopyType;
        }
        impl windows_core::RuntimeType for StorageOpenOptions {
            const SIGNATURE: windows_core::imp::ConstBuffer =
                windows_core::imp::ConstBuffer::from_slice(b"enum(Windows.Storage.StorageOpenOptions;u4)");
            const NAME: windows_core::imp::ConstBuffer =
                windows_core::imp::ConstBuffer::from_slice(b"Windows.Storage.StorageOpenOptions");
        }
        impl StorageOpenOptions {
            pub const fn contains(&self, other: Self) -> bool {
                self.0 & other.0 == other.0
            }
        }
        impl core::ops::BitOr for StorageOpenOptions {
            type Output = Self;
            fn bitor(self, other: Self) -> Self {
                Self(self.0 | other.0)
            }
        }
        impl core::ops::BitAnd for StorageOpenOptions {
            type Output = Self;
            fn bitand(self, other: Self) -> Self {
                Self(self.0 & other.0)
            }
        }
        impl core::ops::BitOrAssign for StorageOpenOptions {
            fn bitor_assign(&mut self, other: Self) {
                self.0.bitor_assign(other.0);
            }
        }
        impl core::ops::BitAndAssign for StorageOpenOptions {
            fn bitand_assign(&mut self, other: Self) {
                self.0.bitand_assign(other.0);
            }
        }
        impl core::ops::Not for StorageOpenOptions {
            type Output = Self;
            fn not(self) -> Self {
                Self(self.0.not())
            }
        }
        #[repr(transparent)]
        #[derive(Clone, Debug, Eq, PartialEq)]
        pub struct StorageProvider(windows_core::IUnknown);
        windows_core::imp::interface_hierarchy!(StorageProvider, windows_core::IUnknown, windows_core::IInspectable);
        impl windows_core::RuntimeType for StorageProvider {
            const SIGNATURE: windows_core::imp::ConstBuffer =
                windows_core::imp::ConstBuffer::for_class::<Self, IStorageProvider>();
        }
        unsafe impl windows_core::Interface for StorageProvider {
            type Vtable = <IStorageProvider as windows_core::Interface>::Vtable;
            const IID: windows_core::GUID = <IStorageProvider as windows_core::Interface>::IID;
            const INSPECTABLE: bool = true;
        }
        impl core::ops::Deref for StorageProvider {
            type Target = IStorageProvider;
            fn deref(&self) -> &Self::Target {
                unsafe { core::mem::transmute(self) }
            }
        }
        impl windows_core::RuntimeName for StorageProvider {
            const NAME: &'static str = "Windows.Storage.StorageProvider";
        }
        #[repr(transparent)]
        #[derive(Clone, Debug, Eq, PartialEq)]
        pub struct StorageStreamTransaction(windows_core::IUnknown);
        windows_core::imp::interface_hierarchy!(
            StorageStreamTransaction,
            windows_core::IUnknown,
            windows_core::IInspectable
        );
        impl windows_core::RuntimeType for StorageStreamTransaction {
            const SIGNATURE: windows_core::imp::ConstBuffer =
                windows_core::imp::ConstBuffer::for_class::<Self, IStorageStreamTransaction>();
        }
        unsafe impl windows_core::Interface for StorageStreamTransaction {
            type Vtable = <IStorageStreamTransaction as windows_core::Interface>::Vtable;
            const IID: windows_core::GUID = <IStorageStreamTransaction as windows_core::Interface>::IID;
            const INSPECTABLE: bool = true;
        }
        impl core::ops::Deref for StorageStreamTransaction {
            type Target = IStorageStreamTransaction;
            fn deref(&self) -> &Self::Target {
                unsafe { core::mem::transmute(self) }
            }
        }
        impl windows_core::RuntimeName for StorageStreamTransaction {
            const NAME: &'static str = "Windows.Storage.StorageStreamTransaction";
        }
        #[repr(transparent)]
        #[derive(Clone, Debug, Eq, PartialEq)]
        pub struct StreamedFileDataRequest(windows_core::IUnknown);
        windows_core::imp::interface_hierarchy!(
            StreamedFileDataRequest,
            windows_core::IUnknown,
            windows_core::IInspectable,
            Streams::IOutputStream
        );
        impl windows_core::RuntimeType for StreamedFileDataRequest {
            const SIGNATURE: windows_core::imp::ConstBuffer =
                windows_core::imp::ConstBuffer::for_class::<Self, Streams::IOutputStream>();
        }
        unsafe impl windows_core::Interface for StreamedFileDataRequest {
            type Vtable = <Streams::IOutputStream as windows_core::Interface>::Vtable;
            const IID: windows_core::GUID = <Streams::IOutputStream as windows_core::Interface>::IID;
            const INSPECTABLE: bool = true;
        }
        impl core::ops::Deref for StreamedFileDataRequest {
            type Target = Streams::IOutputStream;
            fn deref(&self) -> &Self::Target {
                unsafe { core::mem::transmute(self) }
            }
        }
        impl windows_core::RuntimeName for StreamedFileDataRequest {
            const NAME: &'static str = "Windows.Storage.StreamedFileDataRequest";
        }
        windows_core::imp::define_interface!(
            StreamedFileDataRequestedHandler,
            StreamedFileDataRequestedHandler_Vtbl,
            0xfef6a824_2fe1_4d07_a35b_b77c50b5f4cc
        );
        impl windows_core::RuntimeType for StreamedFileDataRequestedHandler {
            const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_interface::<Self>();
        }
        impl StreamedFileDataRequestedHandler {
            pub fn new<F: Fn(windows_core::Ref<StreamedFileDataRequest>) + Send + Sync + 'static>(invoke: F) -> Self {
                let com = windows_core::imp::DelegateBox::<Self, F>::new(
                    &StreamedFileDataRequestedHandlerBox::<F>::VTABLE,
                    invoke,
                );
                unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
            }
        }
        #[repr(C)]
        pub struct StreamedFileDataRequestedHandler_Vtbl {
            base__: windows_core::IUnknown_Vtbl,
            Invoke: unsafe extern "system" fn(
                this: *mut core::ffi::c_void,
                stream: *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
        }
        struct StreamedFileDataRequestedHandlerBox<F: Fn(windows_core::Ref<StreamedFileDataRequest>) + Send + Sync + 'static>(
            core::marker::PhantomData<(fn() -> F,)>,
        );
        impl<F: Fn(windows_core::Ref<StreamedFileDataRequest>) + Send + Sync + 'static> StreamedFileDataRequestedHandlerBox<F> {
            const VTABLE: StreamedFileDataRequestedHandler_Vtbl = StreamedFileDataRequestedHandler_Vtbl {
                base__: windows_core::IUnknown_Vtbl {
                    QueryInterface:
                        windows_core::imp::DelegateBox::<StreamedFileDataRequestedHandler, F>::QueryInterface,
                    AddRef: windows_core::imp::DelegateBox::<StreamedFileDataRequestedHandler, F>::AddRef,
                    Release: windows_core::imp::DelegateBox::<StreamedFileDataRequestedHandler, F>::Release,
                },
                Invoke: Self::Invoke,
            };
            unsafe extern "system" fn Invoke(
                this: *mut core::ffi::c_void,
                stream: *mut core::ffi::c_void,
            ) -> windows_core::HRESULT {
                unsafe {
                    let this = &*(this as *mut *mut core::ffi::c_void
                        as *mut windows_core::imp::DelegateBox<StreamedFileDataRequestedHandler, F>);
                    (this.invoke)(core::mem::transmute_copy(&stream));
                    windows_core::HRESULT(0)
                }
            }
        }
        pub mod FileProperties {
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct BasicProperties(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                BasicProperties,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            impl windows_core::RuntimeType for BasicProperties {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, IBasicProperties>();
            }
            unsafe impl windows_core::Interface for BasicProperties {
                type Vtable = <IBasicProperties as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID = <IBasicProperties as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for BasicProperties {
                type Target = IBasicProperties;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for BasicProperties {
                const NAME: &'static str = "Windows.Storage.FileProperties.BasicProperties";
            }
            windows_core::imp::define_winrt_interface!(
                IBasicProperties,
                IBasicProperties_Vtbl,
                0xd05d55db_785e_4a66_be02_9beec58aea81
            );
            #[repr(C)]
            pub struct IBasicProperties_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
            }
            windows_core::imp::define_winrt_interface!(
                IMusicProperties,
                IMusicProperties_Vtbl,
                0xbc8aab62_66ec_419a_bc5d_ca65a4cb46da
            );
            #[repr(C)]
            pub struct IMusicProperties_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
            }
            windows_core::imp::define_winrt_interface!(
                IStorageItemContentProperties,
                IStorageItemContentProperties_Vtbl,
                0x05294bad_bc38_48bf_85d7_770e0e2ae0ba
            );
            #[repr(C)]
            pub struct IStorageItemContentProperties_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
            }
            windows_core::imp::define_winrt_interface!(
                IVideoProperties,
                IVideoProperties_Vtbl,
                0x719ae507_68de_4db8_97de_49998c059f2f
            );
            #[repr(C)]
            pub struct IVideoProperties_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
            }
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct MusicProperties(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                MusicProperties,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            impl windows_core::RuntimeType for MusicProperties {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, IMusicProperties>();
            }
            unsafe impl windows_core::Interface for MusicProperties {
                type Vtable = <IMusicProperties as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID = <IMusicProperties as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for MusicProperties {
                type Target = IMusicProperties;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for MusicProperties {
                const NAME: &'static str = "Windows.Storage.FileProperties.MusicProperties";
            }
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct StorageItemContentProperties(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                StorageItemContentProperties,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            impl windows_core::RuntimeType for StorageItemContentProperties {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, IStorageItemContentProperties>();
            }
            unsafe impl windows_core::Interface for StorageItemContentProperties {
                type Vtable = <IStorageItemContentProperties as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID = <IStorageItemContentProperties as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for StorageItemContentProperties {
                type Target = IStorageItemContentProperties;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for StorageItemContentProperties {
                const NAME: &'static str = "Windows.Storage.FileProperties.StorageItemContentProperties";
            }
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct StorageItemThumbnail(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                StorageItemThumbnail,
                windows_core::IUnknown,
                windows_core::IInspectable,
                super::Streams::IRandomAccessStreamWithContentType
            );
            impl windows_core::RuntimeType for StorageItemThumbnail {
                const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<
                    Self,
                    super::Streams::IRandomAccessStreamWithContentType,
                >();
            }
            unsafe impl windows_core::Interface for StorageItemThumbnail {
                type Vtable = <super::Streams::IRandomAccessStreamWithContentType as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID =
                    <super::Streams::IRandomAccessStreamWithContentType as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for StorageItemThumbnail {
                type Target = super::Streams::IRandomAccessStreamWithContentType;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for StorageItemThumbnail {
                const NAME: &'static str = "Windows.Storage.FileProperties.StorageItemThumbnail";
            }
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct ThumbnailMode(pub i32);
            impl ThumbnailMode {
                pub const PicturesView: Self = Self(0);
                pub const VideosView: Self = Self(1);
                pub const MusicView: Self = Self(2);
                pub const DocumentsView: Self = Self(3);
                pub const ListView: Self = Self(4);
                pub const SingleItem: Self = Self(5);
            }
            impl windows_core::imp::TypeKind for ThumbnailMode {
                type TypeKind = windows_core::imp::CopyType;
            }
            impl windows_core::RuntimeType for ThumbnailMode {
                const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
                    b"enum(Windows.Storage.FileProperties.ThumbnailMode;i4)",
                );
                const NAME: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::from_slice(b"Windows.Storage.FileProperties.ThumbnailMode");
            }
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct ThumbnailOptions(pub u32);
            impl ThumbnailOptions {
                pub const None: Self = Self(0);
                pub const ReturnOnlyIfCached: Self = Self(1);
                pub const ResizeThumbnail: Self = Self(2);
                pub const UseCurrentScale: Self = Self(4);
            }
            impl windows_core::imp::TypeKind for ThumbnailOptions {
                type TypeKind = windows_core::imp::CopyType;
            }
            impl windows_core::RuntimeType for ThumbnailOptions {
                const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
                    b"enum(Windows.Storage.FileProperties.ThumbnailOptions;u4)",
                );
                const NAME: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::from_slice(b"Windows.Storage.FileProperties.ThumbnailOptions");
            }
            impl ThumbnailOptions {
                pub const fn contains(&self, other: Self) -> bool {
                    self.0 & other.0 == other.0
                }
            }
            impl core::ops::BitOr for ThumbnailOptions {
                type Output = Self;
                fn bitor(self, other: Self) -> Self {
                    Self(self.0 | other.0)
                }
            }
            impl core::ops::BitAnd for ThumbnailOptions {
                type Output = Self;
                fn bitand(self, other: Self) -> Self {
                    Self(self.0 & other.0)
                }
            }
            impl core::ops::BitOrAssign for ThumbnailOptions {
                fn bitor_assign(&mut self, other: Self) {
                    self.0.bitor_assign(other.0);
                }
            }
            impl core::ops::BitAndAssign for ThumbnailOptions {
                fn bitand_assign(&mut self, other: Self) {
                    self.0.bitand_assign(other.0);
                }
            }
            impl core::ops::Not for ThumbnailOptions {
                type Output = Self;
                fn not(self) -> Self {
                    Self(self.0.not())
                }
            }
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct VideoProperties(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                VideoProperties,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            impl windows_core::RuntimeType for VideoProperties {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, IVideoProperties>();
            }
            unsafe impl windows_core::Interface for VideoProperties {
                type Vtable = <IVideoProperties as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID = <IVideoProperties as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for VideoProperties {
                type Target = IVideoProperties;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for VideoProperties {
                const NAME: &'static str = "Windows.Storage.FileProperties.VideoProperties";
            }
        }
        pub mod Streams {
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct Buffer(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                Buffer,
                windows_core::IUnknown,
                windows_core::IInspectable,
                IBuffer
            );
            impl windows_core::RuntimeType for Buffer {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, IBuffer>();
            }
            unsafe impl windows_core::Interface for Buffer {
                type Vtable = <IBuffer as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID = <IBuffer as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for Buffer {
                type Target = IBuffer;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for Buffer {
                const NAME: &'static str = "Windows.Storage.Streams.Buffer";
            }
            unsafe impl Send for Buffer {}
            unsafe impl Sync for Buffer {}
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct ByteOrder(pub i32);
            impl ByteOrder {
                pub const LittleEndian: Self = Self(0);
                pub const BigEndian: Self = Self(1);
            }
            impl windows_core::imp::TypeKind for ByteOrder {
                type TypeKind = windows_core::imp::CopyType;
            }
            impl windows_core::RuntimeType for ByteOrder {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::from_slice(b"enum(Windows.Storage.Streams.ByteOrder;i4)");
                const NAME: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::from_slice(b"Windows.Storage.Streams.ByteOrder");
            }
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct DataReader(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                DataReader,
                windows_core::IUnknown,
                windows_core::IInspectable,
                IDataReader
            );
            windows_core::imp::required_hierarchy!(DataReader, super::super::Foundation::IClosable);
            impl DataReader {
                pub fn CreateDataReader<P0>(inputstream: P0) -> windows_core::Result<Self>
                where
                    P0: windows_core::Param<IInputStream>,
                {
                    Self::IDataReaderFactory(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).CreateDataReader)(
                            windows_core::Interface::as_raw(this),
                            inputstream.param().abi(),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                pub fn FromBuffer<P0>(buffer: P0) -> windows_core::Result<Self>
                where
                    P0: windows_core::Param<IBuffer>,
                {
                    Self::IDataReaderStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).FromBuffer)(
                            windows_core::Interface::as_raw(this),
                            buffer.param().abi(),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                fn IDataReaderFactory<R, F: FnOnce(&IDataReaderFactory) -> windows_core::Result<R>>(
                    callback: F,
                ) -> windows_core::Result<R> {
                    static SHARED: windows_core::imp::FactoryCache<DataReader, IDataReaderFactory> =
                        windows_core::imp::FactoryCache::new();
                    SHARED.call(callback)
                }
                fn IDataReaderStatics<R, F: FnOnce(&IDataReaderStatics) -> windows_core::Result<R>>(
                    callback: F,
                ) -> windows_core::Result<R> {
                    static SHARED: windows_core::imp::FactoryCache<DataReader, IDataReaderStatics> =
                        windows_core::imp::FactoryCache::new();
                    SHARED.call(callback)
                }
            }
            impl windows_core::RuntimeType for DataReader {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, IDataReader>();
            }
            unsafe impl windows_core::Interface for DataReader {
                type Vtable = <IDataReader as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID = <IDataReader as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for DataReader {
                type Target = IDataReader;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for DataReader {
                const NAME: &'static str = "Windows.Storage.Streams.DataReader";
            }
            unsafe impl Send for DataReader {}
            unsafe impl Sync for DataReader {}
            pub type DataReaderLoadOperation = windows_future::IAsyncOperation<u32>;
            windows_core::imp::define_winrt_interface!(IBuffer, IBuffer_Vtbl, 0x905a0fe0_bc53_11df_8c49_001e4fc686da);
            windows_core::imp::interface_hierarchy!(IBuffer, windows_core::IUnknown, windows_core::IInspectable);
            #[repr(C)]
            pub struct IBuffer_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
            }
            windows_core::imp::define_winrt_interface!(
                IDataReader,
                IDataReader_Vtbl,
                0xe2b50029_b4c1_4314_a4b8_fb813a2f275e
            );
            windows_core::imp::interface_hierarchy!(IDataReader, windows_core::IUnknown, windows_core::IInspectable);
            impl IDataReader {
                pub fn UnconsumedBufferLength(&self) -> windows_core::Result<u32> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).UnconsumedBufferLength)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn UnicodeEncoding(&self) -> windows_core::Result<UnicodeEncoding> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).UnicodeEncoding)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn SetUnicodeEncoding(&self, value: UnicodeEncoding) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetUnicodeEncoding)(
                            windows_core::Interface::as_raw(self),
                            value,
                        )
                        .ok()
                    }
                }
                pub fn ByteOrder(&self) -> windows_core::Result<ByteOrder> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).ByteOrder)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn SetByteOrder(&self, value: ByteOrder) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetByteOrder)(
                            windows_core::Interface::as_raw(self),
                            value,
                        )
                        .ok()
                    }
                }
                pub fn InputStreamOptions(&self) -> windows_core::Result<InputStreamOptions> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).InputStreamOptions)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn SetInputStreamOptions(&self, value: InputStreamOptions) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetInputStreamOptions)(
                            windows_core::Interface::as_raw(self),
                            value,
                        )
                        .ok()
                    }
                }
                pub fn ReadByte(&self) -> windows_core::Result<u8> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).ReadByte)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn ReadBytes(&self, value: &mut [u8]) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).ReadBytes)(
                            windows_core::Interface::as_raw(self),
                            value.len().try_into().unwrap(),
                            value.as_mut_ptr(),
                        )
                        .ok()
                    }
                }
                pub fn ReadBuffer(&self, length: u32) -> windows_core::Result<IBuffer> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).ReadBuffer)(
                            windows_core::Interface::as_raw(self),
                            length,
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
                pub fn ReadBoolean(&self) -> windows_core::Result<bool> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).ReadBoolean)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn ReadGuid(&self) -> windows_core::Result<windows_core::GUID> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).ReadGuid)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn ReadInt16(&self) -> windows_core::Result<i16> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).ReadInt16)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn ReadInt32(&self) -> windows_core::Result<i32> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).ReadInt32)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn ReadInt64(&self) -> windows_core::Result<i64> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).ReadInt64)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn ReadUInt16(&self) -> windows_core::Result<u16> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).ReadUInt16)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn ReadUInt32(&self) -> windows_core::Result<u32> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).ReadUInt32)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn ReadUInt64(&self) -> windows_core::Result<u64> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).ReadUInt64)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn ReadSingle(&self) -> windows_core::Result<f32> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).ReadSingle)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn ReadDouble(&self) -> windows_core::Result<f64> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).ReadDouble)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn ReadString(&self, codeunitcount: u32) -> windows_core::Result<String> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).ReadString)(
                            windows_core::Interface::as_raw(self),
                            codeunitcount,
                            &mut result__,
                        )
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                    }
                }
                pub fn ReadDateTime(&self) -> windows_core::Result<windows_time::DateTime> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).ReadDateTime)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn ReadTimeSpan(&self) -> windows_core::Result<windows_time::TimeSpan> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).ReadTimeSpan)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn LoadAsync(&self, count: u32) -> windows_core::Result<DataReaderLoadOperation> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).LoadAsync)(
                            windows_core::Interface::as_raw(self),
                            count,
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
                pub fn DetachBuffer(&self) -> windows_core::Result<IBuffer> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).DetachBuffer)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
                pub fn DetachStream(&self) -> windows_core::Result<IInputStream> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).DetachStream)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
            }
            #[repr(C)]
            pub struct IDataReader_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub UnconsumedBufferLength:
                    unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
                pub UnicodeEncoding:
                    unsafe extern "system" fn(*mut core::ffi::c_void, *mut UnicodeEncoding) -> windows_core::HRESULT,
                pub SetUnicodeEncoding:
                    unsafe extern "system" fn(*mut core::ffi::c_void, UnicodeEncoding) -> windows_core::HRESULT,
                pub ByteOrder:
                    unsafe extern "system" fn(*mut core::ffi::c_void, *mut ByteOrder) -> windows_core::HRESULT,
                pub SetByteOrder: unsafe extern "system" fn(*mut core::ffi::c_void, ByteOrder) -> windows_core::HRESULT,
                pub InputStreamOptions:
                    unsafe extern "system" fn(*mut core::ffi::c_void, *mut InputStreamOptions) -> windows_core::HRESULT,
                pub SetInputStreamOptions:
                    unsafe extern "system" fn(*mut core::ffi::c_void, InputStreamOptions) -> windows_core::HRESULT,
                pub ReadByte: unsafe extern "system" fn(*mut core::ffi::c_void, *mut u8) -> windows_core::HRESULT,
                pub ReadBytes: unsafe extern "system" fn(*mut core::ffi::c_void, u32, *mut u8) -> windows_core::HRESULT,
                pub ReadBuffer: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    u32,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub ReadBoolean: unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
                pub ReadGuid:
                    unsafe extern "system" fn(*mut core::ffi::c_void, *mut windows_core::GUID) -> windows_core::HRESULT,
                pub ReadInt16: unsafe extern "system" fn(*mut core::ffi::c_void, *mut i16) -> windows_core::HRESULT,
                pub ReadInt32: unsafe extern "system" fn(*mut core::ffi::c_void, *mut i32) -> windows_core::HRESULT,
                pub ReadInt64: unsafe extern "system" fn(*mut core::ffi::c_void, *mut i64) -> windows_core::HRESULT,
                pub ReadUInt16: unsafe extern "system" fn(*mut core::ffi::c_void, *mut u16) -> windows_core::HRESULT,
                pub ReadUInt32: unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
                pub ReadUInt64: unsafe extern "system" fn(*mut core::ffi::c_void, *mut u64) -> windows_core::HRESULT,
                pub ReadSingle: unsafe extern "system" fn(*mut core::ffi::c_void, *mut f32) -> windows_core::HRESULT,
                pub ReadDouble: unsafe extern "system" fn(*mut core::ffi::c_void, *mut f64) -> windows_core::HRESULT,
                pub ReadString: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    u32,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub ReadDateTime: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut windows_time::DateTime,
                ) -> windows_core::HRESULT,
                pub ReadTimeSpan: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut windows_time::TimeSpan,
                ) -> windows_core::HRESULT,
                pub LoadAsync: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    u32,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub DetachBuffer: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub DetachStream: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IDataReaderFactory,
                IDataReaderFactory_Vtbl,
                0xd7527847_57da_4e15_914c_06806699a098
            );
            #[repr(C)]
            pub struct IDataReaderFactory_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub CreateDataReader: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IDataReaderStatics,
                IDataReaderStatics_Vtbl,
                0x11fcbfc8_f93a_471b_b121_f379e349313c
            );
            #[repr(C)]
            pub struct IDataReaderStatics_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub FromBuffer: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IInputStream,
                IInputStream_Vtbl,
                0x905a0fe2_bc53_11df_8c49_001e4fc686da
            );
            windows_core::imp::interface_hierarchy!(IInputStream, windows_core::IUnknown, windows_core::IInspectable);
            impl IInputStream {
                pub fn ReadAsync<P0>(
                    &self,
                    buffer: P0,
                    count: u32,
                    options: InputStreamOptions,
                ) -> windows_core::Result<windows_future::IAsyncOperationWithProgress<IBuffer, u32>>
                where
                    P0: windows_core::Param<IBuffer>,
                {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).ReadAsync)(
                            windows_core::Interface::as_raw(self),
                            buffer.param().abi(),
                            count,
                            options,
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
            }
            #[repr(C)]
            pub struct IInputStream_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub ReadAsync: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    u32,
                    InputStreamOptions,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IInputStreamReference,
                IInputStreamReference_Vtbl,
                0x43929d18_5ec9_4b5a_919c_4205b0c804b6
            );
            windows_core::imp::interface_hierarchy!(
                IInputStreamReference,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            impl IInputStreamReference {
                pub fn OpenSequentialReadAsync(
                    &self,
                ) -> windows_core::Result<windows_future::IAsyncOperation<IInputStream>> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).OpenSequentialReadAsync)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
            }
            #[repr(C)]
            pub struct IInputStreamReference_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub OpenSequentialReadAsync: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IOutputStream,
                IOutputStream_Vtbl,
                0x905a0fe6_bc53_11df_8c49_001e4fc686da
            );
            windows_core::imp::interface_hierarchy!(IOutputStream, windows_core::IUnknown, windows_core::IInspectable);
            impl IOutputStream {
                pub fn WriteAsync<P0>(
                    &self,
                    buffer: P0,
                ) -> windows_core::Result<windows_future::IAsyncOperationWithProgress<u32, u32>>
                where
                    P0: windows_core::Param<IBuffer>,
                {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).WriteAsync)(
                            windows_core::Interface::as_raw(self),
                            buffer.param().abi(),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
                pub fn FlushAsync(&self) -> windows_core::Result<windows_future::IAsyncOperation<bool>> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).FlushAsync)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
            }
            #[repr(C)]
            pub struct IOutputStream_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub WriteAsync: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub FlushAsync: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IRandomAccessStream,
                IRandomAccessStream_Vtbl,
                0x905a0fe1_bc53_11df_8c49_001e4fc686da
            );
            windows_core::imp::interface_hierarchy!(
                IRandomAccessStream,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            windows_core::imp::required_hierarchy!(
                IRandomAccessStream,
                super::super::Foundation::IClosable,
                IInputStream,
                IOutputStream
            );
            impl IRandomAccessStream {
                pub fn Size(&self) -> windows_core::Result<u64> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).Size)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn SetSize(&self, value: u64) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetSize)(windows_core::Interface::as_raw(self), value)
                            .ok()
                    }
                }
                pub fn GetInputStreamAt(&self, position: u64) -> windows_core::Result<IInputStream> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).GetInputStreamAt)(
                            windows_core::Interface::as_raw(self),
                            position,
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
                pub fn GetOutputStreamAt(&self, position: u64) -> windows_core::Result<IOutputStream> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).GetOutputStreamAt)(
                            windows_core::Interface::as_raw(self),
                            position,
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
                pub fn Position(&self) -> windows_core::Result<u64> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).Position)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn Seek(&self, position: u64) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).Seek)(windows_core::Interface::as_raw(self), position)
                            .ok()
                    }
                }
                pub fn CloneStream(&self) -> windows_core::Result<Self> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).CloneStream)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
                pub fn CanRead(&self) -> windows_core::Result<bool> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).CanRead)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn CanWrite(&self) -> windows_core::Result<bool> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).CanWrite)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
            }
            #[repr(C)]
            pub struct IRandomAccessStream_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub Size: unsafe extern "system" fn(*mut core::ffi::c_void, *mut u64) -> windows_core::HRESULT,
                pub SetSize: unsafe extern "system" fn(*mut core::ffi::c_void, u64) -> windows_core::HRESULT,
                pub GetInputStreamAt: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    u64,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub GetOutputStreamAt: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    u64,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub Position: unsafe extern "system" fn(*mut core::ffi::c_void, *mut u64) -> windows_core::HRESULT,
                pub Seek: unsafe extern "system" fn(*mut core::ffi::c_void, u64) -> windows_core::HRESULT,
                pub CloneStream: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub CanRead: unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
                pub CanWrite: unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IRandomAccessStreamReference,
                IRandomAccessStreamReference_Vtbl,
                0x33ee3134_1dd6_4e3a_8067_d1c162e8642b
            );
            windows_core::imp::interface_hierarchy!(
                IRandomAccessStreamReference,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            impl IRandomAccessStreamReference {
                pub fn OpenReadAsync(
                    &self,
                ) -> windows_core::Result<windows_future::IAsyncOperation<IRandomAccessStreamWithContentType>>
                {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).OpenReadAsync)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
            }
            #[repr(C)]
            pub struct IRandomAccessStreamReference_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub OpenReadAsync: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IRandomAccessStreamWithContentType,
                IRandomAccessStreamWithContentType_Vtbl,
                0xcc254827_4b3d_438f_9232_10c76bc7e038
            );
            windows_core::imp::interface_hierarchy!(
                IRandomAccessStreamWithContentType,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            #[repr(C)]
            pub struct IRandomAccessStreamWithContentType_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
            }
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct InMemoryRandomAccessStream(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                InMemoryRandomAccessStream,
                windows_core::IUnknown,
                windows_core::IInspectable,
                IRandomAccessStream
            );
            windows_core::imp::required_hierarchy!(
                InMemoryRandomAccessStream,
                super::super::Foundation::IClosable,
                IInputStream,
                IOutputStream
            );
            impl InMemoryRandomAccessStream {
                pub fn new() -> windows_core::Result<Self> {
                    Self::IActivationFactory(|f| f.ActivateInstance::<Self>())
                }
                fn IActivationFactory<R, F: FnOnce(&windows_core::imp::IGenericFactory) -> windows_core::Result<R>>(
                    callback: F,
                ) -> windows_core::Result<R> {
                    static SHARED: windows_core::imp::FactoryCache<
                        InMemoryRandomAccessStream,
                        windows_core::imp::IGenericFactory,
                    > = windows_core::imp::FactoryCache::new();
                    SHARED.call(callback)
                }
            }
            impl windows_core::RuntimeType for InMemoryRandomAccessStream {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, IRandomAccessStream>();
            }
            unsafe impl windows_core::Interface for InMemoryRandomAccessStream {
                type Vtable = <IRandomAccessStream as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID = <IRandomAccessStream as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for InMemoryRandomAccessStream {
                type Target = IRandomAccessStream;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for InMemoryRandomAccessStream {
                const NAME: &'static str = "Windows.Storage.Streams.InMemoryRandomAccessStream";
            }
            unsafe impl Send for InMemoryRandomAccessStream {}
            unsafe impl Sync for InMemoryRandomAccessStream {}
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct InputStreamOptions(pub u32);
            impl InputStreamOptions {
                pub const None: Self = Self(0);
                pub const Partial: Self = Self(1);
                pub const ReadAhead: Self = Self(2);
            }
            impl windows_core::imp::TypeKind for InputStreamOptions {
                type TypeKind = windows_core::imp::CopyType;
            }
            impl windows_core::RuntimeType for InputStreamOptions {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::from_slice(b"enum(Windows.Storage.Streams.InputStreamOptions;u4)");
                const NAME: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::from_slice(b"Windows.Storage.Streams.InputStreamOptions");
            }
            impl InputStreamOptions {
                pub const fn contains(&self, other: Self) -> bool {
                    self.0 & other.0 == other.0
                }
            }
            impl core::ops::BitOr for InputStreamOptions {
                type Output = Self;
                fn bitor(self, other: Self) -> Self {
                    Self(self.0 | other.0)
                }
            }
            impl core::ops::BitAnd for InputStreamOptions {
                type Output = Self;
                fn bitand(self, other: Self) -> Self {
                    Self(self.0 & other.0)
                }
            }
            impl core::ops::BitOrAssign for InputStreamOptions {
                fn bitor_assign(&mut self, other: Self) {
                    self.0.bitor_assign(other.0);
                }
            }
            impl core::ops::BitAndAssign for InputStreamOptions {
                fn bitand_assign(&mut self, other: Self) {
                    self.0.bitand_assign(other.0);
                }
            }
            impl core::ops::Not for InputStreamOptions {
                type Output = Self;
                fn not(self) -> Self {
                    Self(self.0.not())
                }
            }
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct UnicodeEncoding(pub i32);
            impl UnicodeEncoding {
                pub const Utf8: Self = Self(0);
                pub const Utf16LE: Self = Self(1);
                pub const Utf16BE: Self = Self(2);
            }
            impl windows_core::imp::TypeKind for UnicodeEncoding {
                type TypeKind = windows_core::imp::CopyType;
            }
            impl windows_core::RuntimeType for UnicodeEncoding {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::from_slice(b"enum(Windows.Storage.Streams.UnicodeEncoding;i4)");
                const NAME: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::from_slice(b"Windows.Storage.Streams.UnicodeEncoding");
            }
        }
    }
    pub mod System {
        #[repr(transparent)]
        #[derive(Clone, Debug, Eq, PartialEq)]
        pub struct DispatcherQueue(windows_core::IUnknown);
        windows_core::imp::interface_hierarchy!(DispatcherQueue, windows_core::IUnknown, windows_core::IInspectable);
        impl windows_core::RuntimeType for DispatcherQueue {
            const SIGNATURE: windows_core::imp::ConstBuffer =
                windows_core::imp::ConstBuffer::for_class::<Self, IDispatcherQueue>();
        }
        unsafe impl windows_core::Interface for DispatcherQueue {
            type Vtable = <IDispatcherQueue as windows_core::Interface>::Vtable;
            const IID: windows_core::GUID = <IDispatcherQueue as windows_core::Interface>::IID;
            const INSPECTABLE: bool = true;
        }
        impl core::ops::Deref for DispatcherQueue {
            type Target = IDispatcherQueue;
            fn deref(&self) -> &Self::Target {
                unsafe { core::mem::transmute(self) }
            }
        }
        impl windows_core::RuntimeName for DispatcherQueue {
            const NAME: &'static str = "Windows.System.DispatcherQueue";
        }
        unsafe impl Send for DispatcherQueue {}
        unsafe impl Sync for DispatcherQueue {}
        #[repr(transparent)]
        #[derive(Clone, Debug, Eq, PartialEq)]
        pub struct DispatcherQueueController(windows_core::IUnknown);
        windows_core::imp::interface_hierarchy!(
            DispatcherQueueController,
            windows_core::IUnknown,
            windows_core::IInspectable
        );
        impl DispatcherQueueController {
            pub fn CreateOnDedicatedThread() -> windows_core::Result<Self> {
                Self::IDispatcherQueueControllerStatics(|this| unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(this).CreateOnDedicatedThread)(
                        windows_core::Interface::as_raw(this),
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                })
            }
            fn IDispatcherQueueControllerStatics<
                R,
                F: FnOnce(&IDispatcherQueueControllerStatics) -> windows_core::Result<R>,
            >(
                callback: F,
            ) -> windows_core::Result<R> {
                static SHARED: windows_core::imp::FactoryCache<
                    DispatcherQueueController,
                    IDispatcherQueueControllerStatics,
                > = windows_core::imp::FactoryCache::new();
                SHARED.call(callback)
            }
        }
        impl windows_core::RuntimeType for DispatcherQueueController {
            const SIGNATURE: windows_core::imp::ConstBuffer =
                windows_core::imp::ConstBuffer::for_class::<Self, IDispatcherQueueController>();
        }
        unsafe impl windows_core::Interface for DispatcherQueueController {
            type Vtable = <IDispatcherQueueController as windows_core::Interface>::Vtable;
            const IID: windows_core::GUID = <IDispatcherQueueController as windows_core::Interface>::IID;
            const INSPECTABLE: bool = true;
        }
        impl core::ops::Deref for DispatcherQueueController {
            type Target = IDispatcherQueueController;
            fn deref(&self) -> &Self::Target {
                unsafe { core::mem::transmute(self) }
            }
        }
        impl windows_core::RuntimeName for DispatcherQueueController {
            const NAME: &'static str = "Windows.System.DispatcherQueueController";
        }
        unsafe impl Send for DispatcherQueueController {}
        unsafe impl Sync for DispatcherQueueController {}
        windows_core::imp::define_winrt_interface!(
            IDispatcherQueue,
            IDispatcherQueue_Vtbl,
            0x603e88e4_a338_4ffe_a457_a5cfb9ceb899
        );
        #[repr(C)]
        pub struct IDispatcherQueue_Vtbl {
            pub base__: windows_core::IInspectable_Vtbl,
        }
        windows_core::imp::define_winrt_interface!(
            IDispatcherQueueController,
            IDispatcherQueueController_Vtbl,
            0x22f34e66_50db_4e36_a98d_61c01b384d20
        );
        impl IDispatcherQueueController {
            pub fn DispatcherQueue(&self) -> windows_core::Result<DispatcherQueue> {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).DispatcherQueue)(
                        windows_core::Interface::as_raw(self),
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                }
            }
            pub fn ShutdownQueueAsync(&self) -> windows_core::Result<windows_future::IAsyncAction> {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).ShutdownQueueAsync)(
                        windows_core::Interface::as_raw(self),
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                }
            }
        }
        #[repr(C)]
        pub struct IDispatcherQueueController_Vtbl {
            pub base__: windows_core::IInspectable_Vtbl,
            pub DispatcherQueue:
                unsafe extern "system" fn(*mut core::ffi::c_void, *mut *mut core::ffi::c_void) -> windows_core::HRESULT,
            pub ShutdownQueueAsync:
                unsafe extern "system" fn(*mut core::ffi::c_void, *mut *mut core::ffi::c_void) -> windows_core::HRESULT,
        }
        windows_core::imp::define_winrt_interface!(
            IDispatcherQueueControllerStatics,
            IDispatcherQueueControllerStatics_Vtbl,
            0x0a6c98e0_5198_49a2_a313_3f70d1f13c27
        );
        #[repr(C)]
        pub struct IDispatcherQueueControllerStatics_Vtbl {
            pub base__: windows_core::IInspectable_Vtbl,
            pub CreateOnDedicatedThread:
                unsafe extern "system" fn(*mut core::ffi::c_void, *mut *mut core::ffi::c_void) -> windows_core::HRESULT,
        }
        windows_core::imp::define_winrt_interface!(IUser, IUser_Vtbl, 0xdf9a26c6_e746_4bcd_b5d4_120103c4209b);
        #[repr(C)]
        pub struct IUser_Vtbl {
            pub base__: windows_core::IInspectable_Vtbl,
        }
        #[repr(transparent)]
        #[derive(Clone, Debug, Eq, PartialEq)]
        pub struct User(windows_core::IUnknown);
        windows_core::imp::interface_hierarchy!(User, windows_core::IUnknown, windows_core::IInspectable);
        impl windows_core::RuntimeType for User {
            const SIGNATURE: windows_core::imp::ConstBuffer =
                windows_core::imp::ConstBuffer::for_class::<Self, IUser>();
        }
        unsafe impl windows_core::Interface for User {
            type Vtable = <IUser as windows_core::Interface>::Vtable;
            const IID: windows_core::GUID = <IUser as windows_core::Interface>::IID;
            const INSPECTABLE: bool = true;
        }
        impl core::ops::Deref for User {
            type Target = IUser;
            fn deref(&self) -> &Self::Target {
                unsafe { core::mem::transmute(self) }
            }
        }
        impl windows_core::RuntimeName for User {
            const NAME: &'static str = "Windows.System.User";
        }
        unsafe impl Send for User {}
        unsafe impl Sync for User {}
        pub mod Threading {
            windows_core::imp::define_winrt_interface!(
                IThreadPoolStatics,
                IThreadPoolStatics_Vtbl,
                0xb6bf67dd_84bd_44f8_ac1c_93ebcb9dba91
            );
            #[repr(C)]
            pub struct IThreadPoolStatics_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub RunAsync: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub RunWithPriorityAsync: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    WorkItemPriority,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub RunWithPriorityAndOptionsAsync: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    WorkItemPriority,
                    WorkItemOptions,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
            pub struct ThreadPool;
            impl ThreadPool {
                pub fn RunAsync<P0>(handler: P0) -> windows_core::Result<windows_future::IAsyncAction>
                where
                    P0: windows_core::Param<WorkItemHandler>,
                {
                    Self::IThreadPoolStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).RunAsync)(
                            windows_core::Interface::as_raw(this),
                            handler.param().abi(),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                pub fn RunWithPriorityAsync<P0>(
                    handler: P0,
                    priority: WorkItemPriority,
                ) -> windows_core::Result<windows_future::IAsyncAction>
                where
                    P0: windows_core::Param<WorkItemHandler>,
                {
                    Self::IThreadPoolStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).RunWithPriorityAsync)(
                            windows_core::Interface::as_raw(this),
                            handler.param().abi(),
                            priority,
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                pub fn RunWithPriorityAndOptionsAsync<P0>(
                    handler: P0,
                    priority: WorkItemPriority,
                    options: WorkItemOptions,
                ) -> windows_core::Result<windows_future::IAsyncAction>
                where
                    P0: windows_core::Param<WorkItemHandler>,
                {
                    Self::IThreadPoolStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).RunWithPriorityAndOptionsAsync)(
                            windows_core::Interface::as_raw(this),
                            handler.param().abi(),
                            priority,
                            options,
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                fn IThreadPoolStatics<R, F: FnOnce(&IThreadPoolStatics) -> windows_core::Result<R>>(
                    callback: F,
                ) -> windows_core::Result<R> {
                    static SHARED: windows_core::imp::FactoryCache<ThreadPool, IThreadPoolStatics> =
                        windows_core::imp::FactoryCache::new();
                    SHARED.call(callback)
                }
            }
            impl windows_core::RuntimeName for ThreadPool {
                const NAME: &'static str = "Windows.System.Threading.ThreadPool";
            }
            windows_core::imp::define_interface!(
                WorkItemHandler,
                WorkItemHandler_Vtbl,
                0x1d1a8b8b_fa66_414f_9cbd_b65fc99d17fa
            );
            impl windows_core::RuntimeType for WorkItemHandler {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_interface::<Self>();
            }
            impl WorkItemHandler {
                pub fn new<F: Fn(windows_core::Ref<windows_future::IAsyncAction>) + Send + Sync + 'static>(
                    invoke: F,
                ) -> Self {
                    let com = windows_core::imp::DelegateBox::<Self, F>::new(&WorkItemHandlerBox::<F>::VTABLE, invoke);
                    unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
                }
            }
            #[repr(C)]
            pub struct WorkItemHandler_Vtbl {
                base__: windows_core::IUnknown_Vtbl,
                Invoke: unsafe extern "system" fn(
                    this: *mut core::ffi::c_void,
                    operation: *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
            struct WorkItemHandlerBox<F: Fn(windows_core::Ref<windows_future::IAsyncAction>) + Send + Sync + 'static>(
                core::marker::PhantomData<(fn() -> F,)>,
            );
            impl<F: Fn(windows_core::Ref<windows_future::IAsyncAction>) + Send + Sync + 'static> WorkItemHandlerBox<F> {
                const VTABLE: WorkItemHandler_Vtbl = WorkItemHandler_Vtbl {
                    base__: windows_core::IUnknown_Vtbl {
                        QueryInterface: windows_core::imp::DelegateBox::<WorkItemHandler, F>::QueryInterface,
                        AddRef: windows_core::imp::DelegateBox::<WorkItemHandler, F>::AddRef,
                        Release: windows_core::imp::DelegateBox::<WorkItemHandler, F>::Release,
                    },
                    Invoke: Self::Invoke,
                };
                unsafe extern "system" fn Invoke(
                    this: *mut core::ffi::c_void,
                    operation: *mut core::ffi::c_void,
                ) -> windows_core::HRESULT {
                    unsafe {
                        let this = &*(this as *mut *mut core::ffi::c_void
                            as *mut windows_core::imp::DelegateBox<WorkItemHandler, F>);
                        (this.invoke)(core::mem::transmute_copy(&operation));
                        windows_core::HRESULT(0)
                    }
                }
            }
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct WorkItemOptions(pub u32);
            impl WorkItemOptions {
                pub const None: Self = Self(0);
                pub const TimeSliced: Self = Self(1);
            }
            impl windows_core::imp::TypeKind for WorkItemOptions {
                type TypeKind = windows_core::imp::CopyType;
            }
            impl windows_core::RuntimeType for WorkItemOptions {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::from_slice(b"enum(Windows.System.Threading.WorkItemOptions;u4)");
                const NAME: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::from_slice(b"Windows.System.Threading.WorkItemOptions");
            }
            impl WorkItemOptions {
                pub const fn contains(&self, other: Self) -> bool {
                    self.0 & other.0 == other.0
                }
            }
            impl core::ops::BitOr for WorkItemOptions {
                type Output = Self;
                fn bitor(self, other: Self) -> Self {
                    Self(self.0 | other.0)
                }
            }
            impl core::ops::BitAnd for WorkItemOptions {
                type Output = Self;
                fn bitand(self, other: Self) -> Self {
                    Self(self.0 & other.0)
                }
            }
            impl core::ops::BitOrAssign for WorkItemOptions {
                fn bitor_assign(&mut self, other: Self) {
                    self.0.bitor_assign(other.0);
                }
            }
            impl core::ops::BitAndAssign for WorkItemOptions {
                fn bitand_assign(&mut self, other: Self) {
                    self.0.bitand_assign(other.0);
                }
            }
            impl core::ops::Not for WorkItemOptions {
                type Output = Self;
                fn not(self) -> Self {
                    Self(self.0.not())
                }
            }
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct WorkItemPriority(pub i32);
            impl WorkItemPriority {
                pub const Low: Self = Self(-1);
                pub const Normal: Self = Self(0);
                pub const High: Self = Self(1);
            }
            impl windows_core::imp::TypeKind for WorkItemPriority {
                type TypeKind = windows_core::imp::CopyType;
            }
            impl windows_core::RuntimeType for WorkItemPriority {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::from_slice(b"enum(Windows.System.Threading.WorkItemPriority;i4)");
                const NAME: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::from_slice(b"Windows.System.Threading.WorkItemPriority");
            }
        }
    }
    pub mod UI {
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct WindowId {
            pub value: u64,
        }
        impl windows_core::imp::TypeKind for WindowId {
            type TypeKind = windows_core::imp::CopyType;
        }
        impl windows_core::RuntimeType for WindowId {
            const SIGNATURE: windows_core::imp::ConstBuffer =
                windows_core::imp::ConstBuffer::from_slice(b"struct(Windows.UI.WindowId;u8)");
            const NAME: windows_core::imp::ConstBuffer =
                windows_core::imp::ConstBuffer::from_slice(b"Windows.UI.WindowId");
        }
        pub mod Composition {
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct CompositionObject(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                CompositionObject,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            impl windows_core::RuntimeType for CompositionObject {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, ICompositionObject>();
            }
            unsafe impl windows_core::Interface for CompositionObject {
                type Vtable = <ICompositionObject as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID = <ICompositionObject as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for CompositionObject {
                type Target = ICompositionObject;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for CompositionObject {
                const NAME: &'static str = "Windows.UI.Composition.CompositionObject";
            }
            unsafe impl Send for CompositionObject {}
            unsafe impl Sync for CompositionObject {}
            windows_core::imp::define_winrt_interface!(
                ICompositionObject,
                ICompositionObject_Vtbl,
                0xbcb4ad45_7609_4550_934f_16002a68fded
            );
            #[repr(C)]
            pub struct ICompositionObject_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
            }
            windows_core::imp::define_winrt_interface!(IVisual, IVisual_Vtbl, 0x117e202d_a859_4c89_873b_c2aa566788e3);
            #[repr(C)]
            pub struct IVisual_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
            }
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct Visual(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(Visual, windows_core::IUnknown, windows_core::IInspectable);
            windows_core::imp::required_hierarchy!(Visual, CompositionObject);
            impl windows_core::RuntimeType for Visual {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, IVisual>();
            }
            unsafe impl windows_core::Interface for Visual {
                type Vtable = <IVisual as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID = <IVisual as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for Visual {
                type Target = IVisual;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for Visual {
                const NAME: &'static str = "Windows.UI.Composition.Visual";
            }
            unsafe impl Send for Visual {}
            unsafe impl Sync for Visual {}
        }
    }
    pub mod Win32 {
        windows_core::link!("kernel32.dll" "system" fn CloseHandle(hobject : HANDLE) -> windows_core::BOOL);
        windows_core::link!("ole32.dll" "system" fn CoDecrementMTAUsage(cookie : CO_MTA_USAGE_COOKIE) -> windows_core::HRESULT);
        windows_core::link!("ole32.dll" "system" fn CoIncrementMTAUsage(pcookie : *mut CO_MTA_USAGE_COOKIE) -> windows_core::HRESULT);
        windows_core::link!("d3d11.dll" "system" fn CreateDirect3D11DeviceFromDXGIDevice(dxgidevice : *mut core::ffi::c_void, graphicsdevice : *mut *mut core::ffi::c_void) -> windows_core::HRESULT);
        windows_core::link!("d3d11.dll" "system" fn CreateDirect3D11SurfaceFromDXGISurface(dgxisurface : *mut core::ffi::c_void, graphicssurface : *mut *mut core::ffi::c_void) -> windows_core::HRESULT);
        windows_core::link!("coremessaging.dll" "system" fn CreateDispatcherQueueController(options : DispatcherQueueOptions, dispatcherqueuecontroller : *mut *mut core::ffi::c_void) -> windows_core::HRESULT);
        windows_core::link!("user32.dll" "system" fn CreateWindowExW(dwexstyle : DWORD, lpclassname : windows_core::PCWSTR, lpwindowname : windows_core::PCWSTR, dwstyle : DWORD, x : i32, y : i32, nwidth : i32, nheight : i32, hwndparent : HWND, hmenu : HMENU, hinstance : HINSTANCE, lpparam : LPVOID) -> HWND);
        windows_core::link!("d3d11.dll" "system" fn D3D11CreateDevice(padapter : *mut core::ffi::c_void, drivertype : D3D_DRIVER_TYPE, software : HMODULE, flags : UINT, pfeaturelevels : *const D3D_FEATURE_LEVEL, featurelevels : UINT, sdkversion : UINT, ppdevice : *mut *mut core::ffi::c_void, pfeaturelevel : *mut D3D_FEATURE_LEVEL, ppimmediatecontext : *mut *mut core::ffi::c_void) -> windows_core::HRESULT);
        windows_core::link!("user32.dll" "system" fn DefWindowProcW(hwnd : HWND, msg : UINT, wparam : WPARAM, lparam : LPARAM) -> LRESULT);
        windows_core::link!("user32.dll" "system" fn DestroyWindow(hwnd : HWND) -> windows_core::BOOL);
        windows_core::link!("user32.dll" "system" fn DispatchMessageW(lpmsg : *const MSG) -> LRESULT);
        windows_core::link!("user32.dll" "system" fn DisplayConfigGetDeviceInfo(requestpacket : *mut DISPLAYCONFIG_DEVICE_INFO_HEADER) -> LONG);
        windows_core::link!("dwmapi.dll" "system" fn DwmGetWindowAttribute(hwnd : HWND, dwattribute : DWORD, pvattribute : PVOID, cbattribute : DWORD) -> windows_core::HRESULT);
        windows_core::link!("user32.dll" "system" fn EnumDisplayDevicesW(lpdevice : windows_core::PCWSTR, idevnum : DWORD, lpdisplaydevice : PDISPLAY_DEVICEW, dwflags : DWORD) -> windows_core::BOOL);
        windows_core::link!("user32.dll" "system" fn EnumDisplayMonitors(hdc : HDC, lprcclip : LPCRECT, lpfnenum : MONITORENUMPROC, dwdata : LPARAM) -> windows_core::BOOL);
        windows_core::link!("user32.dll" "system" fn EnumDisplaySettingsW(lpszdevicename : windows_core::PCWSTR, imodenum : DWORD, lpdevmode : *mut DEVMODEW) -> windows_core::BOOL);
        windows_core::link!("user32.dll" "system" fn EnumWindows(lpenumfunc : WNDENUMPROC, lparam : LPARAM) -> windows_core::BOOL);
        windows_core::link!("user32.dll" "system" fn FindWindowW(lpclassname : windows_core::PCWSTR, lpwindowname : windows_core::PCWSTR) -> HWND);
        windows_core::link!("user32.dll" "system" fn GetClientRect(hwnd : HWND, lprect : LPRECT) -> windows_core::BOOL);
        windows_core::link!("kernel32.dll" "system" fn GetCurrentThreadId() -> DWORD);
        windows_core::link!("user32.dll" "system" fn GetDisplayConfigBufferSizes(flags : UINT32, numpatharrayelements : *mut UINT32, nummodeinfoarrayelements : *mut UINT32) -> LONG);
        windows_core::link!("user32.dll" "system" fn GetDpiForWindow(hwnd : HWND) -> UINT);
        windows_core::link!("user32.dll" "system" fn GetForegroundWindow() -> HWND);
        windows_core::link!("kernel32.dll" "system" fn GetLastError() -> DWORD);
        windows_core::link!("user32.dll" "system" fn GetMessageW(lpmsg : LPMSG, hwnd : HWND, wmsgfiltermin : UINT, wmsgfiltermax : UINT) -> windows_core::BOOL);
        windows_core::link!("kernel32.dll" "system" "K32GetModuleBaseNameW" fn GetModuleBaseNameW(hprocess : HANDLE, hmodule : HMODULE, lpbasename : windows_core::PWSTR, nsize : DWORD) -> DWORD);
        windows_core::link!("kernel32.dll" "system" fn GetModuleHandleW(lpmodulename : windows_core::PCWSTR) -> HMODULE);
        windows_core::link!("user32.dll" "system" fn GetMonitorInfoW(hmonitor : HMONITOR, lpmi : LPMONITORINFO) -> windows_core::BOOL);
        windows_core::link!("kernel32.dll" "system" fn GetThreadId(thread : HANDLE) -> DWORD);
        #[cfg(target_arch = "x86")]
        windows_core::link!("user32.dll" "system" "GetWindowLongW" fn GetWindowLongPtrW(hwnd : HWND, nindex : i32) -> LONG);
        #[cfg(any(target_arch = "aarch64", target_arch = "arm64ec", target_arch = "x86_64"))]
        windows_core::link!("user32.dll" "system" fn GetWindowLongPtrW(hwnd : HWND, nindex : i32) -> LONG_PTR);
        windows_core::link!("user32.dll" "system" fn GetWindowRect(hwnd : HWND, lprect : LPRECT) -> windows_core::BOOL);
        windows_core::link!("user32.dll" "system" fn GetWindowTextLengthW(hwnd : HWND) -> i32);
        windows_core::link!("user32.dll" "system" fn GetWindowTextW(hwnd : HWND, lpstring : windows_core::PWSTR, nmaxcount : i32) -> i32);
        windows_core::link!("user32.dll" "system" fn GetWindowThreadProcessId(hwnd : HWND, lpdwprocessid : LPDWORD) -> DWORD);
        windows_core::link!("user32.dll" "system" fn IsWindowVisible(hwnd : HWND) -> windows_core::BOOL);
        windows_core::link!("user32.dll" "system" fn MonitorFromPoint(pt : POINT, dwflags : DWORD) -> HMONITOR);
        windows_core::link!("user32.dll" "system" fn MonitorFromWindow(hwnd : HWND, dwflags : DWORD) -> HMONITOR);
        windows_core::link!("kernel32.dll" "system" fn OpenProcess(dwdesiredaccess : DWORD, binherithandle : windows_core::BOOL, dwprocessid : DWORD) -> HANDLE);
        windows_core::link!("user32.dll" "system" fn PeekMessageW(lpmsg : LPMSG, hwnd : HWND, wmsgfiltermin : UINT, wmsgfiltermax : UINT, wremovemsg : UINT) -> windows_core::BOOL);
        windows_core::link!("user32.dll" "system" fn PostQuitMessage(nexitcode : i32));
        windows_core::link!("user32.dll" "system" fn PostThreadMessageW(idthread : DWORD, msg : UINT, wparam : WPARAM, lparam : LPARAM) -> windows_core::BOOL);
        windows_core::link!("user32.dll" "system" fn QueryDisplayConfig(flags : UINT32, numpatharrayelements : *mut UINT32, patharray : *mut DISPLAYCONFIG_PATH_INFO, nummodeinfoarrayelements : *mut UINT32, modeinfoarray : *mut DISPLAYCONFIG_MODE_INFO, currenttopologyid : *mut DISPLAYCONFIG_TOPOLOGY_ID) -> LONG);
        windows_core::link!("user32.dll" "system" fn RegisterClassExW(param0 : *const WNDCLASSEXW) -> ATOM);
        windows_core::link!("api-ms-win-core-winrt-l1-1-0.dll" "system" fn RoInitialize(inittype : RO_INIT_TYPE) -> windows_core::HRESULT);
        windows_core::link!("api-ms-win-core-winrt-l1-1-0.dll" "system" fn RoUninitialize());
        windows_core::link!("user32.dll" "system" fn SetProcessDpiAwarenessContext(value : DPI_AWARENESS_CONTEXT) -> windows_core::BOOL);
        windows_core::link!("user32.dll" "system" fn TranslateMessage(lpmsg : *const MSG) -> windows_core::BOOL);
        pub type ATOM = u16;
        pub type BYTE = u8;
        pub const CODECAPI_AVEncCommonMaxBitRate: windows_core::GUID =
            windows_core::GUID::from_u128(0x9651eae4_39b9_4ebf_85ef_d7f444ec7465);
        pub const CODECAPI_AVEncCommonQuality: windows_core::GUID =
            windows_core::GUID::from_u128(0xfcbf57a3_7ea5_4b0c_9644_69b40c39c391);
        pub const CODECAPI_AVEncCommonRateControlMode: windows_core::GUID =
            windows_core::GUID::from_u128(0x1c0608e9_370c_4710_8a58_cb6181c42423);
        pub type CO_MTA_USAGE_COOKIE = *mut CO_MTA_USAGE_COOKIE__;
        #[repr(C, packed(8))]
        #[derive(Clone, Copy, Default)]
        pub struct CO_MTA_USAGE_COOKIE__ {
            pub unused: i32,
        }
        pub const CS_HREDRAW: i32 = 2;
        pub const CS_VREDRAW: i32 = 1;
        pub type D3D11_BIND_FLAG = i32;
        pub const D3D11_BIND_RENDER_TARGET: D3D11_BIND_FLAG = 32;
        pub const D3D11_BIND_SHADER_RESOURCE: D3D11_BIND_FLAG = 8;
        pub type D3D11_BLEND = i32;
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub struct D3D11_BLEND_DESC {
            pub AlphaToCoverageEnable: windows_core::BOOL,
            pub IndependentBlendEnable: windows_core::BOOL,
            pub RenderTarget: [D3D11_RENDER_TARGET_BLEND_DESC; 8],
        }
        impl Default for D3D11_BLEND_DESC {
            fn default() -> Self {
                unsafe { core::mem::zeroed() }
            }
        }
        pub type D3D11_BLEND_OP = i32;
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct D3D11_BOX {
            pub left: UINT,
            pub top: UINT,
            pub front: UINT,
            pub right: UINT,
            pub bottom: UINT,
            pub back: UINT,
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct D3D11_BUFFEREX_SRV {
            pub FirstElement: UINT,
            pub NumElements: UINT,
            pub Flags: UINT,
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct D3D11_BUFFER_DESC {
            pub ByteWidth: UINT,
            pub Usage: D3D11_USAGE,
            pub BindFlags: UINT,
            pub CPUAccessFlags: UINT,
            pub MiscFlags: UINT,
            pub StructureByteStride: UINT,
        }
        #[repr(C)]
        #[derive(Clone, Copy)]
        pub struct D3D11_BUFFER_RTV {
            pub Anonymous: D3D11_BUFFER_RTV_0,
            pub Anonymous2: D3D11_BUFFER_RTV_1,
        }
        impl Default for D3D11_BUFFER_RTV {
            fn default() -> Self {
                unsafe { core::mem::zeroed() }
            }
        }
        #[repr(C)]
        #[derive(Clone, Copy)]
        pub union D3D11_BUFFER_RTV_0 {
            pub FirstElement: UINT,
            pub ElementOffset: UINT,
        }
        impl Default for D3D11_BUFFER_RTV_0 {
            fn default() -> Self {
                unsafe { core::mem::zeroed() }
            }
        }
        #[repr(C)]
        #[derive(Clone, Copy)]
        pub union D3D11_BUFFER_RTV_1 {
            pub NumElements: UINT,
            pub ElementWidth: UINT,
        }
        impl Default for D3D11_BUFFER_RTV_1 {
            fn default() -> Self {
                unsafe { core::mem::zeroed() }
            }
        }
        #[repr(C)]
        #[derive(Clone, Copy)]
        pub struct D3D11_BUFFER_SRV {
            pub Anonymous: D3D11_BUFFER_SRV_0,
            pub Anonymous2: D3D11_BUFFER_SRV_1,
        }
        impl Default for D3D11_BUFFER_SRV {
            fn default() -> Self {
                unsafe { core::mem::zeroed() }
            }
        }
        #[repr(C)]
        #[derive(Clone, Copy)]
        pub union D3D11_BUFFER_SRV_0 {
            pub FirstElement: UINT,
            pub ElementOffset: UINT,
        }
        impl Default for D3D11_BUFFER_SRV_0 {
            fn default() -> Self {
                unsafe { core::mem::zeroed() }
            }
        }
        #[repr(C)]
        #[derive(Clone, Copy)]
        pub union D3D11_BUFFER_SRV_1 {
            pub NumElements: UINT,
            pub ElementWidth: UINT,
        }
        impl Default for D3D11_BUFFER_SRV_1 {
            fn default() -> Self {
                unsafe { core::mem::zeroed() }
            }
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct D3D11_BUFFER_UAV {
            pub FirstElement: UINT,
            pub NumElements: UINT,
            pub Flags: UINT,
        }
        pub type D3D11_COMPARISON_FUNC = i32;
        pub type D3D11_COUNTER = i32;
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct D3D11_COUNTER_DESC {
            pub Counter: D3D11_COUNTER,
            pub MiscFlags: UINT,
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct D3D11_COUNTER_INFO {
            pub LastDeviceDependentCounter: D3D11_COUNTER,
            pub NumSimultaneousCounters: UINT,
            pub NumDetectableParallelUnits: UINT8,
        }
        pub type D3D11_COUNTER_TYPE = i32;
        pub type D3D11_CPU_ACCESS_FLAG = i32;
        pub const D3D11_CPU_ACCESS_READ: D3D11_CPU_ACCESS_FLAG = 131072;
        pub const D3D11_CPU_ACCESS_WRITE: D3D11_CPU_ACCESS_FLAG = 65536;
        pub const D3D11_CREATE_DEVICE_BGRA_SUPPORT: D3D11_CREATE_DEVICE_FLAG = 32;
        pub type D3D11_CREATE_DEVICE_FLAG = i32;
        pub type D3D11_CULL_MODE = i32;
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct D3D11_DEPTH_STENCILOP_DESC {
            pub StencilFailOp: D3D11_STENCIL_OP,
            pub StencilDepthFailOp: D3D11_STENCIL_OP,
            pub StencilPassOp: D3D11_STENCIL_OP,
            pub StencilFunc: D3D11_COMPARISON_FUNC,
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct D3D11_DEPTH_STENCIL_DESC {
            pub DepthEnable: windows_core::BOOL,
            pub DepthWriteMask: D3D11_DEPTH_WRITE_MASK,
            pub DepthFunc: D3D11_COMPARISON_FUNC,
            pub StencilEnable: windows_core::BOOL,
            pub StencilReadMask: UINT8,
            pub StencilWriteMask: UINT8,
            pub FrontFace: D3D11_DEPTH_STENCILOP_DESC,
            pub BackFace: D3D11_DEPTH_STENCILOP_DESC,
        }
        #[repr(C)]
        #[derive(Clone, Copy)]
        pub struct D3D11_DEPTH_STENCIL_VIEW_DESC {
            pub Format: DXGI_FORMAT,
            pub ViewDimension: D3D11_DSV_DIMENSION,
            pub Flags: UINT,
            pub Anonymous: D3D11_DEPTH_STENCIL_VIEW_DESC_0,
        }
        impl Default for D3D11_DEPTH_STENCIL_VIEW_DESC {
            fn default() -> Self {
                unsafe { core::mem::zeroed() }
            }
        }
        #[repr(C)]
        #[derive(Clone, Copy)]
        pub union D3D11_DEPTH_STENCIL_VIEW_DESC_0 {
            pub Texture1D: D3D11_TEX1D_DSV,
            pub Texture1DArray: D3D11_TEX1D_ARRAY_DSV,
            pub Texture2D: D3D11_TEX2D_DSV,
            pub Texture2DArray: D3D11_TEX2D_ARRAY_DSV,
            pub Texture2DMS: D3D11_TEX2DMS_DSV,
            pub Texture2DMSArray: D3D11_TEX2DMS_ARRAY_DSV,
        }
        impl Default for D3D11_DEPTH_STENCIL_VIEW_DESC_0 {
            fn default() -> Self {
                unsafe { core::mem::zeroed() }
            }
        }
        pub type D3D11_DEPTH_WRITE_MASK = i32;
        pub type D3D11_DEVICE_CONTEXT_TYPE = i32;
        pub type D3D11_DSV_DIMENSION = i32;
        pub type D3D11_FEATURE = i32;
        pub type D3D11_FILL_MODE = i32;
        pub type D3D11_FILTER = i32;
        pub type D3D11_INPUT_CLASSIFICATION = i32;
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct D3D11_INPUT_ELEMENT_DESC {
            pub SemanticName: windows_core::PCSTR,
            pub SemanticIndex: UINT,
            pub Format: DXGI_FORMAT,
            pub InputSlot: UINT,
            pub AlignedByteOffset: UINT,
            pub InputSlotClass: D3D11_INPUT_CLASSIFICATION,
            pub InstanceDataStepRate: UINT,
        }
        pub type D3D11_MAP = i32;
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub struct D3D11_MAPPED_SUBRESOURCE {
            pub pData: *mut core::ffi::c_void,
            pub RowPitch: UINT,
            pub DepthPitch: UINT,
        }
        impl Default for D3D11_MAPPED_SUBRESOURCE {
            fn default() -> Self {
                unsafe { core::mem::zeroed() }
            }
        }
        pub const D3D11_MAP_READ_WRITE: D3D11_MAP = 3;
        pub type D3D11_PRIMITIVE_TOPOLOGY = D3D_PRIMITIVE_TOPOLOGY;
        pub type D3D11_QUERY = i32;
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct D3D11_QUERY_DESC {
            pub Query: D3D11_QUERY,
            pub MiscFlags: UINT,
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, PartialEq)]
        pub struct D3D11_RASTERIZER_DESC {
            pub FillMode: D3D11_FILL_MODE,
            pub CullMode: D3D11_CULL_MODE,
            pub FrontCounterClockwise: windows_core::BOOL,
            pub DepthBias: INT,
            pub DepthBiasClamp: FLOAT,
            pub SlopeScaledDepthBias: FLOAT,
            pub DepthClipEnable: windows_core::BOOL,
            pub ScissorEnable: windows_core::BOOL,
            pub MultisampleEnable: windows_core::BOOL,
            pub AntialiasedLineEnable: windows_core::BOOL,
        }
        pub type D3D11_RECT = RECT;
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct D3D11_RENDER_TARGET_BLEND_DESC {
            pub BlendEnable: windows_core::BOOL,
            pub SrcBlend: D3D11_BLEND,
            pub DestBlend: D3D11_BLEND,
            pub BlendOp: D3D11_BLEND_OP,
            pub SrcBlendAlpha: D3D11_BLEND,
            pub DestBlendAlpha: D3D11_BLEND,
            pub BlendOpAlpha: D3D11_BLEND_OP,
            pub RenderTargetWriteMask: UINT8,
        }
        #[repr(C)]
        #[derive(Clone, Copy)]
        pub struct D3D11_RENDER_TARGET_VIEW_DESC {
            pub Format: DXGI_FORMAT,
            pub ViewDimension: D3D11_RTV_DIMENSION,
            pub Anonymous: D3D11_RENDER_TARGET_VIEW_DESC_0,
        }
        impl Default for D3D11_RENDER_TARGET_VIEW_DESC {
            fn default() -> Self {
                unsafe { core::mem::zeroed() }
            }
        }
        #[repr(C)]
        #[derive(Clone, Copy)]
        pub union D3D11_RENDER_TARGET_VIEW_DESC_0 {
            pub Buffer: D3D11_BUFFER_RTV,
            pub Texture1D: D3D11_TEX1D_RTV,
            pub Texture1DArray: D3D11_TEX1D_ARRAY_RTV,
            pub Texture2D: D3D11_TEX2D_RTV,
            pub Texture2DArray: D3D11_TEX2D_ARRAY_RTV,
            pub Texture2DMS: D3D11_TEX2DMS_RTV,
            pub Texture2DMSArray: D3D11_TEX2DMS_ARRAY_RTV,
            pub Texture3D: D3D11_TEX3D_RTV,
        }
        impl Default for D3D11_RENDER_TARGET_VIEW_DESC_0 {
            fn default() -> Self {
                unsafe { core::mem::zeroed() }
            }
        }
        pub type D3D11_RTV_DIMENSION = i32;
        #[repr(C)]
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub struct D3D11_SAMPLER_DESC {
            pub Filter: D3D11_FILTER,
            pub AddressU: D3D11_TEXTURE_ADDRESS_MODE,
            pub AddressV: D3D11_TEXTURE_ADDRESS_MODE,
            pub AddressW: D3D11_TEXTURE_ADDRESS_MODE,
            pub MipLODBias: FLOAT,
            pub MaxAnisotropy: UINT,
            pub ComparisonFunc: D3D11_COMPARISON_FUNC,
            pub BorderColor: [FLOAT; 4],
            pub MinLOD: FLOAT,
            pub MaxLOD: FLOAT,
        }
        impl Default for D3D11_SAMPLER_DESC {
            fn default() -> Self {
                unsafe { core::mem::zeroed() }
            }
        }
        pub const D3D11_SDK_VERSION: i32 = 7;
        #[repr(C)]
        #[derive(Clone, Copy)]
        pub struct D3D11_SHADER_RESOURCE_VIEW_DESC {
            pub Format: DXGI_FORMAT,
            pub ViewDimension: D3D11_SRV_DIMENSION,
            pub Anonymous: D3D11_SHADER_RESOURCE_VIEW_DESC_0,
        }
        impl Default for D3D11_SHADER_RESOURCE_VIEW_DESC {
            fn default() -> Self {
                unsafe { core::mem::zeroed() }
            }
        }
        #[repr(C)]
        #[derive(Clone, Copy)]
        pub union D3D11_SHADER_RESOURCE_VIEW_DESC_0 {
            pub Buffer: D3D11_BUFFER_SRV,
            pub Texture1D: D3D11_TEX1D_SRV,
            pub Texture1DArray: D3D11_TEX1D_ARRAY_SRV,
            pub Texture2D: D3D11_TEX2D_SRV,
            pub Texture2DArray: D3D11_TEX2D_ARRAY_SRV,
            pub Texture2DMS: D3D11_TEX2DMS_SRV,
            pub Texture2DMSArray: D3D11_TEX2DMS_ARRAY_SRV,
            pub Texture3D: D3D11_TEX3D_SRV,
            pub TextureCube: D3D11_TEXCUBE_SRV,
            pub TextureCubeArray: D3D11_TEXCUBE_ARRAY_SRV,
            pub BufferEx: D3D11_BUFFEREX_SRV,
        }
        impl Default for D3D11_SHADER_RESOURCE_VIEW_DESC_0 {
            fn default() -> Self {
                unsafe { core::mem::zeroed() }
            }
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct D3D11_SO_DECLARATION_ENTRY {
            pub Stream: UINT,
            pub SemanticName: windows_core::PCSTR,
            pub SemanticIndex: UINT,
            pub StartComponent: BYTE,
            pub ComponentCount: BYTE,
            pub OutputSlot: BYTE,
        }
        pub type D3D11_SRV_DIMENSION = D3D_SRV_DIMENSION;
        pub type D3D11_STENCIL_OP = i32;
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub struct D3D11_SUBRESOURCE_DATA {
            pub pSysMem: *const core::ffi::c_void,
            pub SysMemPitch: UINT,
            pub SysMemSlicePitch: UINT,
        }
        impl Default for D3D11_SUBRESOURCE_DATA {
            fn default() -> Self {
                unsafe { core::mem::zeroed() }
            }
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct D3D11_TEX1D_ARRAY_DSV {
            pub MipSlice: UINT,
            pub FirstArraySlice: UINT,
            pub ArraySize: UINT,
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct D3D11_TEX1D_ARRAY_RTV {
            pub MipSlice: UINT,
            pub FirstArraySlice: UINT,
            pub ArraySize: UINT,
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct D3D11_TEX1D_ARRAY_SRV {
            pub MostDetailedMip: UINT,
            pub MipLevels: UINT,
            pub FirstArraySlice: UINT,
            pub ArraySize: UINT,
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct D3D11_TEX1D_ARRAY_UAV {
            pub MipSlice: UINT,
            pub FirstArraySlice: UINT,
            pub ArraySize: UINT,
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct D3D11_TEX1D_DSV {
            pub MipSlice: UINT,
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct D3D11_TEX1D_RTV {
            pub MipSlice: UINT,
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct D3D11_TEX1D_SRV {
            pub MostDetailedMip: UINT,
            pub MipLevels: UINT,
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct D3D11_TEX1D_UAV {
            pub MipSlice: UINT,
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct D3D11_TEX2DMS_ARRAY_DSV {
            pub FirstArraySlice: UINT,
            pub ArraySize: UINT,
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct D3D11_TEX2DMS_ARRAY_RTV {
            pub FirstArraySlice: UINT,
            pub ArraySize: UINT,
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct D3D11_TEX2DMS_ARRAY_SRV {
            pub FirstArraySlice: UINT,
            pub ArraySize: UINT,
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct D3D11_TEX2DMS_DSV {
            pub UnusedField_NothingToDefine: UINT,
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct D3D11_TEX2DMS_RTV {
            pub UnusedField_NothingToDefine: UINT,
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct D3D11_TEX2DMS_SRV {
            pub UnusedField_NothingToDefine: UINT,
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct D3D11_TEX2D_ARRAY_DSV {
            pub MipSlice: UINT,
            pub FirstArraySlice: UINT,
            pub ArraySize: UINT,
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct D3D11_TEX2D_ARRAY_RTV {
            pub MipSlice: UINT,
            pub FirstArraySlice: UINT,
            pub ArraySize: UINT,
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct D3D11_TEX2D_ARRAY_SRV {
            pub MostDetailedMip: UINT,
            pub MipLevels: UINT,
            pub FirstArraySlice: UINT,
            pub ArraySize: UINT,
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct D3D11_TEX2D_ARRAY_UAV {
            pub MipSlice: UINT,
            pub FirstArraySlice: UINT,
            pub ArraySize: UINT,
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct D3D11_TEX2D_DSV {
            pub MipSlice: UINT,
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct D3D11_TEX2D_RTV {
            pub MipSlice: UINT,
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct D3D11_TEX2D_SRV {
            pub MostDetailedMip: UINT,
            pub MipLevels: UINT,
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct D3D11_TEX2D_UAV {
            pub MipSlice: UINT,
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct D3D11_TEX3D_RTV {
            pub MipSlice: UINT,
            pub FirstWSlice: UINT,
            pub WSize: UINT,
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct D3D11_TEX3D_SRV {
            pub MostDetailedMip: UINT,
            pub MipLevels: UINT,
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct D3D11_TEX3D_UAV {
            pub MipSlice: UINT,
            pub FirstWSlice: UINT,
            pub WSize: UINT,
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct D3D11_TEXCUBE_ARRAY_SRV {
            pub MostDetailedMip: UINT,
            pub MipLevels: UINT,
            pub First2DArrayFace: UINT,
            pub NumCubes: UINT,
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct D3D11_TEXCUBE_SRV {
            pub MostDetailedMip: UINT,
            pub MipLevels: UINT,
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct D3D11_TEXTURE1D_DESC {
            pub Width: UINT,
            pub MipLevels: UINT,
            pub ArraySize: UINT,
            pub Format: DXGI_FORMAT,
            pub Usage: D3D11_USAGE,
            pub BindFlags: UINT,
            pub CPUAccessFlags: UINT,
            pub MiscFlags: UINT,
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct D3D11_TEXTURE2D_DESC {
            pub Width: UINT,
            pub Height: UINT,
            pub MipLevels: UINT,
            pub ArraySize: UINT,
            pub Format: DXGI_FORMAT,
            pub SampleDesc: DXGI_SAMPLE_DESC,
            pub Usage: D3D11_USAGE,
            pub BindFlags: UINT,
            pub CPUAccessFlags: UINT,
            pub MiscFlags: UINT,
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct D3D11_TEXTURE3D_DESC {
            pub Width: UINT,
            pub Height: UINT,
            pub Depth: UINT,
            pub MipLevels: UINT,
            pub Format: DXGI_FORMAT,
            pub Usage: D3D11_USAGE,
            pub BindFlags: UINT,
            pub CPUAccessFlags: UINT,
            pub MiscFlags: UINT,
        }
        pub type D3D11_TEXTURE_ADDRESS_MODE = i32;
        pub type D3D11_UAV_DIMENSION = i32;
        #[repr(C)]
        #[derive(Clone, Copy)]
        pub struct D3D11_UNORDERED_ACCESS_VIEW_DESC {
            pub Format: DXGI_FORMAT,
            pub ViewDimension: D3D11_UAV_DIMENSION,
            pub Anonymous: D3D11_UNORDERED_ACCESS_VIEW_DESC_0,
        }
        impl Default for D3D11_UNORDERED_ACCESS_VIEW_DESC {
            fn default() -> Self {
                unsafe { core::mem::zeroed() }
            }
        }
        #[repr(C)]
        #[derive(Clone, Copy)]
        pub union D3D11_UNORDERED_ACCESS_VIEW_DESC_0 {
            pub Buffer: D3D11_BUFFER_UAV,
            pub Texture1D: D3D11_TEX1D_UAV,
            pub Texture1DArray: D3D11_TEX1D_ARRAY_UAV,
            pub Texture2D: D3D11_TEX2D_UAV,
            pub Texture2DArray: D3D11_TEX2D_ARRAY_UAV,
            pub Texture3D: D3D11_TEX3D_UAV,
        }
        impl Default for D3D11_UNORDERED_ACCESS_VIEW_DESC_0 {
            fn default() -> Self {
                unsafe { core::mem::zeroed() }
            }
        }
        pub type D3D11_USAGE = i32;
        pub const D3D11_USAGE_DEFAULT: D3D11_USAGE = 0;
        pub const D3D11_USAGE_STAGING: D3D11_USAGE = 3;
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, PartialEq)]
        pub struct D3D11_VIEWPORT {
            pub TopLeftX: FLOAT,
            pub TopLeftY: FLOAT,
            pub Width: FLOAT,
            pub Height: FLOAT,
            pub MinDepth: FLOAT,
            pub MaxDepth: FLOAT,
        }
        pub type D3D_DRIVER_TYPE = i32;
        pub const D3D_DRIVER_TYPE_HARDWARE: D3D_DRIVER_TYPE = 1;
        pub type D3D_FEATURE_LEVEL = i32;
        pub const D3D_FEATURE_LEVEL_10_0: D3D_FEATURE_LEVEL = 40960;
        pub const D3D_FEATURE_LEVEL_10_1: D3D_FEATURE_LEVEL = 41216;
        pub const D3D_FEATURE_LEVEL_11_0: D3D_FEATURE_LEVEL = 45056;
        pub const D3D_FEATURE_LEVEL_11_1: D3D_FEATURE_LEVEL = 45312;
        pub const D3D_FEATURE_LEVEL_12_0: D3D_FEATURE_LEVEL = 49152;
        pub const D3D_FEATURE_LEVEL_12_1: D3D_FEATURE_LEVEL = 49408;
        pub const D3D_FEATURE_LEVEL_12_2: D3D_FEATURE_LEVEL = 49664;
        pub const D3D_FEATURE_LEVEL_1_0_CORE: D3D_FEATURE_LEVEL = 4096;
        pub const D3D_FEATURE_LEVEL_1_0_GENERIC: D3D_FEATURE_LEVEL = 256;
        pub const D3D_FEATURE_LEVEL_9_1: D3D_FEATURE_LEVEL = 37120;
        pub const D3D_FEATURE_LEVEL_9_2: D3D_FEATURE_LEVEL = 37376;
        pub const D3D_FEATURE_LEVEL_9_3: D3D_FEATURE_LEVEL = 37632;
        pub type D3D_PRIMITIVE_TOPOLOGY = i32;
        pub type D3D_SRV_DIMENSION = i32;
        #[repr(C)]
        #[derive(Clone, Copy)]
        pub struct DEVMODEW {
            pub dmDeviceName: [WCHAR; 32],
            pub dmSpecVersion: WORD,
            pub dmDriverVersion: WORD,
            pub dmSize: WORD,
            pub dmDriverExtra: WORD,
            pub dmFields: DWORD,
            pub Anonymous: DEVMODEW_0,
            pub dmColor: i16,
            pub dmDuplex: i16,
            pub dmYResolution: i16,
            pub dmTTOption: i16,
            pub dmCollate: i16,
            pub dmFormName: [WCHAR; 32],
            pub dmLogPixels: WORD,
            pub dmBitsPerPel: DWORD,
            pub dmPelsWidth: DWORD,
            pub dmPelsHeight: DWORD,
            pub Anonymous2: DEVMODEW_1,
            pub dmDisplayFrequency: DWORD,
            pub dmICMMethod: DWORD,
            pub dmICMIntent: DWORD,
            pub dmMediaType: DWORD,
            pub dmDitherType: DWORD,
            pub dmReserved1: DWORD,
            pub dmReserved2: DWORD,
            pub dmPanningWidth: DWORD,
            pub dmPanningHeight: DWORD,
        }
        impl Default for DEVMODEW {
            fn default() -> Self {
                unsafe { core::mem::zeroed() }
            }
        }
        #[repr(C)]
        #[derive(Clone, Copy)]
        pub union DEVMODEW_0 {
            pub Anonymous: DEVMODEW_0_0,
            pub Anonymous2: DEVMODEW_0_1,
        }
        impl Default for DEVMODEW_0 {
            fn default() -> Self {
                unsafe { core::mem::zeroed() }
            }
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct DEVMODEW_0_0 {
            pub dmOrientation: i16,
            pub dmPaperSize: i16,
            pub dmPaperLength: i16,
            pub dmPaperWidth: i16,
            pub dmScale: i16,
            pub dmCopies: i16,
            pub dmDefaultSource: i16,
            pub dmPrintQuality: i16,
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct DEVMODEW_0_1 {
            pub dmPosition: POINTL,
            pub dmDisplayOrientation: DWORD,
            pub dmDisplayFixedOutput: DWORD,
        }
        #[repr(C)]
        #[derive(Clone, Copy)]
        pub union DEVMODEW_1 {
            pub dmDisplayFlags: DWORD,
            pub dmNup: DWORD,
        }
        impl Default for DEVMODEW_1 {
            fn default() -> Self {
                unsafe { core::mem::zeroed() }
            }
        }
        pub type DISPATCHERQUEUE_THREAD_APARTMENTTYPE = i32;
        pub type DISPATCHERQUEUE_THREAD_TYPE = i32;
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct DISPLAYCONFIG_2DREGION {
            pub cx: UINT32,
            pub cy: UINT32,
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct DISPLAYCONFIG_DESKTOP_IMAGE_INFO {
            pub PathSourceSize: POINTL,
            pub DesktopImageRegion: RECTL,
            pub DesktopImageClip: RECTL,
        }
        pub const DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME: DISPLAYCONFIG_DEVICE_INFO_TYPE = 1;
        pub const DISPLAYCONFIG_DEVICE_INFO_GET_TARGET_NAME: DISPLAYCONFIG_DEVICE_INFO_TYPE = 2;
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct DISPLAYCONFIG_DEVICE_INFO_HEADER {
            pub r#type: DISPLAYCONFIG_DEVICE_INFO_TYPE,
            pub size: UINT32,
            pub adapterId: LUID,
            pub id: UINT32,
        }
        pub type DISPLAYCONFIG_DEVICE_INFO_TYPE = i32;
        #[repr(C)]
        #[derive(Clone, Copy)]
        pub struct DISPLAYCONFIG_MODE_INFO {
            pub infoType: DISPLAYCONFIG_MODE_INFO_TYPE,
            pub id: UINT32,
            pub adapterId: LUID,
            pub Anonymous: DISPLAYCONFIG_MODE_INFO_0,
        }
        impl Default for DISPLAYCONFIG_MODE_INFO {
            fn default() -> Self {
                unsafe { core::mem::zeroed() }
            }
        }
        #[repr(C)]
        #[derive(Clone, Copy)]
        pub union DISPLAYCONFIG_MODE_INFO_0 {
            pub targetMode: DISPLAYCONFIG_TARGET_MODE,
            pub sourceMode: DISPLAYCONFIG_SOURCE_MODE,
            pub desktopImageInfo: DISPLAYCONFIG_DESKTOP_IMAGE_INFO,
        }
        impl Default for DISPLAYCONFIG_MODE_INFO_0 {
            fn default() -> Self {
                unsafe { core::mem::zeroed() }
            }
        }
        pub type DISPLAYCONFIG_MODE_INFO_TYPE = i32;
        pub const DISPLAYCONFIG_OUTPUT_TECHNOLOGY_COMPONENT_VIDEO: DISPLAYCONFIG_VIDEO_OUTPUT_TECHNOLOGY = 3;
        pub const DISPLAYCONFIG_OUTPUT_TECHNOLOGY_COMPOSITE_VIDEO: DISPLAYCONFIG_VIDEO_OUTPUT_TECHNOLOGY = 2;
        pub const DISPLAYCONFIG_OUTPUT_TECHNOLOGY_DISPLAYPORT_EMBEDDED: DISPLAYCONFIG_VIDEO_OUTPUT_TECHNOLOGY = 11;
        pub const DISPLAYCONFIG_OUTPUT_TECHNOLOGY_DISPLAYPORT_EXTERNAL: DISPLAYCONFIG_VIDEO_OUTPUT_TECHNOLOGY = 10;
        pub const DISPLAYCONFIG_OUTPUT_TECHNOLOGY_DISPLAYPORT_USB_TUNNEL: DISPLAYCONFIG_VIDEO_OUTPUT_TECHNOLOGY = 18;
        pub const DISPLAYCONFIG_OUTPUT_TECHNOLOGY_DVI: DISPLAYCONFIG_VIDEO_OUTPUT_TECHNOLOGY = 4;
        pub const DISPLAYCONFIG_OUTPUT_TECHNOLOGY_D_JPN: DISPLAYCONFIG_VIDEO_OUTPUT_TECHNOLOGY = 8;
        pub const DISPLAYCONFIG_OUTPUT_TECHNOLOGY_FORCE_UINT32: DISPLAYCONFIG_VIDEO_OUTPUT_TECHNOLOGY = -1;
        pub const DISPLAYCONFIG_OUTPUT_TECHNOLOGY_HD15: DISPLAYCONFIG_VIDEO_OUTPUT_TECHNOLOGY = 0;
        pub const DISPLAYCONFIG_OUTPUT_TECHNOLOGY_HDMI: DISPLAYCONFIG_VIDEO_OUTPUT_TECHNOLOGY = 5;
        pub const DISPLAYCONFIG_OUTPUT_TECHNOLOGY_INDIRECT_VIRTUAL: DISPLAYCONFIG_VIDEO_OUTPUT_TECHNOLOGY = 17;
        pub const DISPLAYCONFIG_OUTPUT_TECHNOLOGY_INDIRECT_WIRED: DISPLAYCONFIG_VIDEO_OUTPUT_TECHNOLOGY = 16;
        pub const DISPLAYCONFIG_OUTPUT_TECHNOLOGY_INTERNAL: DISPLAYCONFIG_VIDEO_OUTPUT_TECHNOLOGY = -2147483648;
        pub const DISPLAYCONFIG_OUTPUT_TECHNOLOGY_LVDS: DISPLAYCONFIG_VIDEO_OUTPUT_TECHNOLOGY = 6;
        pub const DISPLAYCONFIG_OUTPUT_TECHNOLOGY_MIRACAST: DISPLAYCONFIG_VIDEO_OUTPUT_TECHNOLOGY = 15;
        pub const DISPLAYCONFIG_OUTPUT_TECHNOLOGY_OTHER: DISPLAYCONFIG_VIDEO_OUTPUT_TECHNOLOGY = -1;
        pub const DISPLAYCONFIG_OUTPUT_TECHNOLOGY_SDI: DISPLAYCONFIG_VIDEO_OUTPUT_TECHNOLOGY = 9;
        pub const DISPLAYCONFIG_OUTPUT_TECHNOLOGY_SDTVDONGLE: DISPLAYCONFIG_VIDEO_OUTPUT_TECHNOLOGY = 14;
        pub const DISPLAYCONFIG_OUTPUT_TECHNOLOGY_SVIDEO: DISPLAYCONFIG_VIDEO_OUTPUT_TECHNOLOGY = 1;
        pub const DISPLAYCONFIG_OUTPUT_TECHNOLOGY_UDI_EMBEDDED: DISPLAYCONFIG_VIDEO_OUTPUT_TECHNOLOGY = 13;
        pub const DISPLAYCONFIG_OUTPUT_TECHNOLOGY_UDI_EXTERNAL: DISPLAYCONFIG_VIDEO_OUTPUT_TECHNOLOGY = 12;
        #[repr(C)]
        #[derive(Clone, Copy)]
        pub struct DISPLAYCONFIG_PATH_INFO {
            pub sourceInfo: DISPLAYCONFIG_PATH_SOURCE_INFO,
            pub targetInfo: DISPLAYCONFIG_PATH_TARGET_INFO,
            pub flags: UINT32,
        }
        impl Default for DISPLAYCONFIG_PATH_INFO {
            fn default() -> Self {
                unsafe { core::mem::zeroed() }
            }
        }
        #[repr(C)]
        #[derive(Clone, Copy)]
        pub struct DISPLAYCONFIG_PATH_SOURCE_INFO {
            pub adapterId: LUID,
            pub id: UINT32,
            pub Anonymous: DISPLAYCONFIG_PATH_SOURCE_INFO_0,
            pub statusFlags: UINT32,
        }
        impl Default for DISPLAYCONFIG_PATH_SOURCE_INFO {
            fn default() -> Self {
                unsafe { core::mem::zeroed() }
            }
        }
        #[repr(C)]
        #[derive(Clone, Copy)]
        pub union DISPLAYCONFIG_PATH_SOURCE_INFO_0 {
            pub modeInfoIdx: UINT32,
            pub Anonymous: DISPLAYCONFIG_PATH_SOURCE_INFO_0_0,
        }
        impl Default for DISPLAYCONFIG_PATH_SOURCE_INFO_0 {
            fn default() -> Self {
                unsafe { core::mem::zeroed() }
            }
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct DISPLAYCONFIG_PATH_SOURCE_INFO_0_0 {
            pub _bitfield: u32,
        }
        impl DISPLAYCONFIG_PATH_SOURCE_INFO_0_0 {
            pub fn cloneGroupId(&self) -> UINT32 {
                (self._bitfield) & 65535
            }
            pub fn set_cloneGroupId(&mut self, value: UINT32) {
                self._bitfield = (self._bitfield & !65535) | (value & 65535);
            }
            pub fn sourceModeInfoIdx(&self) -> UINT32 {
                self._bitfield >> 16
            }
            pub fn set_sourceModeInfoIdx(&mut self, value: UINT32) {
                self._bitfield = (self._bitfield & !(65535 << 16)) | ((value & 65535) << 16);
            }
        }
        #[repr(C)]
        #[derive(Clone, Copy)]
        pub struct DISPLAYCONFIG_PATH_TARGET_INFO {
            pub adapterId: LUID,
            pub id: UINT32,
            pub Anonymous: DISPLAYCONFIG_PATH_TARGET_INFO_0,
            pub outputTechnology: DISPLAYCONFIG_VIDEO_OUTPUT_TECHNOLOGY,
            pub rotation: DISPLAYCONFIG_ROTATION,
            pub scaling: DISPLAYCONFIG_SCALING,
            pub refreshRate: DISPLAYCONFIG_RATIONAL,
            pub scanLineOrdering: DISPLAYCONFIG_SCANLINE_ORDERING,
            pub targetAvailable: windows_core::BOOL,
            pub statusFlags: UINT32,
        }
        impl Default for DISPLAYCONFIG_PATH_TARGET_INFO {
            fn default() -> Self {
                unsafe { core::mem::zeroed() }
            }
        }
        #[repr(C)]
        #[derive(Clone, Copy)]
        pub union DISPLAYCONFIG_PATH_TARGET_INFO_0 {
            pub modeInfoIdx: UINT32,
            pub Anonymous: DISPLAYCONFIG_PATH_TARGET_INFO_0_0,
        }
        impl Default for DISPLAYCONFIG_PATH_TARGET_INFO_0 {
            fn default() -> Self {
                unsafe { core::mem::zeroed() }
            }
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct DISPLAYCONFIG_PATH_TARGET_INFO_0_0 {
            pub _bitfield: u32,
        }
        impl DISPLAYCONFIG_PATH_TARGET_INFO_0_0 {
            pub fn desktopModeInfoIdx(&self) -> UINT32 {
                (self._bitfield) & 65535
            }
            pub fn set_desktopModeInfoIdx(&mut self, value: UINT32) {
                self._bitfield = (self._bitfield & !65535) | (value & 65535);
            }
            pub fn targetModeInfoIdx(&self) -> UINT32 {
                self._bitfield >> 16
            }
            pub fn set_targetModeInfoIdx(&mut self, value: UINT32) {
                self._bitfield = (self._bitfield & !(65535 << 16)) | ((value & 65535) << 16);
            }
        }
        pub type DISPLAYCONFIG_PIXELFORMAT = i32;
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct DISPLAYCONFIG_RATIONAL {
            pub Numerator: UINT32,
            pub Denominator: UINT32,
        }
        pub type DISPLAYCONFIG_ROTATION = i32;
        pub type DISPLAYCONFIG_SCALING = i32;
        pub type DISPLAYCONFIG_SCANLINE_ORDERING = i32;
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub struct DISPLAYCONFIG_SOURCE_DEVICE_NAME {
            pub header: DISPLAYCONFIG_DEVICE_INFO_HEADER,
            pub viewGdiDeviceName: [WCHAR; 32],
        }
        impl Default for DISPLAYCONFIG_SOURCE_DEVICE_NAME {
            fn default() -> Self {
                unsafe { core::mem::zeroed() }
            }
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct DISPLAYCONFIG_SOURCE_MODE {
            pub width: UINT32,
            pub height: UINT32,
            pub pixelFormat: DISPLAYCONFIG_PIXELFORMAT,
            pub position: POINTL,
        }
        #[repr(C)]
        #[derive(Clone, Copy)]
        pub struct DISPLAYCONFIG_TARGET_DEVICE_NAME {
            pub header: DISPLAYCONFIG_DEVICE_INFO_HEADER,
            pub flags: DISPLAYCONFIG_TARGET_DEVICE_NAME_FLAGS,
            pub outputTechnology: DISPLAYCONFIG_VIDEO_OUTPUT_TECHNOLOGY,
            pub edidManufactureId: UINT16,
            pub edidProductCodeId: UINT16,
            pub connectorInstance: UINT32,
            pub monitorFriendlyDeviceName: [WCHAR; 64],
            pub monitorDevicePath: [WCHAR; 128],
        }
        impl Default for DISPLAYCONFIG_TARGET_DEVICE_NAME {
            fn default() -> Self {
                unsafe { core::mem::zeroed() }
            }
        }
        #[repr(C)]
        #[derive(Clone, Copy)]
        pub struct DISPLAYCONFIG_TARGET_DEVICE_NAME_FLAGS {
            pub Anonymous: DISPLAYCONFIG_TARGET_DEVICE_NAME_FLAGS_0,
        }
        impl Default for DISPLAYCONFIG_TARGET_DEVICE_NAME_FLAGS {
            fn default() -> Self {
                unsafe { core::mem::zeroed() }
            }
        }
        #[repr(C)]
        #[derive(Clone, Copy)]
        pub union DISPLAYCONFIG_TARGET_DEVICE_NAME_FLAGS_0 {
            pub Anonymous: DISPLAYCONFIG_TARGET_DEVICE_NAME_FLAGS_0_0,
            pub value: UINT32,
        }
        impl Default for DISPLAYCONFIG_TARGET_DEVICE_NAME_FLAGS_0 {
            fn default() -> Self {
                unsafe { core::mem::zeroed() }
            }
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct DISPLAYCONFIG_TARGET_DEVICE_NAME_FLAGS_0_0 {
            pub _bitfield: u32,
        }
        impl DISPLAYCONFIG_TARGET_DEVICE_NAME_FLAGS_0_0 {
            pub fn friendlyNameFromEdid(&self) -> UINT32 {
                (self._bitfield) & 1
            }
            pub fn set_friendlyNameFromEdid(&mut self, value: UINT32) {
                self._bitfield = (self._bitfield & !1) | (value & 1);
            }
            pub fn friendlyNameForced(&self) -> UINT32 {
                (self._bitfield >> 1) & 1
            }
            pub fn set_friendlyNameForced(&mut self, value: UINT32) {
                self._bitfield = (self._bitfield & !(1 << 1)) | ((value & 1) << 1);
            }
            pub fn edidIdsValid(&self) -> UINT32 {
                (self._bitfield >> 2) & 1
            }
            pub fn set_edidIdsValid(&mut self, value: UINT32) {
                self._bitfield = (self._bitfield & !(1 << 2)) | ((value & 1) << 2);
            }
            pub fn reserved(&self) -> UINT32 {
                self._bitfield >> 3
            }
            pub fn set_reserved(&mut self, value: UINT32) {
                self._bitfield = (self._bitfield & !(536870911 << 3)) | ((value & 536870911) << 3);
            }
        }
        #[repr(C)]
        #[derive(Clone, Copy)]
        pub struct DISPLAYCONFIG_TARGET_MODE {
            pub targetVideoSignalInfo: DISPLAYCONFIG_VIDEO_SIGNAL_INFO,
        }
        impl Default for DISPLAYCONFIG_TARGET_MODE {
            fn default() -> Self {
                unsafe { core::mem::zeroed() }
            }
        }
        pub type DISPLAYCONFIG_TOPOLOGY_ID = i32;
        pub type DISPLAYCONFIG_VIDEO_OUTPUT_TECHNOLOGY = i32;
        #[repr(C)]
        #[derive(Clone, Copy)]
        pub struct DISPLAYCONFIG_VIDEO_SIGNAL_INFO {
            pub pixelRate: UINT64,
            pub hSyncFreq: DISPLAYCONFIG_RATIONAL,
            pub vSyncFreq: DISPLAYCONFIG_RATIONAL,
            pub activeSize: DISPLAYCONFIG_2DREGION,
            pub totalSize: DISPLAYCONFIG_2DREGION,
            pub Anonymous: DISPLAYCONFIG_VIDEO_SIGNAL_INFO_0,
            pub scanLineOrdering: DISPLAYCONFIG_SCANLINE_ORDERING,
        }
        impl Default for DISPLAYCONFIG_VIDEO_SIGNAL_INFO {
            fn default() -> Self {
                unsafe { core::mem::zeroed() }
            }
        }
        #[repr(C)]
        #[derive(Clone, Copy)]
        pub union DISPLAYCONFIG_VIDEO_SIGNAL_INFO_0 {
            pub AdditionalSignalInfo: DISPLAYCONFIG_VIDEO_SIGNAL_INFO_0_0,
            pub videoStandard: UINT32,
        }
        impl Default for DISPLAYCONFIG_VIDEO_SIGNAL_INFO_0 {
            fn default() -> Self {
                unsafe { core::mem::zeroed() }
            }
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct DISPLAYCONFIG_VIDEO_SIGNAL_INFO_0_0 {
            pub _bitfield: u32,
        }
        impl DISPLAYCONFIG_VIDEO_SIGNAL_INFO_0_0 {
            pub fn videoStandard(&self) -> UINT32 {
                (self._bitfield) & 65535
            }
            pub fn set_videoStandard(&mut self, value: UINT32) {
                self._bitfield = (self._bitfield & !65535) | (value & 65535);
            }
            pub fn vSyncFreqDivider(&self) -> UINT32 {
                (self._bitfield >> 16) & 63
            }
            pub fn set_vSyncFreqDivider(&mut self, value: UINT32) {
                self._bitfield = (self._bitfield & !(63 << 16)) | ((value & 63) << 16);
            }
            pub fn reserved(&self) -> UINT32 {
                self._bitfield >> 22
            }
            pub fn set_reserved(&mut self, value: UINT32) {
                self._bitfield = (self._bitfield & !(1023 << 22)) | ((value & 1023) << 22);
            }
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub struct DISPLAY_DEVICEW {
            pub cb: DWORD,
            pub DeviceName: [WCHAR; 32],
            pub DeviceString: [WCHAR; 128],
            pub StateFlags: DWORD,
            pub DeviceID: [WCHAR; 128],
            pub DeviceKey: [WCHAR; 128],
        }
        impl Default for DISPLAY_DEVICEW {
            fn default() -> Self {
                unsafe { core::mem::zeroed() }
            }
        }
        pub type DPI_AWARENESS_CONTEXT = *mut DPI_AWARENESS_CONTEXT__;
        pub const DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2: DPI_AWARENESS_CONTEXT = -4 as _;
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct DPI_AWARENESS_CONTEXT__ {
            pub unused: i32,
        }
        pub const DQTAT_COM_NONE: DISPATCHERQUEUE_THREAD_APARTMENTTYPE = 0;
        pub const DQTYPE_THREAD_CURRENT: DISPATCHERQUEUE_THREAD_TYPE = 2;
        pub const DWMWA_EXTENDED_FRAME_BOUNDS: DWMWINDOWATTRIBUTE = 9;
        pub type DWMWINDOWATTRIBUTE = i32;
        pub type DWORD = u32;
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub struct DXGI_ADAPTER_DESC {
            pub Description: [WCHAR; 128],
            pub VendorId: UINT,
            pub DeviceId: UINT,
            pub SubSysId: UINT,
            pub Revision: UINT,
            pub DedicatedVideoMemory: SIZE_T,
            pub DedicatedSystemMemory: SIZE_T,
            pub SharedSystemMemory: SIZE_T,
            pub AdapterLuid: LUID,
        }
        impl Default for DXGI_ADAPTER_DESC {
            fn default() -> Self {
                unsafe { core::mem::zeroed() }
            }
        }
        pub type DXGI_COLOR_SPACE_TYPE = i32;
        pub const DXGI_ERROR_ACCESS_LOST: windows_core::HRESULT = windows_core::HRESULT(0x887A0026_u32 as _);
        pub const DXGI_ERROR_NOT_FOUND: windows_core::HRESULT = windows_core::HRESULT(0x887A0002_u32 as _);
        pub const DXGI_ERROR_WAIT_TIMEOUT: windows_core::HRESULT = windows_core::HRESULT(0x887A0027_u32 as _);
        pub type DXGI_FORMAT = i32;
        pub const DXGI_FORMAT_420_OPAQUE: DXGI_FORMAT = 106;
        pub const DXGI_FORMAT_A4B4G4R4_UNORM: DXGI_FORMAT = 191;
        pub const DXGI_FORMAT_A8P8: DXGI_FORMAT = 114;
        pub const DXGI_FORMAT_A8_UNORM: DXGI_FORMAT = 65;
        pub const DXGI_FORMAT_AI44: DXGI_FORMAT = 111;
        pub const DXGI_FORMAT_AYUV: DXGI_FORMAT = 100;
        pub const DXGI_FORMAT_B4G4R4A4_UNORM: DXGI_FORMAT = 115;
        pub const DXGI_FORMAT_B5G5R5A1_UNORM: DXGI_FORMAT = 86;
        pub const DXGI_FORMAT_B5G6R5_UNORM: DXGI_FORMAT = 85;
        pub const DXGI_FORMAT_B8G8R8A8_TYPELESS: DXGI_FORMAT = 90;
        pub const DXGI_FORMAT_B8G8R8A8_UNORM: DXGI_FORMAT = 87;
        pub const DXGI_FORMAT_B8G8R8A8_UNORM_SRGB: DXGI_FORMAT = 91;
        pub const DXGI_FORMAT_B8G8R8X8_TYPELESS: DXGI_FORMAT = 92;
        pub const DXGI_FORMAT_B8G8R8X8_UNORM: DXGI_FORMAT = 88;
        pub const DXGI_FORMAT_B8G8R8X8_UNORM_SRGB: DXGI_FORMAT = 93;
        pub const DXGI_FORMAT_BC1_TYPELESS: DXGI_FORMAT = 70;
        pub const DXGI_FORMAT_BC1_UNORM: DXGI_FORMAT = 71;
        pub const DXGI_FORMAT_BC1_UNORM_SRGB: DXGI_FORMAT = 72;
        pub const DXGI_FORMAT_BC2_TYPELESS: DXGI_FORMAT = 73;
        pub const DXGI_FORMAT_BC2_UNORM: DXGI_FORMAT = 74;
        pub const DXGI_FORMAT_BC2_UNORM_SRGB: DXGI_FORMAT = 75;
        pub const DXGI_FORMAT_BC3_TYPELESS: DXGI_FORMAT = 76;
        pub const DXGI_FORMAT_BC3_UNORM: DXGI_FORMAT = 77;
        pub const DXGI_FORMAT_BC3_UNORM_SRGB: DXGI_FORMAT = 78;
        pub const DXGI_FORMAT_BC4_SNORM: DXGI_FORMAT = 81;
        pub const DXGI_FORMAT_BC4_TYPELESS: DXGI_FORMAT = 79;
        pub const DXGI_FORMAT_BC4_UNORM: DXGI_FORMAT = 80;
        pub const DXGI_FORMAT_BC5_SNORM: DXGI_FORMAT = 84;
        pub const DXGI_FORMAT_BC5_TYPELESS: DXGI_FORMAT = 82;
        pub const DXGI_FORMAT_BC5_UNORM: DXGI_FORMAT = 83;
        pub const DXGI_FORMAT_BC6H_SF16: DXGI_FORMAT = 96;
        pub const DXGI_FORMAT_BC6H_TYPELESS: DXGI_FORMAT = 94;
        pub const DXGI_FORMAT_BC6H_UF16: DXGI_FORMAT = 95;
        pub const DXGI_FORMAT_BC7_TYPELESS: DXGI_FORMAT = 97;
        pub const DXGI_FORMAT_BC7_UNORM: DXGI_FORMAT = 98;
        pub const DXGI_FORMAT_BC7_UNORM_SRGB: DXGI_FORMAT = 99;
        pub const DXGI_FORMAT_D16_UNORM: DXGI_FORMAT = 55;
        pub const DXGI_FORMAT_D24_UNORM_S8_UINT: DXGI_FORMAT = 45;
        pub const DXGI_FORMAT_D32_FLOAT: DXGI_FORMAT = 40;
        pub const DXGI_FORMAT_D32_FLOAT_S8X24_UINT: DXGI_FORMAT = 20;
        pub const DXGI_FORMAT_FORCE_UINT: DXGI_FORMAT = -1;
        pub const DXGI_FORMAT_G8R8_G8B8_UNORM: DXGI_FORMAT = 69;
        pub const DXGI_FORMAT_IA44: DXGI_FORMAT = 112;
        pub const DXGI_FORMAT_NV11: DXGI_FORMAT = 110;
        pub const DXGI_FORMAT_NV12: DXGI_FORMAT = 103;
        pub const DXGI_FORMAT_P010: DXGI_FORMAT = 104;
        pub const DXGI_FORMAT_P016: DXGI_FORMAT = 105;
        pub const DXGI_FORMAT_P208: DXGI_FORMAT = 130;
        pub const DXGI_FORMAT_P8: DXGI_FORMAT = 113;
        pub const DXGI_FORMAT_R10G10B10A2_TYPELESS: DXGI_FORMAT = 23;
        pub const DXGI_FORMAT_R10G10B10A2_UINT: DXGI_FORMAT = 25;
        pub const DXGI_FORMAT_R10G10B10A2_UNORM: DXGI_FORMAT = 24;
        pub const DXGI_FORMAT_R10G10B10_XR_BIAS_A2_UNORM: DXGI_FORMAT = 89;
        pub const DXGI_FORMAT_R11G11B10_FLOAT: DXGI_FORMAT = 26;
        pub const DXGI_FORMAT_R16G16B16A16_FLOAT: DXGI_FORMAT = 10;
        pub const DXGI_FORMAT_R16G16B16A16_SINT: DXGI_FORMAT = 14;
        pub const DXGI_FORMAT_R16G16B16A16_SNORM: DXGI_FORMAT = 13;
        pub const DXGI_FORMAT_R16G16B16A16_TYPELESS: DXGI_FORMAT = 9;
        pub const DXGI_FORMAT_R16G16B16A16_UINT: DXGI_FORMAT = 12;
        pub const DXGI_FORMAT_R16G16B16A16_UNORM: DXGI_FORMAT = 11;
        pub const DXGI_FORMAT_R16G16_FLOAT: DXGI_FORMAT = 34;
        pub const DXGI_FORMAT_R16G16_SINT: DXGI_FORMAT = 38;
        pub const DXGI_FORMAT_R16G16_SNORM: DXGI_FORMAT = 37;
        pub const DXGI_FORMAT_R16G16_TYPELESS: DXGI_FORMAT = 33;
        pub const DXGI_FORMAT_R16G16_UINT: DXGI_FORMAT = 36;
        pub const DXGI_FORMAT_R16G16_UNORM: DXGI_FORMAT = 35;
        pub const DXGI_FORMAT_R16_FLOAT: DXGI_FORMAT = 54;
        pub const DXGI_FORMAT_R16_SINT: DXGI_FORMAT = 59;
        pub const DXGI_FORMAT_R16_SNORM: DXGI_FORMAT = 58;
        pub const DXGI_FORMAT_R16_TYPELESS: DXGI_FORMAT = 53;
        pub const DXGI_FORMAT_R16_UINT: DXGI_FORMAT = 57;
        pub const DXGI_FORMAT_R16_UNORM: DXGI_FORMAT = 56;
        pub const DXGI_FORMAT_R1_UNORM: DXGI_FORMAT = 66;
        pub const DXGI_FORMAT_R24G8_TYPELESS: DXGI_FORMAT = 44;
        pub const DXGI_FORMAT_R24_UNORM_X8_TYPELESS: DXGI_FORMAT = 46;
        pub const DXGI_FORMAT_R32G32B32A32_FLOAT: DXGI_FORMAT = 2;
        pub const DXGI_FORMAT_R32G32B32A32_SINT: DXGI_FORMAT = 4;
        pub const DXGI_FORMAT_R32G32B32A32_TYPELESS: DXGI_FORMAT = 1;
        pub const DXGI_FORMAT_R32G32B32A32_UINT: DXGI_FORMAT = 3;
        pub const DXGI_FORMAT_R32G32B32_FLOAT: DXGI_FORMAT = 6;
        pub const DXGI_FORMAT_R32G32B32_SINT: DXGI_FORMAT = 8;
        pub const DXGI_FORMAT_R32G32B32_TYPELESS: DXGI_FORMAT = 5;
        pub const DXGI_FORMAT_R32G32B32_UINT: DXGI_FORMAT = 7;
        pub const DXGI_FORMAT_R32G32_FLOAT: DXGI_FORMAT = 16;
        pub const DXGI_FORMAT_R32G32_SINT: DXGI_FORMAT = 18;
        pub const DXGI_FORMAT_R32G32_TYPELESS: DXGI_FORMAT = 15;
        pub const DXGI_FORMAT_R32G32_UINT: DXGI_FORMAT = 17;
        pub const DXGI_FORMAT_R32G8X24_TYPELESS: DXGI_FORMAT = 19;
        pub const DXGI_FORMAT_R32_FLOAT: DXGI_FORMAT = 41;
        pub const DXGI_FORMAT_R32_FLOAT_X8X24_TYPELESS: DXGI_FORMAT = 21;
        pub const DXGI_FORMAT_R32_SINT: DXGI_FORMAT = 43;
        pub const DXGI_FORMAT_R32_TYPELESS: DXGI_FORMAT = 39;
        pub const DXGI_FORMAT_R32_UINT: DXGI_FORMAT = 42;
        pub const DXGI_FORMAT_R8G8B8A8_SINT: DXGI_FORMAT = 32;
        pub const DXGI_FORMAT_R8G8B8A8_SNORM: DXGI_FORMAT = 31;
        pub const DXGI_FORMAT_R8G8B8A8_TYPELESS: DXGI_FORMAT = 27;
        pub const DXGI_FORMAT_R8G8B8A8_UINT: DXGI_FORMAT = 30;
        pub const DXGI_FORMAT_R8G8B8A8_UNORM: DXGI_FORMAT = 28;
        pub const DXGI_FORMAT_R8G8B8A8_UNORM_SRGB: DXGI_FORMAT = 29;
        pub const DXGI_FORMAT_R8G8_B8G8_UNORM: DXGI_FORMAT = 68;
        pub const DXGI_FORMAT_R8G8_SINT: DXGI_FORMAT = 52;
        pub const DXGI_FORMAT_R8G8_SNORM: DXGI_FORMAT = 51;
        pub const DXGI_FORMAT_R8G8_TYPELESS: DXGI_FORMAT = 48;
        pub const DXGI_FORMAT_R8G8_UINT: DXGI_FORMAT = 50;
        pub const DXGI_FORMAT_R8G8_UNORM: DXGI_FORMAT = 49;
        pub const DXGI_FORMAT_R8_SINT: DXGI_FORMAT = 64;
        pub const DXGI_FORMAT_R8_SNORM: DXGI_FORMAT = 63;
        pub const DXGI_FORMAT_R8_TYPELESS: DXGI_FORMAT = 60;
        pub const DXGI_FORMAT_R8_UINT: DXGI_FORMAT = 62;
        pub const DXGI_FORMAT_R8_UNORM: DXGI_FORMAT = 61;
        pub const DXGI_FORMAT_R9G9B9E5_SHAREDEXP: DXGI_FORMAT = 67;
        pub const DXGI_FORMAT_SAMPLER_FEEDBACK_MIN_MIP_OPAQUE: DXGI_FORMAT = 189;
        pub const DXGI_FORMAT_SAMPLER_FEEDBACK_MIP_REGION_USED_OPAQUE: DXGI_FORMAT = 190;
        pub const DXGI_FORMAT_UNKNOWN: DXGI_FORMAT = 0;
        pub const DXGI_FORMAT_V208: DXGI_FORMAT = 131;
        pub const DXGI_FORMAT_V408: DXGI_FORMAT = 132;
        pub const DXGI_FORMAT_X24_TYPELESS_G8_UINT: DXGI_FORMAT = 47;
        pub const DXGI_FORMAT_X32_TYPELESS_G8X24_UINT: DXGI_FORMAT = 22;
        pub const DXGI_FORMAT_Y210: DXGI_FORMAT = 108;
        pub const DXGI_FORMAT_Y216: DXGI_FORMAT = 109;
        pub const DXGI_FORMAT_Y410: DXGI_FORMAT = 101;
        pub const DXGI_FORMAT_Y416: DXGI_FORMAT = 102;
        pub const DXGI_FORMAT_YUY2: DXGI_FORMAT = 107;
        #[repr(C)]
        #[derive(Clone, Copy)]
        pub struct DXGI_FRAME_STATISTICS {
            pub PresentCount: UINT,
            pub PresentRefreshCount: UINT,
            pub SyncRefreshCount: UINT,
            pub SyncQPCTime: LARGE_INTEGER,
            pub SyncGPUTime: LARGE_INTEGER,
        }
        impl Default for DXGI_FRAME_STATISTICS {
            fn default() -> Self {
                unsafe { core::mem::zeroed() }
            }
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub struct DXGI_GAMMA_CONTROL {
            pub Scale: DXGI_RGB,
            pub Offset: DXGI_RGB,
            pub GammaCurve: [DXGI_RGB; 1025],
        }
        impl Default for DXGI_GAMMA_CONTROL {
            fn default() -> Self {
                unsafe { core::mem::zeroed() }
            }
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub struct DXGI_GAMMA_CONTROL_CAPABILITIES {
            pub ScaleAndOffsetSupported: windows_core::BOOL,
            pub MaxConvertedValue: f32,
            pub MinConvertedValue: f32,
            pub NumGammaControlPoints: UINT,
            pub ControlPointPositions: [f32; 1025],
        }
        impl Default for DXGI_GAMMA_CONTROL_CAPABILITIES {
            fn default() -> Self {
                unsafe { core::mem::zeroed() }
            }
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub struct DXGI_MAPPED_RECT {
            pub Pitch: INT,
            pub pBits: *mut BYTE,
        }
        impl Default for DXGI_MAPPED_RECT {
            fn default() -> Self {
                unsafe { core::mem::zeroed() }
            }
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct DXGI_MODE_DESC {
            pub Width: UINT,
            pub Height: UINT,
            pub RefreshRate: DXGI_RATIONAL,
            pub Format: DXGI_FORMAT,
            pub ScanlineOrdering: DXGI_MODE_SCANLINE_ORDER,
            pub Scaling: DXGI_MODE_SCALING,
        }
        pub type DXGI_MODE_ROTATION = i32;
        pub type DXGI_MODE_SCALING = i32;
        pub type DXGI_MODE_SCANLINE_ORDER = i32;
        pub type DXGI_OFFER_RESOURCE_PRIORITY = i32;
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct DXGI_OUTDUPL_DESC {
            pub ModeDesc: DXGI_MODE_DESC,
            pub Rotation: DXGI_MODE_ROTATION,
            pub DesktopImageInSystemMemory: windows_core::BOOL,
        }
        #[repr(C)]
        #[derive(Clone, Copy)]
        pub struct DXGI_OUTDUPL_FRAME_INFO {
            pub LastPresentTime: LARGE_INTEGER,
            pub LastMouseUpdateTime: LARGE_INTEGER,
            pub AccumulatedFrames: UINT,
            pub RectsCoalesced: windows_core::BOOL,
            pub ProtectedContentMaskedOut: windows_core::BOOL,
            pub PointerPosition: DXGI_OUTDUPL_POINTER_POSITION,
            pub TotalMetadataBufferSize: UINT,
            pub PointerShapeBufferSize: UINT,
        }
        impl Default for DXGI_OUTDUPL_FRAME_INFO {
            fn default() -> Self {
                unsafe { core::mem::zeroed() }
            }
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct DXGI_OUTDUPL_MOVE_RECT {
            pub SourcePoint: POINT,
            pub DestinationRect: RECT,
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct DXGI_OUTDUPL_POINTER_POSITION {
            pub Position: POINT,
            pub Visible: windows_core::BOOL,
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct DXGI_OUTDUPL_POINTER_SHAPE_INFO {
            pub Type: UINT,
            pub Width: UINT,
            pub Height: UINT,
            pub Pitch: UINT,
            pub HotSpot: POINT,
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub struct DXGI_OUTPUT_DESC {
            pub DeviceName: [WCHAR; 32],
            pub DesktopCoordinates: RECT,
            pub AttachedToDesktop: windows_core::BOOL,
            pub Rotation: DXGI_MODE_ROTATION,
            pub Monitor: HMONITOR,
        }
        impl Default for DXGI_OUTPUT_DESC {
            fn default() -> Self {
                unsafe { core::mem::zeroed() }
            }
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub struct DXGI_OUTPUT_DESC1 {
            pub DeviceName: [WCHAR; 32],
            pub DesktopCoordinates: RECT,
            pub AttachedToDesktop: windows_core::BOOL,
            pub Rotation: DXGI_MODE_ROTATION,
            pub Monitor: HMONITOR,
            pub BitsPerColor: UINT,
            pub ColorSpace: DXGI_COLOR_SPACE_TYPE,
            pub RedPrimary: [FLOAT; 2],
            pub GreenPrimary: [FLOAT; 2],
            pub BluePrimary: [FLOAT; 2],
            pub WhitePoint: [FLOAT; 2],
            pub MinLuminance: FLOAT,
            pub MaxLuminance: FLOAT,
            pub MaxFullFrameLuminance: FLOAT,
        }
        impl Default for DXGI_OUTPUT_DESC1 {
            fn default() -> Self {
                unsafe { core::mem::zeroed() }
            }
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct DXGI_RATIONAL {
            pub Numerator: UINT,
            pub Denominator: UINT,
        }
        pub type DXGI_RECLAIM_RESOURCE_RESULTS = i32;
        pub type DXGI_RESIDENCY = i32;
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, PartialEq)]
        pub struct DXGI_RGB {
            pub Red: f32,
            pub Green: f32,
            pub Blue: f32,
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct DXGI_SAMPLE_DESC {
            pub Count: UINT,
            pub Quality: UINT,
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub struct DXGI_SHARED_RESOURCE {
            pub Handle: HANDLE,
        }
        impl Default for DXGI_SHARED_RESOURCE {
            fn default() -> Self {
                unsafe { core::mem::zeroed() }
            }
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct DXGI_SURFACE_DESC {
            pub Width: UINT,
            pub Height: UINT,
            pub Format: DXGI_FORMAT,
            pub SampleDesc: DXGI_SAMPLE_DESC,
        }
        pub type DXGI_USAGE = u32;
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct DispatcherQueueOptions {
            pub dwSize: DWORD,
            pub threadType: DISPATCHERQUEUE_THREAD_TYPE,
            pub apartmentType: DISPATCHERQUEUE_THREAD_APARTMENTTYPE,
        }
        pub const ENUM_CURRENT_SETTINGS: DWORD = 4294967295;
        pub const ERROR_CLASS_ALREADY_EXISTS: i32 = 1410;
        pub const ERROR_INVALID_THREAD_ID: i32 = 1444;
        pub const E_ACCESSDENIED: windows_core::HRESULT = windows_core::HRESULT(0x80070005_u32 as _);
        pub type FLOAT = f32;
        pub const GWL_EXSTYLE: i32 = -20;
        pub const GWL_STYLE: i32 = -16;
        pub type HANDLE = *mut core::ffi::c_void;
        pub type HBRUSH = *mut HBRUSH__;
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct HBRUSH__ {
            pub unused: i32,
        }
        pub type HCURSOR = *mut HICON__;
        pub type HDC = *mut HDC__;
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct HDC__ {
            pub unused: i32,
        }
        pub type HICON = *mut HICON__;
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct HICON__ {
            pub unused: i32,
        }
        pub type HINSTANCE = *mut HINSTANCE__;
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct HINSTANCE__ {
            pub unused: i32,
        }
        pub type HMENU = *mut HMENU__;
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct HMENU__ {
            pub unused: i32,
        }
        pub type HMODULE = *mut HINSTANCE__;
        pub type HMONITOR = *mut HMONITOR__;
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct HMONITOR__ {
            pub unused: i32,
        }
        pub type HWND = *mut HWND__;
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct HWND__ {
            pub unused: i32,
        }
        windows_core::imp::define_interface!(
            ID3D11Asynchronous,
            ID3D11Asynchronous_Vtbl,
            0x4b35d0cd_1e15_4258_9c98_1b1333f6dd3b
        );
        impl core::ops::Deref for ID3D11Asynchronous {
            type Target = ID3D11DeviceChild;
            fn deref(&self) -> &Self::Target {
                unsafe { core::mem::transmute(self) }
            }
        }
        windows_core::imp::interface_hierarchy!(ID3D11Asynchronous, windows_core::IUnknown, ID3D11DeviceChild);
        #[repr(C)]
        pub struct ID3D11Asynchronous_Vtbl {
            pub base__: ID3D11DeviceChild_Vtbl,
            GetDataSize: usize,
        }
        windows_core::imp::define_interface!(
            ID3D11BlendState,
            ID3D11BlendState_Vtbl,
            0x75b68faa_347d_4159_8f45_a0640f01cd9a
        );
        impl core::ops::Deref for ID3D11BlendState {
            type Target = ID3D11DeviceChild;
            fn deref(&self) -> &Self::Target {
                unsafe { core::mem::transmute(self) }
            }
        }
        windows_core::imp::interface_hierarchy!(ID3D11BlendState, windows_core::IUnknown, ID3D11DeviceChild);
        #[repr(C)]
        pub struct ID3D11BlendState_Vtbl {
            pub base__: ID3D11DeviceChild_Vtbl,
            GetDesc: usize,
        }
        windows_core::imp::define_interface!(ID3D11Buffer, ID3D11Buffer_Vtbl, 0x48570b85_d1ee_4fcd_a250_eb350722b037);
        impl core::ops::Deref for ID3D11Buffer {
            type Target = ID3D11Resource;
            fn deref(&self) -> &Self::Target {
                unsafe { core::mem::transmute(self) }
            }
        }
        windows_core::imp::interface_hierarchy!(
            ID3D11Buffer,
            windows_core::IUnknown,
            ID3D11DeviceChild,
            ID3D11Resource
        );
        #[repr(C)]
        pub struct ID3D11Buffer_Vtbl {
            pub base__: ID3D11Resource_Vtbl,
            GetDesc: usize,
        }
        windows_core::imp::define_interface!(
            ID3D11ClassInstance,
            ID3D11ClassInstance_Vtbl,
            0xa6cd7faa_b0b7_4a2f_9436_8662a65797cb
        );
        impl core::ops::Deref for ID3D11ClassInstance {
            type Target = ID3D11DeviceChild;
            fn deref(&self) -> &Self::Target {
                unsafe { core::mem::transmute(self) }
            }
        }
        windows_core::imp::interface_hierarchy!(ID3D11ClassInstance, windows_core::IUnknown, ID3D11DeviceChild);
        #[repr(C)]
        pub struct ID3D11ClassInstance_Vtbl {
            pub base__: ID3D11DeviceChild_Vtbl,
            GetClassLinkage: usize,
            GetDesc: usize,
            GetInstanceName: usize,
            GetTypeName: usize,
        }
        windows_core::imp::define_interface!(
            ID3D11ClassLinkage,
            ID3D11ClassLinkage_Vtbl,
            0xddf57cba_9543_46e4_a12b_f207a0fe7fed
        );
        impl core::ops::Deref for ID3D11ClassLinkage {
            type Target = ID3D11DeviceChild;
            fn deref(&self) -> &Self::Target {
                unsafe { core::mem::transmute(self) }
            }
        }
        windows_core::imp::interface_hierarchy!(ID3D11ClassLinkage, windows_core::IUnknown, ID3D11DeviceChild);
        #[repr(C)]
        pub struct ID3D11ClassLinkage_Vtbl {
            pub base__: ID3D11DeviceChild_Vtbl,
            GetClassInstance: usize,
            CreateClassInstance: usize,
        }
        windows_core::imp::define_interface!(
            ID3D11CommandList,
            ID3D11CommandList_Vtbl,
            0xa24bc4d1_769e_43f7_8013_98ff566c18e2
        );
        impl core::ops::Deref for ID3D11CommandList {
            type Target = ID3D11DeviceChild;
            fn deref(&self) -> &Self::Target {
                unsafe { core::mem::transmute(self) }
            }
        }
        windows_core::imp::interface_hierarchy!(ID3D11CommandList, windows_core::IUnknown, ID3D11DeviceChild);
        #[repr(C)]
        pub struct ID3D11CommandList_Vtbl {
            pub base__: ID3D11DeviceChild_Vtbl,
            GetContextFlags: usize,
        }
        windows_core::imp::define_interface!(
            ID3D11ComputeShader,
            ID3D11ComputeShader_Vtbl,
            0x4f5b196e_c2bd_495e_bd01_1fded38e4969
        );
        impl core::ops::Deref for ID3D11ComputeShader {
            type Target = ID3D11DeviceChild;
            fn deref(&self) -> &Self::Target {
                unsafe { core::mem::transmute(self) }
            }
        }
        windows_core::imp::interface_hierarchy!(ID3D11ComputeShader, windows_core::IUnknown, ID3D11DeviceChild);
        #[repr(C)]
        pub struct ID3D11ComputeShader_Vtbl {
            pub base__: ID3D11DeviceChild_Vtbl,
        }
        windows_core::imp::define_interface!(ID3D11Counter, ID3D11Counter_Vtbl, 0x6e8c49fb_a371_4770_b440_29086022b741);
        impl core::ops::Deref for ID3D11Counter {
            type Target = ID3D11Asynchronous;
            fn deref(&self) -> &Self::Target {
                unsafe { core::mem::transmute(self) }
            }
        }
        windows_core::imp::interface_hierarchy!(
            ID3D11Counter,
            windows_core::IUnknown,
            ID3D11DeviceChild,
            ID3D11Asynchronous
        );
        #[repr(C)]
        pub struct ID3D11Counter_Vtbl {
            pub base__: ID3D11Asynchronous_Vtbl,
            GetDesc: usize,
        }
        windows_core::imp::define_interface!(
            ID3D11DepthStencilState,
            ID3D11DepthStencilState_Vtbl,
            0x03823efb_8d8f_4e1c_9aa2_f64bb2cbfdf1
        );
        impl core::ops::Deref for ID3D11DepthStencilState {
            type Target = ID3D11DeviceChild;
            fn deref(&self) -> &Self::Target {
                unsafe { core::mem::transmute(self) }
            }
        }
        windows_core::imp::interface_hierarchy!(ID3D11DepthStencilState, windows_core::IUnknown, ID3D11DeviceChild);
        #[repr(C)]
        pub struct ID3D11DepthStencilState_Vtbl {
            pub base__: ID3D11DeviceChild_Vtbl,
            GetDesc: usize,
        }
        windows_core::imp::define_interface!(
            ID3D11DepthStencilView,
            ID3D11DepthStencilView_Vtbl,
            0x9fdac92a_1876_48c3_afad_25b94f84a9b6
        );
        impl core::ops::Deref for ID3D11DepthStencilView {
            type Target = ID3D11View;
            fn deref(&self) -> &Self::Target {
                unsafe { core::mem::transmute(self) }
            }
        }
        windows_core::imp::interface_hierarchy!(
            ID3D11DepthStencilView,
            windows_core::IUnknown,
            ID3D11DeviceChild,
            ID3D11View
        );
        #[repr(C)]
        pub struct ID3D11DepthStencilView_Vtbl {
            pub base__: ID3D11View_Vtbl,
            GetDesc: usize,
        }
        windows_core::imp::define_interface!(ID3D11Device, ID3D11Device_Vtbl, 0xdb6f6ddb_ac77_4e88_8253_819df9bbf140);
        windows_core::imp::interface_hierarchy!(ID3D11Device, windows_core::IUnknown);
        impl ID3D11Device {
            pub unsafe fn CreateBuffer(
                &self,
                pdesc: *const D3D11_BUFFER_DESC,
                pinitialdata: Option<*const D3D11_SUBRESOURCE_DATA>,
                ppbuffer: Option<*mut Option<ID3D11Buffer>>,
            ) -> windows_core::HRESULT {
                unsafe {
                    (windows_core::Interface::vtable(self).CreateBuffer)(
                        windows_core::Interface::as_raw(self),
                        pdesc,
                        pinitialdata.unwrap_or(core::mem::zeroed()) as _,
                        ppbuffer.unwrap_or(core::mem::zeroed()) as _,
                    )
                }
            }
            pub unsafe fn CreateTexture1D(
                &self,
                pdesc: *const D3D11_TEXTURE1D_DESC,
                pinitialdata: Option<*const D3D11_SUBRESOURCE_DATA>,
                pptexture1d: Option<*mut Option<ID3D11Texture1D>>,
            ) -> windows_core::HRESULT {
                unsafe {
                    (windows_core::Interface::vtable(self).CreateTexture1D)(
                        windows_core::Interface::as_raw(self),
                        pdesc,
                        pinitialdata.unwrap_or(core::mem::zeroed()) as _,
                        pptexture1d.unwrap_or(core::mem::zeroed()) as _,
                    )
                }
            }
            pub unsafe fn CreateTexture2D(
                &self,
                pdesc: *const D3D11_TEXTURE2D_DESC,
                pinitialdata: Option<*const D3D11_SUBRESOURCE_DATA>,
                pptexture2d: Option<*mut Option<ID3D11Texture2D>>,
            ) -> windows_core::HRESULT {
                unsafe {
                    (windows_core::Interface::vtable(self).CreateTexture2D)(
                        windows_core::Interface::as_raw(self),
                        pdesc,
                        pinitialdata.unwrap_or(core::mem::zeroed()) as _,
                        pptexture2d.unwrap_or(core::mem::zeroed()) as _,
                    )
                }
            }
            pub unsafe fn CreateTexture3D(
                &self,
                pdesc: *const D3D11_TEXTURE3D_DESC,
                pinitialdata: Option<*const D3D11_SUBRESOURCE_DATA>,
                pptexture3d: Option<*mut Option<ID3D11Texture3D>>,
            ) -> windows_core::HRESULT {
                unsafe {
                    (windows_core::Interface::vtable(self).CreateTexture3D)(
                        windows_core::Interface::as_raw(self),
                        pdesc,
                        pinitialdata.unwrap_or(core::mem::zeroed()) as _,
                        pptexture3d.unwrap_or(core::mem::zeroed()) as _,
                    )
                }
            }
            pub unsafe fn CreateShaderResourceView<P0>(
                &self,
                presource: P0,
                pdesc: Option<*const D3D11_SHADER_RESOURCE_VIEW_DESC>,
                ppsrview: Option<*mut Option<ID3D11ShaderResourceView>>,
            ) -> windows_core::HRESULT
            where
                P0: windows_core::Param<ID3D11Resource>,
            {
                unsafe {
                    (windows_core::Interface::vtable(self).CreateShaderResourceView)(
                        windows_core::Interface::as_raw(self),
                        presource.param().abi(),
                        pdesc.unwrap_or(core::mem::zeroed()) as _,
                        ppsrview.unwrap_or(core::mem::zeroed()) as _,
                    )
                }
            }
            pub unsafe fn CreateUnorderedAccessView<P0>(
                &self,
                presource: P0,
                pdesc: Option<*const D3D11_UNORDERED_ACCESS_VIEW_DESC>,
                ppuaview: Option<*mut Option<ID3D11UnorderedAccessView>>,
            ) -> windows_core::HRESULT
            where
                P0: windows_core::Param<ID3D11Resource>,
            {
                unsafe {
                    (windows_core::Interface::vtable(self).CreateUnorderedAccessView)(
                        windows_core::Interface::as_raw(self),
                        presource.param().abi(),
                        pdesc.unwrap_or(core::mem::zeroed()) as _,
                        ppuaview.unwrap_or(core::mem::zeroed()) as _,
                    )
                }
            }
            pub unsafe fn CreateRenderTargetView<P0>(
                &self,
                presource: P0,
                pdesc: Option<*const D3D11_RENDER_TARGET_VIEW_DESC>,
                pprtview: Option<*mut Option<ID3D11RenderTargetView>>,
            ) -> windows_core::HRESULT
            where
                P0: windows_core::Param<ID3D11Resource>,
            {
                unsafe {
                    (windows_core::Interface::vtable(self).CreateRenderTargetView)(
                        windows_core::Interface::as_raw(self),
                        presource.param().abi(),
                        pdesc.unwrap_or(core::mem::zeroed()) as _,
                        pprtview.unwrap_or(core::mem::zeroed()) as _,
                    )
                }
            }
            pub unsafe fn CreateDepthStencilView<P0>(
                &self,
                presource: P0,
                pdesc: Option<*const D3D11_DEPTH_STENCIL_VIEW_DESC>,
                ppdepthstencilview: Option<*mut Option<ID3D11DepthStencilView>>,
            ) -> windows_core::HRESULT
            where
                P0: windows_core::Param<ID3D11Resource>,
            {
                unsafe {
                    (windows_core::Interface::vtable(self).CreateDepthStencilView)(
                        windows_core::Interface::as_raw(self),
                        presource.param().abi(),
                        pdesc.unwrap_or(core::mem::zeroed()) as _,
                        ppdepthstencilview.unwrap_or(core::mem::zeroed()) as _,
                    )
                }
            }
            pub unsafe fn CreateInputLayout(
                &self,
                pinputelementdescs: *const D3D11_INPUT_ELEMENT_DESC,
                numelements: UINT,
                pshaderbytecodewithinputsignature: *const core::ffi::c_void,
                bytecodelength: SIZE_T,
                ppinputlayout: Option<*mut Option<ID3D11InputLayout>>,
            ) -> windows_core::HRESULT {
                unsafe {
                    (windows_core::Interface::vtable(self).CreateInputLayout)(
                        windows_core::Interface::as_raw(self),
                        pinputelementdescs,
                        numelements,
                        pshaderbytecodewithinputsignature,
                        bytecodelength,
                        ppinputlayout.unwrap_or(core::mem::zeroed()) as _,
                    )
                }
            }
            pub unsafe fn CreateVertexShader<P2>(
                &self,
                pshaderbytecode: *const core::ffi::c_void,
                bytecodelength: SIZE_T,
                pclasslinkage: P2,
                ppvertexshader: Option<*mut Option<ID3D11VertexShader>>,
            ) -> windows_core::HRESULT
            where
                P2: windows_core::Param<ID3D11ClassLinkage>,
            {
                unsafe {
                    (windows_core::Interface::vtable(self).CreateVertexShader)(
                        windows_core::Interface::as_raw(self),
                        pshaderbytecode,
                        bytecodelength,
                        pclasslinkage.param().abi(),
                        ppvertexshader.unwrap_or(core::mem::zeroed()) as _,
                    )
                }
            }
            pub unsafe fn CreateGeometryShader<P2>(
                &self,
                pshaderbytecode: *const core::ffi::c_void,
                bytecodelength: SIZE_T,
                pclasslinkage: P2,
                ppgeometryshader: Option<*mut Option<ID3D11GeometryShader>>,
            ) -> windows_core::HRESULT
            where
                P2: windows_core::Param<ID3D11ClassLinkage>,
            {
                unsafe {
                    (windows_core::Interface::vtable(self).CreateGeometryShader)(
                        windows_core::Interface::as_raw(self),
                        pshaderbytecode,
                        bytecodelength,
                        pclasslinkage.param().abi(),
                        ppgeometryshader.unwrap_or(core::mem::zeroed()) as _,
                    )
                }
            }
            pub unsafe fn CreateGeometryShaderWithStreamOutput<P7>(
                &self,
                pshaderbytecode: *const core::ffi::c_void,
                bytecodelength: SIZE_T,
                psodeclaration: Option<*const D3D11_SO_DECLARATION_ENTRY>,
                numentries: UINT,
                pbufferstrides: Option<*const UINT>,
                numstrides: UINT,
                rasterizedstream: UINT,
                pclasslinkage: P7,
                ppgeometryshader: Option<*mut Option<ID3D11GeometryShader>>,
            ) -> windows_core::HRESULT
            where
                P7: windows_core::Param<ID3D11ClassLinkage>,
            {
                unsafe {
                    (windows_core::Interface::vtable(self).CreateGeometryShaderWithStreamOutput)(
                        windows_core::Interface::as_raw(self),
                        pshaderbytecode,
                        bytecodelength,
                        psodeclaration.unwrap_or(core::mem::zeroed()) as _,
                        numentries,
                        pbufferstrides.unwrap_or(core::mem::zeroed()) as _,
                        numstrides,
                        rasterizedstream,
                        pclasslinkage.param().abi(),
                        ppgeometryshader.unwrap_or(core::mem::zeroed()) as _,
                    )
                }
            }
            pub unsafe fn CreatePixelShader<P2>(
                &self,
                pshaderbytecode: *const core::ffi::c_void,
                bytecodelength: SIZE_T,
                pclasslinkage: P2,
                pppixelshader: Option<*mut Option<ID3D11PixelShader>>,
            ) -> windows_core::HRESULT
            where
                P2: windows_core::Param<ID3D11ClassLinkage>,
            {
                unsafe {
                    (windows_core::Interface::vtable(self).CreatePixelShader)(
                        windows_core::Interface::as_raw(self),
                        pshaderbytecode,
                        bytecodelength,
                        pclasslinkage.param().abi(),
                        pppixelshader.unwrap_or(core::mem::zeroed()) as _,
                    )
                }
            }
            pub unsafe fn CreateHullShader<P2>(
                &self,
                pshaderbytecode: *const core::ffi::c_void,
                bytecodelength: SIZE_T,
                pclasslinkage: P2,
                pphullshader: Option<*mut Option<ID3D11HullShader>>,
            ) -> windows_core::HRESULT
            where
                P2: windows_core::Param<ID3D11ClassLinkage>,
            {
                unsafe {
                    (windows_core::Interface::vtable(self).CreateHullShader)(
                        windows_core::Interface::as_raw(self),
                        pshaderbytecode,
                        bytecodelength,
                        pclasslinkage.param().abi(),
                        pphullshader.unwrap_or(core::mem::zeroed()) as _,
                    )
                }
            }
            pub unsafe fn CreateDomainShader<P2>(
                &self,
                pshaderbytecode: *const core::ffi::c_void,
                bytecodelength: SIZE_T,
                pclasslinkage: P2,
                ppdomainshader: Option<*mut Option<ID3D11DomainShader>>,
            ) -> windows_core::HRESULT
            where
                P2: windows_core::Param<ID3D11ClassLinkage>,
            {
                unsafe {
                    (windows_core::Interface::vtable(self).CreateDomainShader)(
                        windows_core::Interface::as_raw(self),
                        pshaderbytecode,
                        bytecodelength,
                        pclasslinkage.param().abi(),
                        ppdomainshader.unwrap_or(core::mem::zeroed()) as _,
                    )
                }
            }
            pub unsafe fn CreateComputeShader<P2>(
                &self,
                pshaderbytecode: *const core::ffi::c_void,
                bytecodelength: SIZE_T,
                pclasslinkage: P2,
                ppcomputeshader: Option<*mut Option<ID3D11ComputeShader>>,
            ) -> windows_core::HRESULT
            where
                P2: windows_core::Param<ID3D11ClassLinkage>,
            {
                unsafe {
                    (windows_core::Interface::vtable(self).CreateComputeShader)(
                        windows_core::Interface::as_raw(self),
                        pshaderbytecode,
                        bytecodelength,
                        pclasslinkage.param().abi(),
                        ppcomputeshader.unwrap_or(core::mem::zeroed()) as _,
                    )
                }
            }
            pub unsafe fn CreateClassLinkage(&self) -> windows_core::Result<ID3D11ClassLinkage> {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).CreateClassLinkage)(
                        windows_core::Interface::as_raw(self),
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                }
            }
            pub unsafe fn CreateBlendState(
                &self,
                pblendstatedesc: *const D3D11_BLEND_DESC,
                ppblendstate: Option<*mut Option<ID3D11BlendState>>,
            ) -> windows_core::HRESULT {
                unsafe {
                    (windows_core::Interface::vtable(self).CreateBlendState)(
                        windows_core::Interface::as_raw(self),
                        pblendstatedesc,
                        ppblendstate.unwrap_or(core::mem::zeroed()) as _,
                    )
                }
            }
            pub unsafe fn CreateDepthStencilState(
                &self,
                pdepthstencildesc: *const D3D11_DEPTH_STENCIL_DESC,
                ppdepthstencilstate: Option<*mut Option<ID3D11DepthStencilState>>,
            ) -> windows_core::HRESULT {
                unsafe {
                    (windows_core::Interface::vtable(self).CreateDepthStencilState)(
                        windows_core::Interface::as_raw(self),
                        pdepthstencildesc,
                        ppdepthstencilstate.unwrap_or(core::mem::zeroed()) as _,
                    )
                }
            }
            pub unsafe fn CreateRasterizerState(
                &self,
                prasterizerdesc: *const D3D11_RASTERIZER_DESC,
                pprasterizerstate: Option<*mut Option<ID3D11RasterizerState>>,
            ) -> windows_core::HRESULT {
                unsafe {
                    (windows_core::Interface::vtable(self).CreateRasterizerState)(
                        windows_core::Interface::as_raw(self),
                        prasterizerdesc,
                        pprasterizerstate.unwrap_or(core::mem::zeroed()) as _,
                    )
                }
            }
            pub unsafe fn CreateSamplerState(
                &self,
                psamplerdesc: *const D3D11_SAMPLER_DESC,
                ppsamplerstate: Option<*mut Option<ID3D11SamplerState>>,
            ) -> windows_core::HRESULT {
                unsafe {
                    (windows_core::Interface::vtable(self).CreateSamplerState)(
                        windows_core::Interface::as_raw(self),
                        psamplerdesc,
                        ppsamplerstate.unwrap_or(core::mem::zeroed()) as _,
                    )
                }
            }
            pub unsafe fn CreateQuery(
                &self,
                pquerydesc: *const D3D11_QUERY_DESC,
                ppquery: Option<*mut Option<ID3D11Query>>,
            ) -> windows_core::HRESULT {
                unsafe {
                    (windows_core::Interface::vtable(self).CreateQuery)(
                        windows_core::Interface::as_raw(self),
                        pquerydesc,
                        ppquery.unwrap_or(core::mem::zeroed()) as _,
                    )
                }
            }
            pub unsafe fn CreatePredicate(
                &self,
                ppredicatedesc: *const D3D11_QUERY_DESC,
                pppredicate: Option<*mut Option<ID3D11Predicate>>,
            ) -> windows_core::HRESULT {
                unsafe {
                    (windows_core::Interface::vtable(self).CreatePredicate)(
                        windows_core::Interface::as_raw(self),
                        ppredicatedesc,
                        pppredicate.unwrap_or(core::mem::zeroed()) as _,
                    )
                }
            }
            pub unsafe fn CreateCounter(
                &self,
                pcounterdesc: *const D3D11_COUNTER_DESC,
                ppcounter: Option<*mut Option<ID3D11Counter>>,
            ) -> windows_core::HRESULT {
                unsafe {
                    (windows_core::Interface::vtable(self).CreateCounter)(
                        windows_core::Interface::as_raw(self),
                        pcounterdesc,
                        ppcounter.unwrap_or(core::mem::zeroed()) as _,
                    )
                }
            }
            pub unsafe fn CreateDeferredContext(
                &self,
                contextflags: UINT,
                ppdeferredcontext: Option<*mut Option<ID3D11DeviceContext>>,
            ) -> windows_core::HRESULT {
                unsafe {
                    (windows_core::Interface::vtable(self).CreateDeferredContext)(
                        windows_core::Interface::as_raw(self),
                        contextflags,
                        ppdeferredcontext.unwrap_or(core::mem::zeroed()) as _,
                    )
                }
            }
            pub unsafe fn OpenSharedResource<T>(
                &self,
                hresource: HANDLE,
                result__: *mut Option<T>,
            ) -> windows_core::Result<()>
            where
                T: windows_core::Interface,
            {
                unsafe {
                    (windows_core::Interface::vtable(self).OpenSharedResource)(
                        windows_core::Interface::as_raw(self),
                        hresource,
                        &T::IID,
                        result__ as *mut _ as *mut _,
                    )
                    .ok()
                }
            }
            pub unsafe fn CheckFormatSupport(
                &self,
                format: DXGI_FORMAT,
                pformatsupport: *mut UINT,
            ) -> windows_core::HRESULT {
                unsafe {
                    (windows_core::Interface::vtable(self).CheckFormatSupport)(
                        windows_core::Interface::as_raw(self),
                        format,
                        pformatsupport as _,
                    )
                }
            }
            pub unsafe fn CheckMultisampleQualityLevels(
                &self,
                format: DXGI_FORMAT,
                samplecount: UINT,
                pnumqualitylevels: *mut UINT,
            ) -> windows_core::HRESULT {
                unsafe {
                    (windows_core::Interface::vtable(self).CheckMultisampleQualityLevels)(
                        windows_core::Interface::as_raw(self),
                        format,
                        samplecount,
                        pnumqualitylevels as _,
                    )
                }
            }
            pub unsafe fn CheckCounterInfo(&self, pcounterinfo: *mut D3D11_COUNTER_INFO) {
                unsafe {
                    (windows_core::Interface::vtable(self).CheckCounterInfo)(
                        windows_core::Interface::as_raw(self),
                        pcounterinfo as _,
                    );
                }
            }
            pub unsafe fn CheckCounter(
                &self,
                pdesc: *const D3D11_COUNTER_DESC,
                ptype: *mut D3D11_COUNTER_TYPE,
                pactivecounters: *mut UINT,
                szname: Option<windows_core::PSTR>,
                pnamelength: Option<*mut UINT>,
                szunits: Option<windows_core::PSTR>,
                punitslength: Option<*mut UINT>,
                szdescription: Option<windows_core::PSTR>,
                pdescriptionlength: Option<*mut UINT>,
            ) -> windows_core::HRESULT {
                unsafe {
                    (windows_core::Interface::vtable(self).CheckCounter)(
                        windows_core::Interface::as_raw(self),
                        pdesc,
                        ptype as _,
                        pactivecounters as _,
                        szname.unwrap_or(core::mem::zeroed()) as _,
                        pnamelength.unwrap_or(core::mem::zeroed()) as _,
                        szunits.unwrap_or(core::mem::zeroed()) as _,
                        punitslength.unwrap_or(core::mem::zeroed()) as _,
                        szdescription.unwrap_or(core::mem::zeroed()) as _,
                        pdescriptionlength.unwrap_or(core::mem::zeroed()) as _,
                    )
                }
            }
            pub unsafe fn CheckFeatureSupport(
                &self,
                feature: D3D11_FEATURE,
                pfeaturesupportdata: *mut core::ffi::c_void,
                featuresupportdatasize: UINT,
            ) -> windows_core::HRESULT {
                unsafe {
                    (windows_core::Interface::vtable(self).CheckFeatureSupport)(
                        windows_core::Interface::as_raw(self),
                        feature,
                        pfeaturesupportdata as _,
                        featuresupportdatasize,
                    )
                }
            }
            pub unsafe fn GetPrivateData(
                &self,
                guid: *const windows_core::GUID,
                pdatasize: *mut UINT,
                pdata: Option<*mut core::ffi::c_void>,
            ) -> windows_core::HRESULT {
                unsafe {
                    (windows_core::Interface::vtable(self).GetPrivateData)(
                        windows_core::Interface::as_raw(self),
                        guid,
                        pdatasize as _,
                        pdata.unwrap_or(core::mem::zeroed()) as _,
                    )
                }
            }
            pub unsafe fn SetPrivateData(
                &self,
                guid: *const windows_core::GUID,
                datasize: UINT,
                pdata: Option<*const core::ffi::c_void>,
            ) -> windows_core::HRESULT {
                unsafe {
                    (windows_core::Interface::vtable(self).SetPrivateData)(
                        windows_core::Interface::as_raw(self),
                        guid,
                        datasize,
                        pdata.unwrap_or(core::mem::zeroed()) as _,
                    )
                }
            }
            pub unsafe fn SetPrivateDataInterface<P1>(
                &self,
                guid: *const windows_core::GUID,
                pdata: P1,
            ) -> windows_core::HRESULT
            where
                P1: windows_core::Param<windows_core::IUnknown>,
            {
                unsafe {
                    (windows_core::Interface::vtable(self).SetPrivateDataInterface)(
                        windows_core::Interface::as_raw(self),
                        guid,
                        pdata.param().abi(),
                    )
                }
            }
            pub unsafe fn GetFeatureLevel(&self) -> D3D_FEATURE_LEVEL {
                unsafe {
                    (windows_core::Interface::vtable(self).GetFeatureLevel)(windows_core::Interface::as_raw(self))
                }
            }
            pub unsafe fn GetCreationFlags(&self) -> UINT {
                unsafe {
                    (windows_core::Interface::vtable(self).GetCreationFlags)(windows_core::Interface::as_raw(self))
                }
            }
            pub unsafe fn GetDeviceRemovedReason(&self) -> windows_core::HRESULT {
                unsafe {
                    (windows_core::Interface::vtable(self).GetDeviceRemovedReason)(windows_core::Interface::as_raw(
                        self,
                    ))
                }
            }
            pub unsafe fn GetImmediateContext(&self, ppimmediatecontext: *mut Option<ID3D11DeviceContext>) {
                unsafe {
                    (windows_core::Interface::vtable(self).GetImmediateContext)(
                        windows_core::Interface::as_raw(self),
                        ppimmediatecontext as _,
                    );
                }
            }
            pub unsafe fn SetExceptionMode(&self, raiseflags: UINT) -> windows_core::HRESULT {
                unsafe {
                    (windows_core::Interface::vtable(self).SetExceptionMode)(
                        windows_core::Interface::as_raw(self),
                        raiseflags,
                    )
                }
            }
            pub unsafe fn GetExceptionMode(&self) -> UINT {
                unsafe {
                    (windows_core::Interface::vtable(self).GetExceptionMode)(windows_core::Interface::as_raw(self))
                }
            }
        }
        #[repr(C)]
        pub struct ID3D11Device_Vtbl {
            pub base__: windows_core::IUnknown_Vtbl,
            pub CreateBuffer: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *const D3D11_BUFFER_DESC,
                *const D3D11_SUBRESOURCE_DATA,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CreateTexture1D: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *const D3D11_TEXTURE1D_DESC,
                *const D3D11_SUBRESOURCE_DATA,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CreateTexture2D: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *const D3D11_TEXTURE2D_DESC,
                *const D3D11_SUBRESOURCE_DATA,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CreateTexture3D: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *const D3D11_TEXTURE3D_DESC,
                *const D3D11_SUBRESOURCE_DATA,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CreateShaderResourceView: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *mut core::ffi::c_void,
                *const D3D11_SHADER_RESOURCE_VIEW_DESC,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CreateUnorderedAccessView: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *mut core::ffi::c_void,
                *const D3D11_UNORDERED_ACCESS_VIEW_DESC,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CreateRenderTargetView: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *mut core::ffi::c_void,
                *const D3D11_RENDER_TARGET_VIEW_DESC,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CreateDepthStencilView: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *mut core::ffi::c_void,
                *const D3D11_DEPTH_STENCIL_VIEW_DESC,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CreateInputLayout: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *const D3D11_INPUT_ELEMENT_DESC,
                UINT,
                *const core::ffi::c_void,
                SIZE_T,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CreateVertexShader: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *const core::ffi::c_void,
                SIZE_T,
                *mut core::ffi::c_void,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CreateGeometryShader: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *const core::ffi::c_void,
                SIZE_T,
                *mut core::ffi::c_void,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CreateGeometryShaderWithStreamOutput: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *const core::ffi::c_void,
                SIZE_T,
                *const D3D11_SO_DECLARATION_ENTRY,
                UINT,
                *const UINT,
                UINT,
                UINT,
                *mut core::ffi::c_void,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CreatePixelShader: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *const core::ffi::c_void,
                SIZE_T,
                *mut core::ffi::c_void,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CreateHullShader: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *const core::ffi::c_void,
                SIZE_T,
                *mut core::ffi::c_void,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CreateDomainShader: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *const core::ffi::c_void,
                SIZE_T,
                *mut core::ffi::c_void,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CreateComputeShader: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *const core::ffi::c_void,
                SIZE_T,
                *mut core::ffi::c_void,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CreateClassLinkage:
                unsafe extern "system" fn(*mut core::ffi::c_void, *mut *mut core::ffi::c_void) -> windows_core::HRESULT,
            pub CreateBlendState: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *const D3D11_BLEND_DESC,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CreateDepthStencilState: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *const D3D11_DEPTH_STENCIL_DESC,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CreateRasterizerState: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *const D3D11_RASTERIZER_DESC,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CreateSamplerState: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *const D3D11_SAMPLER_DESC,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CreateQuery: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *const D3D11_QUERY_DESC,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CreatePredicate: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *const D3D11_QUERY_DESC,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CreateCounter: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *const D3D11_COUNTER_DESC,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CreateDeferredContext: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                UINT,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub OpenSharedResource: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                HANDLE,
                *const IID,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CheckFormatSupport:
                unsafe extern "system" fn(*mut core::ffi::c_void, DXGI_FORMAT, *mut UINT) -> windows_core::HRESULT,
            pub CheckMultisampleQualityLevels: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                DXGI_FORMAT,
                UINT,
                *mut UINT,
            ) -> windows_core::HRESULT,
            pub CheckCounterInfo: unsafe extern "system" fn(*mut core::ffi::c_void, *mut D3D11_COUNTER_INFO),
            pub CheckCounter: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *const D3D11_COUNTER_DESC,
                *mut D3D11_COUNTER_TYPE,
                *mut UINT,
                windows_core::PSTR,
                *mut UINT,
                windows_core::PSTR,
                *mut UINT,
                windows_core::PSTR,
                *mut UINT,
            ) -> windows_core::HRESULT,
            pub CheckFeatureSupport: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                D3D11_FEATURE,
                *mut core::ffi::c_void,
                UINT,
            ) -> windows_core::HRESULT,
            pub GetPrivateData: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *const windows_core::GUID,
                *mut UINT,
                *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub SetPrivateData: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *const windows_core::GUID,
                UINT,
                *const core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub SetPrivateDataInterface: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *const windows_core::GUID,
                *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub GetFeatureLevel: unsafe extern "system" fn(*mut core::ffi::c_void) -> D3D_FEATURE_LEVEL,
            pub GetCreationFlags: unsafe extern "system" fn(*mut core::ffi::c_void) -> UINT,
            pub GetDeviceRemovedReason: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
            pub GetImmediateContext: unsafe extern "system" fn(*mut core::ffi::c_void, *mut *mut core::ffi::c_void),
            pub SetExceptionMode: unsafe extern "system" fn(*mut core::ffi::c_void, UINT) -> windows_core::HRESULT,
            pub GetExceptionMode: unsafe extern "system" fn(*mut core::ffi::c_void) -> UINT,
        }
        windows_core::imp::define_interface!(
            ID3D11DeviceChild,
            ID3D11DeviceChild_Vtbl,
            0x1841e5c8_16b0_489b_bcc8_44cfb0d5deae
        );
        windows_core::imp::interface_hierarchy!(ID3D11DeviceChild, windows_core::IUnknown);
        #[repr(C)]
        pub struct ID3D11DeviceChild_Vtbl {
            pub base__: windows_core::IUnknown_Vtbl,
            GetDevice: usize,
            GetPrivateData: usize,
            SetPrivateData: usize,
            SetPrivateDataInterface: usize,
        }
        windows_core::imp::define_interface!(
            ID3D11DeviceContext,
            ID3D11DeviceContext_Vtbl,
            0xc0bfa96c_e089_44fb_8eaf_26f8796190da
        );
        impl core::ops::Deref for ID3D11DeviceContext {
            type Target = ID3D11DeviceChild;
            fn deref(&self) -> &Self::Target {
                unsafe { core::mem::transmute(self) }
            }
        }
        windows_core::imp::interface_hierarchy!(ID3D11DeviceContext, windows_core::IUnknown, ID3D11DeviceChild);
        impl ID3D11DeviceContext {
            pub unsafe fn VSSetConstantBuffers(
                &self,
                startslot: UINT,
                numbuffers: UINT,
                ppconstantbuffers: Option<*const Option<ID3D11Buffer>>,
            ) {
                unsafe {
                    (windows_core::Interface::vtable(self).VSSetConstantBuffers)(
                        windows_core::Interface::as_raw(self),
                        startslot,
                        numbuffers,
                        ppconstantbuffers.unwrap_or(core::mem::zeroed()) as _,
                    );
                }
            }
            pub unsafe fn PSSetShaderResources(
                &self,
                startslot: UINT,
                numviews: UINT,
                ppshaderresourceviews: Option<*const Option<ID3D11ShaderResourceView>>,
            ) {
                unsafe {
                    (windows_core::Interface::vtable(self).PSSetShaderResources)(
                        windows_core::Interface::as_raw(self),
                        startslot,
                        numviews,
                        ppshaderresourceviews.unwrap_or(core::mem::zeroed()) as _,
                    );
                }
            }
            pub unsafe fn PSSetShader<P0>(
                &self,
                ppixelshader: P0,
                ppclassinstances: Option<*const Option<ID3D11ClassInstance>>,
                numclassinstances: UINT,
            ) where
                P0: windows_core::Param<ID3D11PixelShader>,
            {
                unsafe {
                    (windows_core::Interface::vtable(self).PSSetShader)(
                        windows_core::Interface::as_raw(self),
                        ppixelshader.param().abi(),
                        ppclassinstances.unwrap_or(core::mem::zeroed()) as _,
                        numclassinstances,
                    );
                }
            }
            pub unsafe fn PSSetSamplers(
                &self,
                startslot: UINT,
                numsamplers: UINT,
                ppsamplers: Option<*const Option<ID3D11SamplerState>>,
            ) {
                unsafe {
                    (windows_core::Interface::vtable(self).PSSetSamplers)(
                        windows_core::Interface::as_raw(self),
                        startslot,
                        numsamplers,
                        ppsamplers.unwrap_or(core::mem::zeroed()) as _,
                    );
                }
            }
            pub unsafe fn VSSetShader<P0>(
                &self,
                pvertexshader: P0,
                ppclassinstances: Option<*const Option<ID3D11ClassInstance>>,
                numclassinstances: UINT,
            ) where
                P0: windows_core::Param<ID3D11VertexShader>,
            {
                unsafe {
                    (windows_core::Interface::vtable(self).VSSetShader)(
                        windows_core::Interface::as_raw(self),
                        pvertexshader.param().abi(),
                        ppclassinstances.unwrap_or(core::mem::zeroed()) as _,
                        numclassinstances,
                    );
                }
            }
            pub unsafe fn DrawIndexed(&self, indexcount: UINT, startindexlocation: UINT, basevertexlocation: INT) {
                unsafe {
                    (windows_core::Interface::vtable(self).DrawIndexed)(
                        windows_core::Interface::as_raw(self),
                        indexcount,
                        startindexlocation,
                        basevertexlocation,
                    );
                }
            }
            pub unsafe fn Draw(&self, vertexcount: UINT, startvertexlocation: UINT) {
                unsafe {
                    (windows_core::Interface::vtable(self).Draw)(
                        windows_core::Interface::as_raw(self),
                        vertexcount,
                        startvertexlocation,
                    );
                }
            }
            pub unsafe fn Map<P0>(
                &self,
                presource: P0,
                subresource: UINT,
                maptype: D3D11_MAP,
                mapflags: UINT,
                pmappedresource: Option<*mut D3D11_MAPPED_SUBRESOURCE>,
            ) -> windows_core::HRESULT
            where
                P0: windows_core::Param<ID3D11Resource>,
            {
                unsafe {
                    (windows_core::Interface::vtable(self).Map)(
                        windows_core::Interface::as_raw(self),
                        presource.param().abi(),
                        subresource,
                        maptype,
                        mapflags,
                        pmappedresource.unwrap_or(core::mem::zeroed()) as _,
                    )
                }
            }
            pub unsafe fn Unmap<P0>(&self, presource: P0, subresource: UINT)
            where
                P0: windows_core::Param<ID3D11Resource>,
            {
                unsafe {
                    (windows_core::Interface::vtable(self).Unmap)(
                        windows_core::Interface::as_raw(self),
                        presource.param().abi(),
                        subresource,
                    );
                }
            }
            pub unsafe fn PSSetConstantBuffers(
                &self,
                startslot: UINT,
                numbuffers: UINT,
                ppconstantbuffers: Option<*const Option<ID3D11Buffer>>,
            ) {
                unsafe {
                    (windows_core::Interface::vtable(self).PSSetConstantBuffers)(
                        windows_core::Interface::as_raw(self),
                        startslot,
                        numbuffers,
                        ppconstantbuffers.unwrap_or(core::mem::zeroed()) as _,
                    );
                }
            }
            pub unsafe fn IASetInputLayout<P0>(&self, pinputlayout: P0)
            where
                P0: windows_core::Param<ID3D11InputLayout>,
            {
                unsafe {
                    (windows_core::Interface::vtable(self).IASetInputLayout)(
                        windows_core::Interface::as_raw(self),
                        pinputlayout.param().abi(),
                    );
                }
            }
            pub unsafe fn IASetVertexBuffers(
                &self,
                startslot: UINT,
                numbuffers: UINT,
                ppvertexbuffers: Option<*const Option<ID3D11Buffer>>,
                pstrides: Option<*const UINT>,
                poffsets: Option<*const UINT>,
            ) {
                unsafe {
                    (windows_core::Interface::vtable(self).IASetVertexBuffers)(
                        windows_core::Interface::as_raw(self),
                        startslot,
                        numbuffers,
                        ppvertexbuffers.unwrap_or(core::mem::zeroed()) as _,
                        pstrides.unwrap_or(core::mem::zeroed()) as _,
                        poffsets.unwrap_or(core::mem::zeroed()) as _,
                    );
                }
            }
            pub unsafe fn IASetIndexBuffer<P0>(&self, pindexbuffer: P0, format: DXGI_FORMAT, offset: UINT)
            where
                P0: windows_core::Param<ID3D11Buffer>,
            {
                unsafe {
                    (windows_core::Interface::vtable(self).IASetIndexBuffer)(
                        windows_core::Interface::as_raw(self),
                        pindexbuffer.param().abi(),
                        format,
                        offset,
                    );
                }
            }
            pub unsafe fn DrawIndexedInstanced(
                &self,
                indexcountperinstance: UINT,
                instancecount: UINT,
                startindexlocation: UINT,
                basevertexlocation: INT,
                startinstancelocation: UINT,
            ) {
                unsafe {
                    (windows_core::Interface::vtable(self).DrawIndexedInstanced)(
                        windows_core::Interface::as_raw(self),
                        indexcountperinstance,
                        instancecount,
                        startindexlocation,
                        basevertexlocation,
                        startinstancelocation,
                    );
                }
            }
            pub unsafe fn DrawInstanced(
                &self,
                vertexcountperinstance: UINT,
                instancecount: UINT,
                startvertexlocation: UINT,
                startinstancelocation: UINT,
            ) {
                unsafe {
                    (windows_core::Interface::vtable(self).DrawInstanced)(
                        windows_core::Interface::as_raw(self),
                        vertexcountperinstance,
                        instancecount,
                        startvertexlocation,
                        startinstancelocation,
                    );
                }
            }
            pub unsafe fn GSSetConstantBuffers(
                &self,
                startslot: UINT,
                numbuffers: UINT,
                ppconstantbuffers: Option<*const Option<ID3D11Buffer>>,
            ) {
                unsafe {
                    (windows_core::Interface::vtable(self).GSSetConstantBuffers)(
                        windows_core::Interface::as_raw(self),
                        startslot,
                        numbuffers,
                        ppconstantbuffers.unwrap_or(core::mem::zeroed()) as _,
                    );
                }
            }
            pub unsafe fn GSSetShader<P0>(
                &self,
                pshader: P0,
                ppclassinstances: Option<*const Option<ID3D11ClassInstance>>,
                numclassinstances: UINT,
            ) where
                P0: windows_core::Param<ID3D11GeometryShader>,
            {
                unsafe {
                    (windows_core::Interface::vtable(self).GSSetShader)(
                        windows_core::Interface::as_raw(self),
                        pshader.param().abi(),
                        ppclassinstances.unwrap_or(core::mem::zeroed()) as _,
                        numclassinstances,
                    );
                }
            }
            pub unsafe fn IASetPrimitiveTopology(&self, topology: D3D11_PRIMITIVE_TOPOLOGY) {
                unsafe {
                    (windows_core::Interface::vtable(self).IASetPrimitiveTopology)(
                        windows_core::Interface::as_raw(self),
                        topology,
                    );
                }
            }
            pub unsafe fn VSSetShaderResources(
                &self,
                startslot: UINT,
                numviews: UINT,
                ppshaderresourceviews: Option<*const Option<ID3D11ShaderResourceView>>,
            ) {
                unsafe {
                    (windows_core::Interface::vtable(self).VSSetShaderResources)(
                        windows_core::Interface::as_raw(self),
                        startslot,
                        numviews,
                        ppshaderresourceviews.unwrap_or(core::mem::zeroed()) as _,
                    );
                }
            }
            pub unsafe fn VSSetSamplers(
                &self,
                startslot: UINT,
                numsamplers: UINT,
                ppsamplers: Option<*const Option<ID3D11SamplerState>>,
            ) {
                unsafe {
                    (windows_core::Interface::vtable(self).VSSetSamplers)(
                        windows_core::Interface::as_raw(self),
                        startslot,
                        numsamplers,
                        ppsamplers.unwrap_or(core::mem::zeroed()) as _,
                    );
                }
            }
            pub unsafe fn Begin<P0>(&self, pasync: P0)
            where
                P0: windows_core::Param<ID3D11Asynchronous>,
            {
                unsafe {
                    (windows_core::Interface::vtable(self).Begin)(
                        windows_core::Interface::as_raw(self),
                        pasync.param().abi(),
                    );
                }
            }
            pub unsafe fn End<P0>(&self, pasync: P0)
            where
                P0: windows_core::Param<ID3D11Asynchronous>,
            {
                unsafe {
                    (windows_core::Interface::vtable(self).End)(
                        windows_core::Interface::as_raw(self),
                        pasync.param().abi(),
                    );
                }
            }
            pub unsafe fn GetData<P0>(
                &self,
                pasync: P0,
                pdata: Option<*mut core::ffi::c_void>,
                datasize: UINT,
                getdataflags: UINT,
            ) -> windows_core::HRESULT
            where
                P0: windows_core::Param<ID3D11Asynchronous>,
            {
                unsafe {
                    (windows_core::Interface::vtable(self).GetData)(
                        windows_core::Interface::as_raw(self),
                        pasync.param().abi(),
                        pdata.unwrap_or(core::mem::zeroed()) as _,
                        datasize,
                        getdataflags,
                    )
                }
            }
            pub unsafe fn SetPredication<P0>(&self, ppredicate: P0, predicatevalue: bool)
            where
                P0: windows_core::Param<ID3D11Predicate>,
            {
                unsafe {
                    (windows_core::Interface::vtable(self).SetPredication)(
                        windows_core::Interface::as_raw(self),
                        ppredicate.param().abi(),
                        predicatevalue.into(),
                    );
                }
            }
            pub unsafe fn GSSetShaderResources(
                &self,
                startslot: UINT,
                numviews: UINT,
                ppshaderresourceviews: Option<*const Option<ID3D11ShaderResourceView>>,
            ) {
                unsafe {
                    (windows_core::Interface::vtable(self).GSSetShaderResources)(
                        windows_core::Interface::as_raw(self),
                        startslot,
                        numviews,
                        ppshaderresourceviews.unwrap_or(core::mem::zeroed()) as _,
                    );
                }
            }
            pub unsafe fn GSSetSamplers(
                &self,
                startslot: UINT,
                numsamplers: UINT,
                ppsamplers: Option<*const Option<ID3D11SamplerState>>,
            ) {
                unsafe {
                    (windows_core::Interface::vtable(self).GSSetSamplers)(
                        windows_core::Interface::as_raw(self),
                        startslot,
                        numsamplers,
                        ppsamplers.unwrap_or(core::mem::zeroed()) as _,
                    );
                }
            }
            pub unsafe fn OMSetRenderTargets<P2>(
                &self,
                numviews: UINT,
                pprendertargetviews: Option<*const Option<ID3D11RenderTargetView>>,
                pdepthstencilview: P2,
            ) where
                P2: windows_core::Param<ID3D11DepthStencilView>,
            {
                unsafe {
                    (windows_core::Interface::vtable(self).OMSetRenderTargets)(
                        windows_core::Interface::as_raw(self),
                        numviews,
                        pprendertargetviews.unwrap_or(core::mem::zeroed()) as _,
                        pdepthstencilview.param().abi(),
                    );
                }
            }
            pub unsafe fn OMSetRenderTargetsAndUnorderedAccessViews<P2>(
                &self,
                numrtvs: UINT,
                pprendertargetviews: Option<*const Option<ID3D11RenderTargetView>>,
                pdepthstencilview: P2,
                uavstartslot: UINT,
                numuavs: UINT,
                ppunorderedaccessviews: Option<*const Option<ID3D11UnorderedAccessView>>,
                puavinitialcounts: Option<*const UINT>,
            ) where
                P2: windows_core::Param<ID3D11DepthStencilView>,
            {
                unsafe {
                    (windows_core::Interface::vtable(self).OMSetRenderTargetsAndUnorderedAccessViews)(
                        windows_core::Interface::as_raw(self),
                        numrtvs,
                        pprendertargetviews.unwrap_or(core::mem::zeroed()) as _,
                        pdepthstencilview.param().abi(),
                        uavstartslot,
                        numuavs,
                        ppunorderedaccessviews.unwrap_or(core::mem::zeroed()) as _,
                        puavinitialcounts.unwrap_or(core::mem::zeroed()) as _,
                    );
                }
            }
            pub unsafe fn OMSetBlendState<P0>(
                &self,
                pblendstate: P0,
                blendfactor: Option<*const FLOAT>,
                samplemask: UINT,
            ) where
                P0: windows_core::Param<ID3D11BlendState>,
            {
                unsafe {
                    (windows_core::Interface::vtable(self).OMSetBlendState)(
                        windows_core::Interface::as_raw(self),
                        pblendstate.param().abi(),
                        blendfactor.unwrap_or(core::mem::zeroed()) as _,
                        samplemask,
                    );
                }
            }
            pub unsafe fn OMSetDepthStencilState<P0>(&self, pdepthstencilstate: P0, stencilref: UINT)
            where
                P0: windows_core::Param<ID3D11DepthStencilState>,
            {
                unsafe {
                    (windows_core::Interface::vtable(self).OMSetDepthStencilState)(
                        windows_core::Interface::as_raw(self),
                        pdepthstencilstate.param().abi(),
                        stencilref,
                    );
                }
            }
            pub unsafe fn SOSetTargets(
                &self,
                numbuffers: UINT,
                ppsotargets: Option<*const Option<ID3D11Buffer>>,
                poffsets: Option<*const UINT>,
            ) {
                unsafe {
                    (windows_core::Interface::vtable(self).SOSetTargets)(
                        windows_core::Interface::as_raw(self),
                        numbuffers,
                        ppsotargets.unwrap_or(core::mem::zeroed()) as _,
                        poffsets.unwrap_or(core::mem::zeroed()) as _,
                    );
                }
            }
            pub unsafe fn DrawAuto(&self) {
                unsafe {
                    (windows_core::Interface::vtable(self).DrawAuto)(windows_core::Interface::as_raw(self));
                }
            }
            pub unsafe fn DrawIndexedInstancedIndirect<P0>(&self, pbufferforargs: P0, alignedbyteoffsetforargs: UINT)
            where
                P0: windows_core::Param<ID3D11Buffer>,
            {
                unsafe {
                    (windows_core::Interface::vtable(self).DrawIndexedInstancedIndirect)(
                        windows_core::Interface::as_raw(self),
                        pbufferforargs.param().abi(),
                        alignedbyteoffsetforargs,
                    );
                }
            }
            pub unsafe fn DrawInstancedIndirect<P0>(&self, pbufferforargs: P0, alignedbyteoffsetforargs: UINT)
            where
                P0: windows_core::Param<ID3D11Buffer>,
            {
                unsafe {
                    (windows_core::Interface::vtable(self).DrawInstancedIndirect)(
                        windows_core::Interface::as_raw(self),
                        pbufferforargs.param().abi(),
                        alignedbyteoffsetforargs,
                    );
                }
            }
            pub unsafe fn Dispatch(&self, threadgroupcountx: UINT, threadgroupcounty: UINT, threadgroupcountz: UINT) {
                unsafe {
                    (windows_core::Interface::vtable(self).Dispatch)(
                        windows_core::Interface::as_raw(self),
                        threadgroupcountx,
                        threadgroupcounty,
                        threadgroupcountz,
                    );
                }
            }
            pub unsafe fn DispatchIndirect<P0>(&self, pbufferforargs: P0, alignedbyteoffsetforargs: UINT)
            where
                P0: windows_core::Param<ID3D11Buffer>,
            {
                unsafe {
                    (windows_core::Interface::vtable(self).DispatchIndirect)(
                        windows_core::Interface::as_raw(self),
                        pbufferforargs.param().abi(),
                        alignedbyteoffsetforargs,
                    );
                }
            }
            pub unsafe fn RSSetState<P0>(&self, prasterizerstate: P0)
            where
                P0: windows_core::Param<ID3D11RasterizerState>,
            {
                unsafe {
                    (windows_core::Interface::vtable(self).RSSetState)(
                        windows_core::Interface::as_raw(self),
                        prasterizerstate.param().abi(),
                    );
                }
            }
            pub unsafe fn RSSetViewports(&self, numviewports: UINT, pviewports: Option<*const D3D11_VIEWPORT>) {
                unsafe {
                    (windows_core::Interface::vtable(self).RSSetViewports)(
                        windows_core::Interface::as_raw(self),
                        numviewports,
                        pviewports.unwrap_or(core::mem::zeroed()) as _,
                    );
                }
            }
            pub unsafe fn RSSetScissorRects(&self, numrects: UINT, prects: Option<*const D3D11_RECT>) {
                unsafe {
                    (windows_core::Interface::vtable(self).RSSetScissorRects)(
                        windows_core::Interface::as_raw(self),
                        numrects,
                        prects.unwrap_or(core::mem::zeroed()) as _,
                    );
                }
            }
            pub unsafe fn CopySubresourceRegion<P0, P5>(
                &self,
                pdstresource: P0,
                dstsubresource: UINT,
                dstx: UINT,
                dsty: UINT,
                dstz: UINT,
                psrcresource: P5,
                srcsubresource: UINT,
                psrcbox: Option<*const D3D11_BOX>,
            ) where
                P0: windows_core::Param<ID3D11Resource>,
                P5: windows_core::Param<ID3D11Resource>,
            {
                unsafe {
                    (windows_core::Interface::vtable(self).CopySubresourceRegion)(
                        windows_core::Interface::as_raw(self),
                        pdstresource.param().abi(),
                        dstsubresource,
                        dstx,
                        dsty,
                        dstz,
                        psrcresource.param().abi(),
                        srcsubresource,
                        psrcbox.unwrap_or(core::mem::zeroed()) as _,
                    );
                }
            }
            pub unsafe fn CopyResource<P0, P1>(&self, pdstresource: P0, psrcresource: P1)
            where
                P0: windows_core::Param<ID3D11Resource>,
                P1: windows_core::Param<ID3D11Resource>,
            {
                unsafe {
                    (windows_core::Interface::vtable(self).CopyResource)(
                        windows_core::Interface::as_raw(self),
                        pdstresource.param().abi(),
                        psrcresource.param().abi(),
                    );
                }
            }
            pub unsafe fn UpdateSubresource<P0>(
                &self,
                pdstresource: P0,
                dstsubresource: UINT,
                pdstbox: Option<*const D3D11_BOX>,
                psrcdata: *const core::ffi::c_void,
                srcrowpitch: UINT,
                srcdepthpitch: UINT,
            ) where
                P0: windows_core::Param<ID3D11Resource>,
            {
                unsafe {
                    (windows_core::Interface::vtable(self).UpdateSubresource)(
                        windows_core::Interface::as_raw(self),
                        pdstresource.param().abi(),
                        dstsubresource,
                        pdstbox.unwrap_or(core::mem::zeroed()) as _,
                        psrcdata,
                        srcrowpitch,
                        srcdepthpitch,
                    );
                }
            }
            pub unsafe fn CopyStructureCount<P0, P2>(&self, pdstbuffer: P0, dstalignedbyteoffset: UINT, psrcview: P2)
            where
                P0: windows_core::Param<ID3D11Buffer>,
                P2: windows_core::Param<ID3D11UnorderedAccessView>,
            {
                unsafe {
                    (windows_core::Interface::vtable(self).CopyStructureCount)(
                        windows_core::Interface::as_raw(self),
                        pdstbuffer.param().abi(),
                        dstalignedbyteoffset,
                        psrcview.param().abi(),
                    );
                }
            }
            pub unsafe fn ClearRenderTargetView<P0>(&self, prendertargetview: P0, colorrgba: *const FLOAT)
            where
                P0: windows_core::Param<ID3D11RenderTargetView>,
            {
                unsafe {
                    (windows_core::Interface::vtable(self).ClearRenderTargetView)(
                        windows_core::Interface::as_raw(self),
                        prendertargetview.param().abi(),
                        colorrgba,
                    );
                }
            }
            pub unsafe fn ClearUnorderedAccessViewUint<P0>(&self, punorderedaccessview: P0, values: *const UINT)
            where
                P0: windows_core::Param<ID3D11UnorderedAccessView>,
            {
                unsafe {
                    (windows_core::Interface::vtable(self).ClearUnorderedAccessViewUint)(
                        windows_core::Interface::as_raw(self),
                        punorderedaccessview.param().abi(),
                        values,
                    );
                }
            }
            pub unsafe fn ClearUnorderedAccessViewFloat<P0>(&self, punorderedaccessview: P0, values: *const FLOAT)
            where
                P0: windows_core::Param<ID3D11UnorderedAccessView>,
            {
                unsafe {
                    (windows_core::Interface::vtable(self).ClearUnorderedAccessViewFloat)(
                        windows_core::Interface::as_raw(self),
                        punorderedaccessview.param().abi(),
                        values,
                    );
                }
            }
            pub unsafe fn ClearDepthStencilView<P0>(
                &self,
                pdepthstencilview: P0,
                clearflags: UINT,
                depth: FLOAT,
                stencil: UINT8,
            ) where
                P0: windows_core::Param<ID3D11DepthStencilView>,
            {
                unsafe {
                    (windows_core::Interface::vtable(self).ClearDepthStencilView)(
                        windows_core::Interface::as_raw(self),
                        pdepthstencilview.param().abi(),
                        clearflags,
                        depth,
                        stencil,
                    );
                }
            }
            pub unsafe fn GenerateMips<P0>(&self, pshaderresourceview: P0)
            where
                P0: windows_core::Param<ID3D11ShaderResourceView>,
            {
                unsafe {
                    (windows_core::Interface::vtable(self).GenerateMips)(
                        windows_core::Interface::as_raw(self),
                        pshaderresourceview.param().abi(),
                    );
                }
            }
            pub unsafe fn SetResourceMinLOD<P0>(&self, presource: P0, minlod: FLOAT)
            where
                P0: windows_core::Param<ID3D11Resource>,
            {
                unsafe {
                    (windows_core::Interface::vtable(self).SetResourceMinLOD)(
                        windows_core::Interface::as_raw(self),
                        presource.param().abi(),
                        minlod,
                    );
                }
            }
            pub unsafe fn GetResourceMinLOD<P0>(&self, presource: P0) -> FLOAT
            where
                P0: windows_core::Param<ID3D11Resource>,
            {
                unsafe {
                    (windows_core::Interface::vtable(self).GetResourceMinLOD)(
                        windows_core::Interface::as_raw(self),
                        presource.param().abi(),
                    )
                }
            }
            pub unsafe fn ResolveSubresource<P0, P2>(
                &self,
                pdstresource: P0,
                dstsubresource: UINT,
                psrcresource: P2,
                srcsubresource: UINT,
                format: DXGI_FORMAT,
            ) where
                P0: windows_core::Param<ID3D11Resource>,
                P2: windows_core::Param<ID3D11Resource>,
            {
                unsafe {
                    (windows_core::Interface::vtable(self).ResolveSubresource)(
                        windows_core::Interface::as_raw(self),
                        pdstresource.param().abi(),
                        dstsubresource,
                        psrcresource.param().abi(),
                        srcsubresource,
                        format,
                    );
                }
            }
            pub unsafe fn ExecuteCommandList<P0>(&self, pcommandlist: P0, restorecontextstate: bool)
            where
                P0: windows_core::Param<ID3D11CommandList>,
            {
                unsafe {
                    (windows_core::Interface::vtable(self).ExecuteCommandList)(
                        windows_core::Interface::as_raw(self),
                        pcommandlist.param().abi(),
                        restorecontextstate.into(),
                    );
                }
            }
            pub unsafe fn HSSetShaderResources(
                &self,
                startslot: UINT,
                numviews: UINT,
                ppshaderresourceviews: Option<*const Option<ID3D11ShaderResourceView>>,
            ) {
                unsafe {
                    (windows_core::Interface::vtable(self).HSSetShaderResources)(
                        windows_core::Interface::as_raw(self),
                        startslot,
                        numviews,
                        ppshaderresourceviews.unwrap_or(core::mem::zeroed()) as _,
                    );
                }
            }
            pub unsafe fn HSSetShader<P0>(
                &self,
                phullshader: P0,
                ppclassinstances: Option<*const Option<ID3D11ClassInstance>>,
                numclassinstances: UINT,
            ) where
                P0: windows_core::Param<ID3D11HullShader>,
            {
                unsafe {
                    (windows_core::Interface::vtable(self).HSSetShader)(
                        windows_core::Interface::as_raw(self),
                        phullshader.param().abi(),
                        ppclassinstances.unwrap_or(core::mem::zeroed()) as _,
                        numclassinstances,
                    );
                }
            }
            pub unsafe fn HSSetSamplers(
                &self,
                startslot: UINT,
                numsamplers: UINT,
                ppsamplers: Option<*const Option<ID3D11SamplerState>>,
            ) {
                unsafe {
                    (windows_core::Interface::vtable(self).HSSetSamplers)(
                        windows_core::Interface::as_raw(self),
                        startslot,
                        numsamplers,
                        ppsamplers.unwrap_or(core::mem::zeroed()) as _,
                    );
                }
            }
            pub unsafe fn HSSetConstantBuffers(
                &self,
                startslot: UINT,
                numbuffers: UINT,
                ppconstantbuffers: Option<*const Option<ID3D11Buffer>>,
            ) {
                unsafe {
                    (windows_core::Interface::vtable(self).HSSetConstantBuffers)(
                        windows_core::Interface::as_raw(self),
                        startslot,
                        numbuffers,
                        ppconstantbuffers.unwrap_or(core::mem::zeroed()) as _,
                    );
                }
            }
            pub unsafe fn DSSetShaderResources(
                &self,
                startslot: UINT,
                numviews: UINT,
                ppshaderresourceviews: Option<*const Option<ID3D11ShaderResourceView>>,
            ) {
                unsafe {
                    (windows_core::Interface::vtable(self).DSSetShaderResources)(
                        windows_core::Interface::as_raw(self),
                        startslot,
                        numviews,
                        ppshaderresourceviews.unwrap_or(core::mem::zeroed()) as _,
                    );
                }
            }
            pub unsafe fn DSSetShader<P0>(
                &self,
                pdomainshader: P0,
                ppclassinstances: Option<*const Option<ID3D11ClassInstance>>,
                numclassinstances: UINT,
            ) where
                P0: windows_core::Param<ID3D11DomainShader>,
            {
                unsafe {
                    (windows_core::Interface::vtable(self).DSSetShader)(
                        windows_core::Interface::as_raw(self),
                        pdomainshader.param().abi(),
                        ppclassinstances.unwrap_or(core::mem::zeroed()) as _,
                        numclassinstances,
                    );
                }
            }
            pub unsafe fn DSSetSamplers(
                &self,
                startslot: UINT,
                numsamplers: UINT,
                ppsamplers: Option<*const Option<ID3D11SamplerState>>,
            ) {
                unsafe {
                    (windows_core::Interface::vtable(self).DSSetSamplers)(
                        windows_core::Interface::as_raw(self),
                        startslot,
                        numsamplers,
                        ppsamplers.unwrap_or(core::mem::zeroed()) as _,
                    );
                }
            }
            pub unsafe fn DSSetConstantBuffers(
                &self,
                startslot: UINT,
                numbuffers: UINT,
                ppconstantbuffers: Option<*const Option<ID3D11Buffer>>,
            ) {
                unsafe {
                    (windows_core::Interface::vtable(self).DSSetConstantBuffers)(
                        windows_core::Interface::as_raw(self),
                        startslot,
                        numbuffers,
                        ppconstantbuffers.unwrap_or(core::mem::zeroed()) as _,
                    );
                }
            }
            pub unsafe fn CSSetShaderResources(
                &self,
                startslot: UINT,
                numviews: UINT,
                ppshaderresourceviews: Option<*const Option<ID3D11ShaderResourceView>>,
            ) {
                unsafe {
                    (windows_core::Interface::vtable(self).CSSetShaderResources)(
                        windows_core::Interface::as_raw(self),
                        startslot,
                        numviews,
                        ppshaderresourceviews.unwrap_or(core::mem::zeroed()) as _,
                    );
                }
            }
            pub unsafe fn CSSetUnorderedAccessViews(
                &self,
                startslot: UINT,
                numuavs: UINT,
                ppunorderedaccessviews: Option<*const Option<ID3D11UnorderedAccessView>>,
                puavinitialcounts: Option<*const UINT>,
            ) {
                unsafe {
                    (windows_core::Interface::vtable(self).CSSetUnorderedAccessViews)(
                        windows_core::Interface::as_raw(self),
                        startslot,
                        numuavs,
                        ppunorderedaccessviews.unwrap_or(core::mem::zeroed()) as _,
                        puavinitialcounts.unwrap_or(core::mem::zeroed()) as _,
                    );
                }
            }
            pub unsafe fn CSSetShader<P0>(
                &self,
                pcomputeshader: P0,
                ppclassinstances: Option<*const Option<ID3D11ClassInstance>>,
                numclassinstances: UINT,
            ) where
                P0: windows_core::Param<ID3D11ComputeShader>,
            {
                unsafe {
                    (windows_core::Interface::vtable(self).CSSetShader)(
                        windows_core::Interface::as_raw(self),
                        pcomputeshader.param().abi(),
                        ppclassinstances.unwrap_or(core::mem::zeroed()) as _,
                        numclassinstances,
                    );
                }
            }
            pub unsafe fn CSSetSamplers(
                &self,
                startslot: UINT,
                numsamplers: UINT,
                ppsamplers: Option<*const Option<ID3D11SamplerState>>,
            ) {
                unsafe {
                    (windows_core::Interface::vtable(self).CSSetSamplers)(
                        windows_core::Interface::as_raw(self),
                        startslot,
                        numsamplers,
                        ppsamplers.unwrap_or(core::mem::zeroed()) as _,
                    );
                }
            }
            pub unsafe fn CSSetConstantBuffers(
                &self,
                startslot: UINT,
                numbuffers: UINT,
                ppconstantbuffers: Option<*const Option<ID3D11Buffer>>,
            ) {
                unsafe {
                    (windows_core::Interface::vtable(self).CSSetConstantBuffers)(
                        windows_core::Interface::as_raw(self),
                        startslot,
                        numbuffers,
                        ppconstantbuffers.unwrap_or(core::mem::zeroed()) as _,
                    );
                }
            }
            pub unsafe fn VSGetConstantBuffers(
                &self,
                startslot: UINT,
                numbuffers: UINT,
                ppconstantbuffers: Option<*mut Option<ID3D11Buffer>>,
            ) {
                unsafe {
                    (windows_core::Interface::vtable(self).VSGetConstantBuffers)(
                        windows_core::Interface::as_raw(self),
                        startslot,
                        numbuffers,
                        ppconstantbuffers.unwrap_or(core::mem::zeroed()) as _,
                    );
                }
            }
            pub unsafe fn PSGetShaderResources(
                &self,
                startslot: UINT,
                numviews: UINT,
                ppshaderresourceviews: Option<*mut Option<ID3D11ShaderResourceView>>,
            ) {
                unsafe {
                    (windows_core::Interface::vtable(self).PSGetShaderResources)(
                        windows_core::Interface::as_raw(self),
                        startslot,
                        numviews,
                        ppshaderresourceviews.unwrap_or(core::mem::zeroed()) as _,
                    );
                }
            }
            pub unsafe fn PSGetShader(
                &self,
                pppixelshader: *mut Option<ID3D11PixelShader>,
                ppclassinstances: Option<*mut Option<ID3D11ClassInstance>>,
                pnumclassinstances: Option<*mut UINT>,
            ) {
                unsafe {
                    (windows_core::Interface::vtable(self).PSGetShader)(
                        windows_core::Interface::as_raw(self),
                        pppixelshader as _,
                        ppclassinstances.unwrap_or(core::mem::zeroed()) as _,
                        pnumclassinstances.unwrap_or(core::mem::zeroed()) as _,
                    );
                }
            }
            pub unsafe fn PSGetSamplers(
                &self,
                startslot: UINT,
                numsamplers: UINT,
                ppsamplers: Option<*mut Option<ID3D11SamplerState>>,
            ) {
                unsafe {
                    (windows_core::Interface::vtable(self).PSGetSamplers)(
                        windows_core::Interface::as_raw(self),
                        startslot,
                        numsamplers,
                        ppsamplers.unwrap_or(core::mem::zeroed()) as _,
                    );
                }
            }
            pub unsafe fn VSGetShader(
                &self,
                ppvertexshader: *mut Option<ID3D11VertexShader>,
                ppclassinstances: Option<*mut Option<ID3D11ClassInstance>>,
                pnumclassinstances: Option<*mut UINT>,
            ) {
                unsafe {
                    (windows_core::Interface::vtable(self).VSGetShader)(
                        windows_core::Interface::as_raw(self),
                        ppvertexshader as _,
                        ppclassinstances.unwrap_or(core::mem::zeroed()) as _,
                        pnumclassinstances.unwrap_or(core::mem::zeroed()) as _,
                    );
                }
            }
            pub unsafe fn PSGetConstantBuffers(
                &self,
                startslot: UINT,
                numbuffers: UINT,
                ppconstantbuffers: Option<*mut Option<ID3D11Buffer>>,
            ) {
                unsafe {
                    (windows_core::Interface::vtable(self).PSGetConstantBuffers)(
                        windows_core::Interface::as_raw(self),
                        startslot,
                        numbuffers,
                        ppconstantbuffers.unwrap_or(core::mem::zeroed()) as _,
                    );
                }
            }
            pub unsafe fn IAGetInputLayout(&self, ppinputlayout: *mut Option<ID3D11InputLayout>) {
                unsafe {
                    (windows_core::Interface::vtable(self).IAGetInputLayout)(
                        windows_core::Interface::as_raw(self),
                        ppinputlayout as _,
                    );
                }
            }
            pub unsafe fn IAGetVertexBuffers(
                &self,
                startslot: UINT,
                numbuffers: UINT,
                ppvertexbuffers: Option<*mut Option<ID3D11Buffer>>,
                pstrides: Option<*mut UINT>,
                poffsets: Option<*mut UINT>,
            ) {
                unsafe {
                    (windows_core::Interface::vtable(self).IAGetVertexBuffers)(
                        windows_core::Interface::as_raw(self),
                        startslot,
                        numbuffers,
                        ppvertexbuffers.unwrap_or(core::mem::zeroed()) as _,
                        pstrides.unwrap_or(core::mem::zeroed()) as _,
                        poffsets.unwrap_or(core::mem::zeroed()) as _,
                    );
                }
            }
            pub unsafe fn IAGetIndexBuffer(
                &self,
                pindexbuffer: Option<*mut Option<ID3D11Buffer>>,
                format: Option<*mut DXGI_FORMAT>,
                offset: Option<*mut UINT>,
            ) {
                unsafe {
                    (windows_core::Interface::vtable(self).IAGetIndexBuffer)(
                        windows_core::Interface::as_raw(self),
                        pindexbuffer.unwrap_or(core::mem::zeroed()) as _,
                        format.unwrap_or(core::mem::zeroed()) as _,
                        offset.unwrap_or(core::mem::zeroed()) as _,
                    );
                }
            }
            pub unsafe fn GSGetConstantBuffers(
                &self,
                startslot: UINT,
                numbuffers: UINT,
                ppconstantbuffers: Option<*mut Option<ID3D11Buffer>>,
            ) {
                unsafe {
                    (windows_core::Interface::vtable(self).GSGetConstantBuffers)(
                        windows_core::Interface::as_raw(self),
                        startslot,
                        numbuffers,
                        ppconstantbuffers.unwrap_or(core::mem::zeroed()) as _,
                    );
                }
            }
            pub unsafe fn GSGetShader(
                &self,
                ppgeometryshader: *mut Option<ID3D11GeometryShader>,
                ppclassinstances: Option<*mut Option<ID3D11ClassInstance>>,
                pnumclassinstances: Option<*mut UINT>,
            ) {
                unsafe {
                    (windows_core::Interface::vtable(self).GSGetShader)(
                        windows_core::Interface::as_raw(self),
                        ppgeometryshader as _,
                        ppclassinstances.unwrap_or(core::mem::zeroed()) as _,
                        pnumclassinstances.unwrap_or(core::mem::zeroed()) as _,
                    );
                }
            }
            pub unsafe fn IAGetPrimitiveTopology(&self, ptopology: *mut D3D11_PRIMITIVE_TOPOLOGY) {
                unsafe {
                    (windows_core::Interface::vtable(self).IAGetPrimitiveTopology)(
                        windows_core::Interface::as_raw(self),
                        ptopology as _,
                    );
                }
            }
            pub unsafe fn VSGetShaderResources(
                &self,
                startslot: UINT,
                numviews: UINT,
                ppshaderresourceviews: Option<*mut Option<ID3D11ShaderResourceView>>,
            ) {
                unsafe {
                    (windows_core::Interface::vtable(self).VSGetShaderResources)(
                        windows_core::Interface::as_raw(self),
                        startslot,
                        numviews,
                        ppshaderresourceviews.unwrap_or(core::mem::zeroed()) as _,
                    );
                }
            }
            pub unsafe fn VSGetSamplers(
                &self,
                startslot: UINT,
                numsamplers: UINT,
                ppsamplers: Option<*mut Option<ID3D11SamplerState>>,
            ) {
                unsafe {
                    (windows_core::Interface::vtable(self).VSGetSamplers)(
                        windows_core::Interface::as_raw(self),
                        startslot,
                        numsamplers,
                        ppsamplers.unwrap_or(core::mem::zeroed()) as _,
                    );
                }
            }
            pub unsafe fn GetPredication(
                &self,
                pppredicate: Option<*mut Option<ID3D11Predicate>>,
                ppredicatevalue: Option<*mut windows_core::BOOL>,
            ) {
                unsafe {
                    (windows_core::Interface::vtable(self).GetPredication)(
                        windows_core::Interface::as_raw(self),
                        pppredicate.unwrap_or(core::mem::zeroed()) as _,
                        ppredicatevalue.unwrap_or(core::mem::zeroed()) as _,
                    );
                }
            }
            pub unsafe fn GSGetShaderResources(
                &self,
                startslot: UINT,
                numviews: UINT,
                ppshaderresourceviews: Option<*mut Option<ID3D11ShaderResourceView>>,
            ) {
                unsafe {
                    (windows_core::Interface::vtable(self).GSGetShaderResources)(
                        windows_core::Interface::as_raw(self),
                        startslot,
                        numviews,
                        ppshaderresourceviews.unwrap_or(core::mem::zeroed()) as _,
                    );
                }
            }
            pub unsafe fn GSGetSamplers(
                &self,
                startslot: UINT,
                numsamplers: UINT,
                ppsamplers: Option<*mut Option<ID3D11SamplerState>>,
            ) {
                unsafe {
                    (windows_core::Interface::vtable(self).GSGetSamplers)(
                        windows_core::Interface::as_raw(self),
                        startslot,
                        numsamplers,
                        ppsamplers.unwrap_or(core::mem::zeroed()) as _,
                    );
                }
            }
            pub unsafe fn OMGetRenderTargets(
                &self,
                numviews: UINT,
                pprendertargetviews: Option<*mut Option<ID3D11RenderTargetView>>,
                ppdepthstencilview: Option<*mut Option<ID3D11DepthStencilView>>,
            ) {
                unsafe {
                    (windows_core::Interface::vtable(self).OMGetRenderTargets)(
                        windows_core::Interface::as_raw(self),
                        numviews,
                        pprendertargetviews.unwrap_or(core::mem::zeroed()) as _,
                        ppdepthstencilview.unwrap_or(core::mem::zeroed()) as _,
                    );
                }
            }
            pub unsafe fn OMGetRenderTargetsAndUnorderedAccessViews(
                &self,
                numrtvs: UINT,
                pprendertargetviews: Option<*mut Option<ID3D11RenderTargetView>>,
                ppdepthstencilview: Option<*mut Option<ID3D11DepthStencilView>>,
                uavstartslot: UINT,
                numuavs: UINT,
                ppunorderedaccessviews: Option<*mut Option<ID3D11UnorderedAccessView>>,
            ) {
                unsafe {
                    (windows_core::Interface::vtable(self).OMGetRenderTargetsAndUnorderedAccessViews)(
                        windows_core::Interface::as_raw(self),
                        numrtvs,
                        pprendertargetviews.unwrap_or(core::mem::zeroed()) as _,
                        ppdepthstencilview.unwrap_or(core::mem::zeroed()) as _,
                        uavstartslot,
                        numuavs,
                        ppunorderedaccessviews.unwrap_or(core::mem::zeroed()) as _,
                    );
                }
            }
            pub unsafe fn OMGetBlendState(
                &self,
                ppblendstate: Option<*mut Option<ID3D11BlendState>>,
                blendfactor: Option<*mut FLOAT>,
                psamplemask: Option<*mut UINT>,
            ) {
                unsafe {
                    (windows_core::Interface::vtable(self).OMGetBlendState)(
                        windows_core::Interface::as_raw(self),
                        ppblendstate.unwrap_or(core::mem::zeroed()) as _,
                        blendfactor.unwrap_or(core::mem::zeroed()) as _,
                        psamplemask.unwrap_or(core::mem::zeroed()) as _,
                    );
                }
            }
            pub unsafe fn OMGetDepthStencilState(
                &self,
                ppdepthstencilstate: Option<*mut Option<ID3D11DepthStencilState>>,
                pstencilref: Option<*mut UINT>,
            ) {
                unsafe {
                    (windows_core::Interface::vtable(self).OMGetDepthStencilState)(
                        windows_core::Interface::as_raw(self),
                        ppdepthstencilstate.unwrap_or(core::mem::zeroed()) as _,
                        pstencilref.unwrap_or(core::mem::zeroed()) as _,
                    );
                }
            }
            pub unsafe fn SOGetTargets(&self, numbuffers: UINT, ppsotargets: Option<*mut Option<ID3D11Buffer>>) {
                unsafe {
                    (windows_core::Interface::vtable(self).SOGetTargets)(
                        windows_core::Interface::as_raw(self),
                        numbuffers,
                        ppsotargets.unwrap_or(core::mem::zeroed()) as _,
                    );
                }
            }
            pub unsafe fn RSGetState(&self, pprasterizerstate: *mut Option<ID3D11RasterizerState>) {
                unsafe {
                    (windows_core::Interface::vtable(self).RSGetState)(
                        windows_core::Interface::as_raw(self),
                        pprasterizerstate as _,
                    );
                }
            }
            pub unsafe fn RSGetViewports(&self, pnumviewports: *mut UINT, pviewports: Option<*mut D3D11_VIEWPORT>) {
                unsafe {
                    (windows_core::Interface::vtable(self).RSGetViewports)(
                        windows_core::Interface::as_raw(self),
                        pnumviewports as _,
                        pviewports.unwrap_or(core::mem::zeroed()) as _,
                    );
                }
            }
            pub unsafe fn RSGetScissorRects(&self, pnumrects: *mut UINT, prects: Option<*mut D3D11_RECT>) {
                unsafe {
                    (windows_core::Interface::vtable(self).RSGetScissorRects)(
                        windows_core::Interface::as_raw(self),
                        pnumrects as _,
                        prects.unwrap_or(core::mem::zeroed()) as _,
                    );
                }
            }
            pub unsafe fn HSGetShaderResources(
                &self,
                startslot: UINT,
                numviews: UINT,
                ppshaderresourceviews: Option<*mut Option<ID3D11ShaderResourceView>>,
            ) {
                unsafe {
                    (windows_core::Interface::vtable(self).HSGetShaderResources)(
                        windows_core::Interface::as_raw(self),
                        startslot,
                        numviews,
                        ppshaderresourceviews.unwrap_or(core::mem::zeroed()) as _,
                    );
                }
            }
            pub unsafe fn HSGetShader(
                &self,
                pphullshader: *mut Option<ID3D11HullShader>,
                ppclassinstances: Option<*mut Option<ID3D11ClassInstance>>,
                pnumclassinstances: Option<*mut UINT>,
            ) {
                unsafe {
                    (windows_core::Interface::vtable(self).HSGetShader)(
                        windows_core::Interface::as_raw(self),
                        pphullshader as _,
                        ppclassinstances.unwrap_or(core::mem::zeroed()) as _,
                        pnumclassinstances.unwrap_or(core::mem::zeroed()) as _,
                    );
                }
            }
            pub unsafe fn HSGetSamplers(
                &self,
                startslot: UINT,
                numsamplers: UINT,
                ppsamplers: Option<*mut Option<ID3D11SamplerState>>,
            ) {
                unsafe {
                    (windows_core::Interface::vtable(self).HSGetSamplers)(
                        windows_core::Interface::as_raw(self),
                        startslot,
                        numsamplers,
                        ppsamplers.unwrap_or(core::mem::zeroed()) as _,
                    );
                }
            }
            pub unsafe fn HSGetConstantBuffers(
                &self,
                startslot: UINT,
                numbuffers: UINT,
                ppconstantbuffers: Option<*mut Option<ID3D11Buffer>>,
            ) {
                unsafe {
                    (windows_core::Interface::vtable(self).HSGetConstantBuffers)(
                        windows_core::Interface::as_raw(self),
                        startslot,
                        numbuffers,
                        ppconstantbuffers.unwrap_or(core::mem::zeroed()) as _,
                    );
                }
            }
            pub unsafe fn DSGetShaderResources(
                &self,
                startslot: UINT,
                numviews: UINT,
                ppshaderresourceviews: Option<*mut Option<ID3D11ShaderResourceView>>,
            ) {
                unsafe {
                    (windows_core::Interface::vtable(self).DSGetShaderResources)(
                        windows_core::Interface::as_raw(self),
                        startslot,
                        numviews,
                        ppshaderresourceviews.unwrap_or(core::mem::zeroed()) as _,
                    );
                }
            }
            pub unsafe fn DSGetShader(
                &self,
                ppdomainshader: *mut Option<ID3D11DomainShader>,
                ppclassinstances: Option<*mut Option<ID3D11ClassInstance>>,
                pnumclassinstances: Option<*mut UINT>,
            ) {
                unsafe {
                    (windows_core::Interface::vtable(self).DSGetShader)(
                        windows_core::Interface::as_raw(self),
                        ppdomainshader as _,
                        ppclassinstances.unwrap_or(core::mem::zeroed()) as _,
                        pnumclassinstances.unwrap_or(core::mem::zeroed()) as _,
                    );
                }
            }
            pub unsafe fn DSGetSamplers(
                &self,
                startslot: UINT,
                numsamplers: UINT,
                ppsamplers: Option<*mut Option<ID3D11SamplerState>>,
            ) {
                unsafe {
                    (windows_core::Interface::vtable(self).DSGetSamplers)(
                        windows_core::Interface::as_raw(self),
                        startslot,
                        numsamplers,
                        ppsamplers.unwrap_or(core::mem::zeroed()) as _,
                    );
                }
            }
            pub unsafe fn DSGetConstantBuffers(
                &self,
                startslot: UINT,
                numbuffers: UINT,
                ppconstantbuffers: Option<*mut Option<ID3D11Buffer>>,
            ) {
                unsafe {
                    (windows_core::Interface::vtable(self).DSGetConstantBuffers)(
                        windows_core::Interface::as_raw(self),
                        startslot,
                        numbuffers,
                        ppconstantbuffers.unwrap_or(core::mem::zeroed()) as _,
                    );
                }
            }
            pub unsafe fn CSGetShaderResources(
                &self,
                startslot: UINT,
                numviews: UINT,
                ppshaderresourceviews: Option<*mut Option<ID3D11ShaderResourceView>>,
            ) {
                unsafe {
                    (windows_core::Interface::vtable(self).CSGetShaderResources)(
                        windows_core::Interface::as_raw(self),
                        startslot,
                        numviews,
                        ppshaderresourceviews.unwrap_or(core::mem::zeroed()) as _,
                    );
                }
            }
            pub unsafe fn CSGetUnorderedAccessViews(
                &self,
                startslot: UINT,
                numuavs: UINT,
                ppunorderedaccessviews: Option<*mut Option<ID3D11UnorderedAccessView>>,
            ) {
                unsafe {
                    (windows_core::Interface::vtable(self).CSGetUnorderedAccessViews)(
                        windows_core::Interface::as_raw(self),
                        startslot,
                        numuavs,
                        ppunorderedaccessviews.unwrap_or(core::mem::zeroed()) as _,
                    );
                }
            }
            pub unsafe fn CSGetShader(
                &self,
                ppcomputeshader: *mut Option<ID3D11ComputeShader>,
                ppclassinstances: Option<*mut Option<ID3D11ClassInstance>>,
                pnumclassinstances: Option<*mut UINT>,
            ) {
                unsafe {
                    (windows_core::Interface::vtable(self).CSGetShader)(
                        windows_core::Interface::as_raw(self),
                        ppcomputeshader as _,
                        ppclassinstances.unwrap_or(core::mem::zeroed()) as _,
                        pnumclassinstances.unwrap_or(core::mem::zeroed()) as _,
                    );
                }
            }
            pub unsafe fn CSGetSamplers(
                &self,
                startslot: UINT,
                numsamplers: UINT,
                ppsamplers: Option<*mut Option<ID3D11SamplerState>>,
            ) {
                unsafe {
                    (windows_core::Interface::vtable(self).CSGetSamplers)(
                        windows_core::Interface::as_raw(self),
                        startslot,
                        numsamplers,
                        ppsamplers.unwrap_or(core::mem::zeroed()) as _,
                    );
                }
            }
            pub unsafe fn CSGetConstantBuffers(
                &self,
                startslot: UINT,
                numbuffers: UINT,
                ppconstantbuffers: Option<*mut Option<ID3D11Buffer>>,
            ) {
                unsafe {
                    (windows_core::Interface::vtable(self).CSGetConstantBuffers)(
                        windows_core::Interface::as_raw(self),
                        startslot,
                        numbuffers,
                        ppconstantbuffers.unwrap_or(core::mem::zeroed()) as _,
                    );
                }
            }
            pub unsafe fn ClearState(&self) {
                unsafe {
                    (windows_core::Interface::vtable(self).ClearState)(windows_core::Interface::as_raw(self));
                }
            }
            pub unsafe fn Flush(&self) {
                unsafe {
                    (windows_core::Interface::vtable(self).Flush)(windows_core::Interface::as_raw(self));
                }
            }
            pub unsafe fn GetType(&self) -> D3D11_DEVICE_CONTEXT_TYPE {
                unsafe { (windows_core::Interface::vtable(self).GetType)(windows_core::Interface::as_raw(self)) }
            }
            pub unsafe fn GetContextFlags(&self) -> UINT {
                unsafe {
                    (windows_core::Interface::vtable(self).GetContextFlags)(windows_core::Interface::as_raw(self))
                }
            }
            pub unsafe fn FinishCommandList(
                &self,
                restoredeferredcontextstate: bool,
                ppcommandlist: Option<*mut Option<ID3D11CommandList>>,
            ) -> windows_core::HRESULT {
                unsafe {
                    (windows_core::Interface::vtable(self).FinishCommandList)(
                        windows_core::Interface::as_raw(self),
                        restoredeferredcontextstate.into(),
                        ppcommandlist.unwrap_or(core::mem::zeroed()) as _,
                    )
                }
            }
        }
        #[repr(C)]
        pub struct ID3D11DeviceContext_Vtbl {
            pub base__: ID3D11DeviceChild_Vtbl,
            pub VSSetConstantBuffers:
                unsafe extern "system" fn(*mut core::ffi::c_void, UINT, UINT, *const *mut core::ffi::c_void),
            pub PSSetShaderResources:
                unsafe extern "system" fn(*mut core::ffi::c_void, UINT, UINT, *const *mut core::ffi::c_void),
            pub PSSetShader: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *mut core::ffi::c_void,
                *const *mut core::ffi::c_void,
                UINT,
            ),
            pub PSSetSamplers:
                unsafe extern "system" fn(*mut core::ffi::c_void, UINT, UINT, *const *mut core::ffi::c_void),
            pub VSSetShader: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *mut core::ffi::c_void,
                *const *mut core::ffi::c_void,
                UINT,
            ),
            pub DrawIndexed: unsafe extern "system" fn(*mut core::ffi::c_void, UINT, UINT, INT),
            pub Draw: unsafe extern "system" fn(*mut core::ffi::c_void, UINT, UINT),
            pub Map: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *mut core::ffi::c_void,
                UINT,
                D3D11_MAP,
                UINT,
                *mut D3D11_MAPPED_SUBRESOURCE,
            ) -> windows_core::HRESULT,
            pub Unmap: unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, UINT),
            pub PSSetConstantBuffers:
                unsafe extern "system" fn(*mut core::ffi::c_void, UINT, UINT, *const *mut core::ffi::c_void),
            pub IASetInputLayout: unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void),
            pub IASetVertexBuffers: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                UINT,
                UINT,
                *const *mut core::ffi::c_void,
                *const UINT,
                *const UINT,
            ),
            pub IASetIndexBuffer:
                unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, DXGI_FORMAT, UINT),
            pub DrawIndexedInstanced: unsafe extern "system" fn(*mut core::ffi::c_void, UINT, UINT, UINT, INT, UINT),
            pub DrawInstanced: unsafe extern "system" fn(*mut core::ffi::c_void, UINT, UINT, UINT, UINT),
            pub GSSetConstantBuffers:
                unsafe extern "system" fn(*mut core::ffi::c_void, UINT, UINT, *const *mut core::ffi::c_void),
            pub GSSetShader: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *mut core::ffi::c_void,
                *const *mut core::ffi::c_void,
                UINT,
            ),
            pub IASetPrimitiveTopology: unsafe extern "system" fn(*mut core::ffi::c_void, D3D11_PRIMITIVE_TOPOLOGY),
            pub VSSetShaderResources:
                unsafe extern "system" fn(*mut core::ffi::c_void, UINT, UINT, *const *mut core::ffi::c_void),
            pub VSSetSamplers:
                unsafe extern "system" fn(*mut core::ffi::c_void, UINT, UINT, *const *mut core::ffi::c_void),
            pub Begin: unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void),
            pub End: unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void),
            pub GetData: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *mut core::ffi::c_void,
                *mut core::ffi::c_void,
                UINT,
                UINT,
            ) -> windows_core::HRESULT,
            pub SetPredication:
                unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, windows_core::BOOL),
            pub GSSetShaderResources:
                unsafe extern "system" fn(*mut core::ffi::c_void, UINT, UINT, *const *mut core::ffi::c_void),
            pub GSSetSamplers:
                unsafe extern "system" fn(*mut core::ffi::c_void, UINT, UINT, *const *mut core::ffi::c_void),
            pub OMSetRenderTargets: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                UINT,
                *const *mut core::ffi::c_void,
                *mut core::ffi::c_void,
            ),
            pub OMSetRenderTargetsAndUnorderedAccessViews: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                UINT,
                *const *mut core::ffi::c_void,
                *mut core::ffi::c_void,
                UINT,
                UINT,
                *const *mut core::ffi::c_void,
                *const UINT,
            ),
            pub OMSetBlendState:
                unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, *const FLOAT, UINT),
            pub OMSetDepthStencilState: unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, UINT),
            pub SOSetTargets:
                unsafe extern "system" fn(*mut core::ffi::c_void, UINT, *const *mut core::ffi::c_void, *const UINT),
            pub DrawAuto: unsafe extern "system" fn(*mut core::ffi::c_void),
            pub DrawIndexedInstancedIndirect:
                unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, UINT),
            pub DrawInstancedIndirect: unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, UINT),
            pub Dispatch: unsafe extern "system" fn(*mut core::ffi::c_void, UINT, UINT, UINT),
            pub DispatchIndirect: unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, UINT),
            pub RSSetState: unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void),
            pub RSSetViewports: unsafe extern "system" fn(*mut core::ffi::c_void, UINT, *const D3D11_VIEWPORT),
            pub RSSetScissorRects: unsafe extern "system" fn(*mut core::ffi::c_void, UINT, *const D3D11_RECT),
            pub CopySubresourceRegion: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *mut core::ffi::c_void,
                UINT,
                UINT,
                UINT,
                UINT,
                *mut core::ffi::c_void,
                UINT,
                *const D3D11_BOX,
            ),
            pub CopyResource:
                unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, *mut core::ffi::c_void),
            pub UpdateSubresource: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *mut core::ffi::c_void,
                UINT,
                *const D3D11_BOX,
                *const core::ffi::c_void,
                UINT,
                UINT,
            ),
            pub CopyStructureCount:
                unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, UINT, *mut core::ffi::c_void),
            pub ClearRenderTargetView:
                unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, *const FLOAT),
            pub ClearUnorderedAccessViewUint:
                unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, *const UINT),
            pub ClearUnorderedAccessViewFloat:
                unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, *const FLOAT),
            pub ClearDepthStencilView:
                unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, UINT, FLOAT, UINT8),
            pub GenerateMips: unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void),
            pub SetResourceMinLOD: unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, FLOAT),
            pub GetResourceMinLOD: unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> FLOAT,
            pub ResolveSubresource: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *mut core::ffi::c_void,
                UINT,
                *mut core::ffi::c_void,
                UINT,
                DXGI_FORMAT,
            ),
            pub ExecuteCommandList:
                unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, windows_core::BOOL),
            pub HSSetShaderResources:
                unsafe extern "system" fn(*mut core::ffi::c_void, UINT, UINT, *const *mut core::ffi::c_void),
            pub HSSetShader: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *mut core::ffi::c_void,
                *const *mut core::ffi::c_void,
                UINT,
            ),
            pub HSSetSamplers:
                unsafe extern "system" fn(*mut core::ffi::c_void, UINT, UINT, *const *mut core::ffi::c_void),
            pub HSSetConstantBuffers:
                unsafe extern "system" fn(*mut core::ffi::c_void, UINT, UINT, *const *mut core::ffi::c_void),
            pub DSSetShaderResources:
                unsafe extern "system" fn(*mut core::ffi::c_void, UINT, UINT, *const *mut core::ffi::c_void),
            pub DSSetShader: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *mut core::ffi::c_void,
                *const *mut core::ffi::c_void,
                UINT,
            ),
            pub DSSetSamplers:
                unsafe extern "system" fn(*mut core::ffi::c_void, UINT, UINT, *const *mut core::ffi::c_void),
            pub DSSetConstantBuffers:
                unsafe extern "system" fn(*mut core::ffi::c_void, UINT, UINT, *const *mut core::ffi::c_void),
            pub CSSetShaderResources:
                unsafe extern "system" fn(*mut core::ffi::c_void, UINT, UINT, *const *mut core::ffi::c_void),
            pub CSSetUnorderedAccessViews: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                UINT,
                UINT,
                *const *mut core::ffi::c_void,
                *const UINT,
            ),
            pub CSSetShader: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *mut core::ffi::c_void,
                *const *mut core::ffi::c_void,
                UINT,
            ),
            pub CSSetSamplers:
                unsafe extern "system" fn(*mut core::ffi::c_void, UINT, UINT, *const *mut core::ffi::c_void),
            pub CSSetConstantBuffers:
                unsafe extern "system" fn(*mut core::ffi::c_void, UINT, UINT, *const *mut core::ffi::c_void),
            pub VSGetConstantBuffers:
                unsafe extern "system" fn(*mut core::ffi::c_void, UINT, UINT, *mut *mut core::ffi::c_void),
            pub PSGetShaderResources:
                unsafe extern "system" fn(*mut core::ffi::c_void, UINT, UINT, *mut *mut core::ffi::c_void),
            pub PSGetShader: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *mut *mut core::ffi::c_void,
                *mut *mut core::ffi::c_void,
                *mut UINT,
            ),
            pub PSGetSamplers:
                unsafe extern "system" fn(*mut core::ffi::c_void, UINT, UINT, *mut *mut core::ffi::c_void),
            pub VSGetShader: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *mut *mut core::ffi::c_void,
                *mut *mut core::ffi::c_void,
                *mut UINT,
            ),
            pub PSGetConstantBuffers:
                unsafe extern "system" fn(*mut core::ffi::c_void, UINT, UINT, *mut *mut core::ffi::c_void),
            pub IAGetInputLayout: unsafe extern "system" fn(*mut core::ffi::c_void, *mut *mut core::ffi::c_void),
            pub IAGetVertexBuffers: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                UINT,
                UINT,
                *mut *mut core::ffi::c_void,
                *mut UINT,
                *mut UINT,
            ),
            pub IAGetIndexBuffer: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *mut *mut core::ffi::c_void,
                *mut DXGI_FORMAT,
                *mut UINT,
            ),
            pub GSGetConstantBuffers:
                unsafe extern "system" fn(*mut core::ffi::c_void, UINT, UINT, *mut *mut core::ffi::c_void),
            pub GSGetShader: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *mut *mut core::ffi::c_void,
                *mut *mut core::ffi::c_void,
                *mut UINT,
            ),
            pub IAGetPrimitiveTopology:
                unsafe extern "system" fn(*mut core::ffi::c_void, *mut D3D11_PRIMITIVE_TOPOLOGY),
            pub VSGetShaderResources:
                unsafe extern "system" fn(*mut core::ffi::c_void, UINT, UINT, *mut *mut core::ffi::c_void),
            pub VSGetSamplers:
                unsafe extern "system" fn(*mut core::ffi::c_void, UINT, UINT, *mut *mut core::ffi::c_void),
            pub GetPredication:
                unsafe extern "system" fn(*mut core::ffi::c_void, *mut *mut core::ffi::c_void, *mut windows_core::BOOL),
            pub GSGetShaderResources:
                unsafe extern "system" fn(*mut core::ffi::c_void, UINT, UINT, *mut *mut core::ffi::c_void),
            pub GSGetSamplers:
                unsafe extern "system" fn(*mut core::ffi::c_void, UINT, UINT, *mut *mut core::ffi::c_void),
            pub OMGetRenderTargets: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                UINT,
                *mut *mut core::ffi::c_void,
                *mut *mut core::ffi::c_void,
            ),
            pub OMGetRenderTargetsAndUnorderedAccessViews: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                UINT,
                *mut *mut core::ffi::c_void,
                *mut *mut core::ffi::c_void,
                UINT,
                UINT,
                *mut *mut core::ffi::c_void,
            ),
            pub OMGetBlendState:
                unsafe extern "system" fn(*mut core::ffi::c_void, *mut *mut core::ffi::c_void, *mut FLOAT, *mut UINT),
            pub OMGetDepthStencilState:
                unsafe extern "system" fn(*mut core::ffi::c_void, *mut *mut core::ffi::c_void, *mut UINT),
            pub SOGetTargets: unsafe extern "system" fn(*mut core::ffi::c_void, UINT, *mut *mut core::ffi::c_void),
            pub RSGetState: unsafe extern "system" fn(*mut core::ffi::c_void, *mut *mut core::ffi::c_void),
            pub RSGetViewports: unsafe extern "system" fn(*mut core::ffi::c_void, *mut UINT, *mut D3D11_VIEWPORT),
            pub RSGetScissorRects: unsafe extern "system" fn(*mut core::ffi::c_void, *mut UINT, *mut D3D11_RECT),
            pub HSGetShaderResources:
                unsafe extern "system" fn(*mut core::ffi::c_void, UINT, UINT, *mut *mut core::ffi::c_void),
            pub HSGetShader: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *mut *mut core::ffi::c_void,
                *mut *mut core::ffi::c_void,
                *mut UINT,
            ),
            pub HSGetSamplers:
                unsafe extern "system" fn(*mut core::ffi::c_void, UINT, UINT, *mut *mut core::ffi::c_void),
            pub HSGetConstantBuffers:
                unsafe extern "system" fn(*mut core::ffi::c_void, UINT, UINT, *mut *mut core::ffi::c_void),
            pub DSGetShaderResources:
                unsafe extern "system" fn(*mut core::ffi::c_void, UINT, UINT, *mut *mut core::ffi::c_void),
            pub DSGetShader: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *mut *mut core::ffi::c_void,
                *mut *mut core::ffi::c_void,
                *mut UINT,
            ),
            pub DSGetSamplers:
                unsafe extern "system" fn(*mut core::ffi::c_void, UINT, UINT, *mut *mut core::ffi::c_void),
            pub DSGetConstantBuffers:
                unsafe extern "system" fn(*mut core::ffi::c_void, UINT, UINT, *mut *mut core::ffi::c_void),
            pub CSGetShaderResources:
                unsafe extern "system" fn(*mut core::ffi::c_void, UINT, UINT, *mut *mut core::ffi::c_void),
            pub CSGetUnorderedAccessViews:
                unsafe extern "system" fn(*mut core::ffi::c_void, UINT, UINT, *mut *mut core::ffi::c_void),
            pub CSGetShader: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *mut *mut core::ffi::c_void,
                *mut *mut core::ffi::c_void,
                *mut UINT,
            ),
            pub CSGetSamplers:
                unsafe extern "system" fn(*mut core::ffi::c_void, UINT, UINT, *mut *mut core::ffi::c_void),
            pub CSGetConstantBuffers:
                unsafe extern "system" fn(*mut core::ffi::c_void, UINT, UINT, *mut *mut core::ffi::c_void),
            pub ClearState: unsafe extern "system" fn(*mut core::ffi::c_void),
            pub Flush: unsafe extern "system" fn(*mut core::ffi::c_void),
            pub GetType: unsafe extern "system" fn(*mut core::ffi::c_void) -> D3D11_DEVICE_CONTEXT_TYPE,
            pub GetContextFlags: unsafe extern "system" fn(*mut core::ffi::c_void) -> UINT,
            pub FinishCommandList: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                windows_core::BOOL,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
        }
        windows_core::imp::define_interface!(
            ID3D11DomainShader,
            ID3D11DomainShader_Vtbl,
            0xf582c508_0f36_490c_9977_31eece268cfa
        );
        impl core::ops::Deref for ID3D11DomainShader {
            type Target = ID3D11DeviceChild;
            fn deref(&self) -> &Self::Target {
                unsafe { core::mem::transmute(self) }
            }
        }
        windows_core::imp::interface_hierarchy!(ID3D11DomainShader, windows_core::IUnknown, ID3D11DeviceChild);
        #[repr(C)]
        pub struct ID3D11DomainShader_Vtbl {
            pub base__: ID3D11DeviceChild_Vtbl,
        }
        windows_core::imp::define_interface!(
            ID3D11GeometryShader,
            ID3D11GeometryShader_Vtbl,
            0x38325b96_effb_4022_ba02_2e795b70275c
        );
        impl core::ops::Deref for ID3D11GeometryShader {
            type Target = ID3D11DeviceChild;
            fn deref(&self) -> &Self::Target {
                unsafe { core::mem::transmute(self) }
            }
        }
        windows_core::imp::interface_hierarchy!(ID3D11GeometryShader, windows_core::IUnknown, ID3D11DeviceChild);
        #[repr(C)]
        pub struct ID3D11GeometryShader_Vtbl {
            pub base__: ID3D11DeviceChild_Vtbl,
        }
        windows_core::imp::define_interface!(
            ID3D11HullShader,
            ID3D11HullShader_Vtbl,
            0x8e5c6061_628a_4c8e_8264_bbe45cb3d5dd
        );
        impl core::ops::Deref for ID3D11HullShader {
            type Target = ID3D11DeviceChild;
            fn deref(&self) -> &Self::Target {
                unsafe { core::mem::transmute(self) }
            }
        }
        windows_core::imp::interface_hierarchy!(ID3D11HullShader, windows_core::IUnknown, ID3D11DeviceChild);
        #[repr(C)]
        pub struct ID3D11HullShader_Vtbl {
            pub base__: ID3D11DeviceChild_Vtbl,
        }
        windows_core::imp::define_interface!(
            ID3D11InputLayout,
            ID3D11InputLayout_Vtbl,
            0xe4819ddc_4cf0_4025_bd26_5de82a3e07b7
        );
        impl core::ops::Deref for ID3D11InputLayout {
            type Target = ID3D11DeviceChild;
            fn deref(&self) -> &Self::Target {
                unsafe { core::mem::transmute(self) }
            }
        }
        windows_core::imp::interface_hierarchy!(ID3D11InputLayout, windows_core::IUnknown, ID3D11DeviceChild);
        #[repr(C)]
        pub struct ID3D11InputLayout_Vtbl {
            pub base__: ID3D11DeviceChild_Vtbl,
        }
        windows_core::imp::define_interface!(
            ID3D11PixelShader,
            ID3D11PixelShader_Vtbl,
            0xea82e40d_51dc_4f33_93d4_db7c9125ae8c
        );
        impl core::ops::Deref for ID3D11PixelShader {
            type Target = ID3D11DeviceChild;
            fn deref(&self) -> &Self::Target {
                unsafe { core::mem::transmute(self) }
            }
        }
        windows_core::imp::interface_hierarchy!(ID3D11PixelShader, windows_core::IUnknown, ID3D11DeviceChild);
        #[repr(C)]
        pub struct ID3D11PixelShader_Vtbl {
            pub base__: ID3D11DeviceChild_Vtbl,
        }
        windows_core::imp::define_interface!(
            ID3D11Predicate,
            ID3D11Predicate_Vtbl,
            0x9eb576dd_9f77_4d86_81aa_8bab5fe490e2
        );
        impl core::ops::Deref for ID3D11Predicate {
            type Target = ID3D11Query;
            fn deref(&self) -> &Self::Target {
                unsafe { core::mem::transmute(self) }
            }
        }
        windows_core::imp::interface_hierarchy!(
            ID3D11Predicate,
            windows_core::IUnknown,
            ID3D11DeviceChild,
            ID3D11Asynchronous,
            ID3D11Query
        );
        #[repr(C)]
        pub struct ID3D11Predicate_Vtbl {
            pub base__: ID3D11Query_Vtbl,
        }
        windows_core::imp::define_interface!(ID3D11Query, ID3D11Query_Vtbl, 0xd6c00747_87b7_425e_b84d_44d108560afd);
        impl core::ops::Deref for ID3D11Query {
            type Target = ID3D11Asynchronous;
            fn deref(&self) -> &Self::Target {
                unsafe { core::mem::transmute(self) }
            }
        }
        windows_core::imp::interface_hierarchy!(
            ID3D11Query,
            windows_core::IUnknown,
            ID3D11DeviceChild,
            ID3D11Asynchronous
        );
        #[repr(C)]
        pub struct ID3D11Query_Vtbl {
            pub base__: ID3D11Asynchronous_Vtbl,
            GetDesc: usize,
        }
        windows_core::imp::define_interface!(
            ID3D11RasterizerState,
            ID3D11RasterizerState_Vtbl,
            0x9bb4ab81_ab1a_4d8f_b506_fc04200b6ee7
        );
        impl core::ops::Deref for ID3D11RasterizerState {
            type Target = ID3D11DeviceChild;
            fn deref(&self) -> &Self::Target {
                unsafe { core::mem::transmute(self) }
            }
        }
        windows_core::imp::interface_hierarchy!(ID3D11RasterizerState, windows_core::IUnknown, ID3D11DeviceChild);
        #[repr(C)]
        pub struct ID3D11RasterizerState_Vtbl {
            pub base__: ID3D11DeviceChild_Vtbl,
            GetDesc: usize,
        }
        windows_core::imp::define_interface!(
            ID3D11RenderTargetView,
            ID3D11RenderTargetView_Vtbl,
            0xdfdba067_0b8d_4865_875b_d7b4516cc164
        );
        impl core::ops::Deref for ID3D11RenderTargetView {
            type Target = ID3D11View;
            fn deref(&self) -> &Self::Target {
                unsafe { core::mem::transmute(self) }
            }
        }
        windows_core::imp::interface_hierarchy!(
            ID3D11RenderTargetView,
            windows_core::IUnknown,
            ID3D11DeviceChild,
            ID3D11View
        );
        impl ID3D11RenderTargetView {
            pub unsafe fn GetDesc(&self, pdesc: *mut D3D11_RENDER_TARGET_VIEW_DESC) {
                unsafe {
                    (windows_core::Interface::vtable(self).GetDesc)(windows_core::Interface::as_raw(self), pdesc as _);
                }
            }
        }
        #[repr(C)]
        pub struct ID3D11RenderTargetView_Vtbl {
            pub base__: ID3D11View_Vtbl,
            pub GetDesc: unsafe extern "system" fn(*mut core::ffi::c_void, *mut D3D11_RENDER_TARGET_VIEW_DESC),
        }
        windows_core::imp::define_interface!(
            ID3D11Resource,
            ID3D11Resource_Vtbl,
            0xdc8e63f3_d12b_4952_b47b_5e45026a862d
        );
        impl core::ops::Deref for ID3D11Resource {
            type Target = ID3D11DeviceChild;
            fn deref(&self) -> &Self::Target {
                unsafe { core::mem::transmute(self) }
            }
        }
        windows_core::imp::interface_hierarchy!(ID3D11Resource, windows_core::IUnknown, ID3D11DeviceChild);
        #[repr(C)]
        pub struct ID3D11Resource_Vtbl {
            pub base__: ID3D11DeviceChild_Vtbl,
            GetType: usize,
            SetEvictionPriority: usize,
            GetEvictionPriority: usize,
        }
        windows_core::imp::define_interface!(
            ID3D11SamplerState,
            ID3D11SamplerState_Vtbl,
            0xda6fea51_564c_4487_9810_f0d0f9b4e3a5
        );
        impl core::ops::Deref for ID3D11SamplerState {
            type Target = ID3D11DeviceChild;
            fn deref(&self) -> &Self::Target {
                unsafe { core::mem::transmute(self) }
            }
        }
        windows_core::imp::interface_hierarchy!(ID3D11SamplerState, windows_core::IUnknown, ID3D11DeviceChild);
        #[repr(C)]
        pub struct ID3D11SamplerState_Vtbl {
            pub base__: ID3D11DeviceChild_Vtbl,
            GetDesc: usize,
        }
        windows_core::imp::define_interface!(
            ID3D11ShaderResourceView,
            ID3D11ShaderResourceView_Vtbl,
            0xb0e06fe0_8192_4e1a_b1ca_36d7414710b2
        );
        impl core::ops::Deref for ID3D11ShaderResourceView {
            type Target = ID3D11View;
            fn deref(&self) -> &Self::Target {
                unsafe { core::mem::transmute(self) }
            }
        }
        windows_core::imp::interface_hierarchy!(
            ID3D11ShaderResourceView,
            windows_core::IUnknown,
            ID3D11DeviceChild,
            ID3D11View
        );
        #[repr(C)]
        pub struct ID3D11ShaderResourceView_Vtbl {
            pub base__: ID3D11View_Vtbl,
            GetDesc: usize,
        }
        windows_core::imp::define_interface!(
            ID3D11Texture1D,
            ID3D11Texture1D_Vtbl,
            0xf8fb5c27_c6b3_4f75_a4c8_439af2ef564c
        );
        impl core::ops::Deref for ID3D11Texture1D {
            type Target = ID3D11Resource;
            fn deref(&self) -> &Self::Target {
                unsafe { core::mem::transmute(self) }
            }
        }
        windows_core::imp::interface_hierarchy!(
            ID3D11Texture1D,
            windows_core::IUnknown,
            ID3D11DeviceChild,
            ID3D11Resource
        );
        #[repr(C)]
        pub struct ID3D11Texture1D_Vtbl {
            pub base__: ID3D11Resource_Vtbl,
            GetDesc: usize,
        }
        windows_core::imp::define_interface!(
            ID3D11Texture2D,
            ID3D11Texture2D_Vtbl,
            0x6f15aaf2_d208_4e89_9ab4_489535d34f9c
        );
        impl core::ops::Deref for ID3D11Texture2D {
            type Target = ID3D11Resource;
            fn deref(&self) -> &Self::Target {
                unsafe { core::mem::transmute(self) }
            }
        }
        windows_core::imp::interface_hierarchy!(
            ID3D11Texture2D,
            windows_core::IUnknown,
            ID3D11DeviceChild,
            ID3D11Resource
        );
        impl ID3D11Texture2D {
            pub unsafe fn GetDesc(&self, pdesc: *mut D3D11_TEXTURE2D_DESC) {
                unsafe {
                    (windows_core::Interface::vtable(self).GetDesc)(windows_core::Interface::as_raw(self), pdesc as _);
                }
            }
        }
        #[repr(C)]
        pub struct ID3D11Texture2D_Vtbl {
            pub base__: ID3D11Resource_Vtbl,
            pub GetDesc: unsafe extern "system" fn(*mut core::ffi::c_void, *mut D3D11_TEXTURE2D_DESC),
        }
        windows_core::imp::define_interface!(
            ID3D11Texture3D,
            ID3D11Texture3D_Vtbl,
            0x037e866e_f56d_4357_a8af_9dabbe6e250e
        );
        impl core::ops::Deref for ID3D11Texture3D {
            type Target = ID3D11Resource;
            fn deref(&self) -> &Self::Target {
                unsafe { core::mem::transmute(self) }
            }
        }
        windows_core::imp::interface_hierarchy!(
            ID3D11Texture3D,
            windows_core::IUnknown,
            ID3D11DeviceChild,
            ID3D11Resource
        );
        #[repr(C)]
        pub struct ID3D11Texture3D_Vtbl {
            pub base__: ID3D11Resource_Vtbl,
            GetDesc: usize,
        }
        windows_core::imp::define_interface!(
            ID3D11UnorderedAccessView,
            ID3D11UnorderedAccessView_Vtbl,
            0x28acf509_7f5c_48f6_8611_f316010a6380
        );
        impl core::ops::Deref for ID3D11UnorderedAccessView {
            type Target = ID3D11View;
            fn deref(&self) -> &Self::Target {
                unsafe { core::mem::transmute(self) }
            }
        }
        windows_core::imp::interface_hierarchy!(
            ID3D11UnorderedAccessView,
            windows_core::IUnknown,
            ID3D11DeviceChild,
            ID3D11View
        );
        #[repr(C)]
        pub struct ID3D11UnorderedAccessView_Vtbl {
            pub base__: ID3D11View_Vtbl,
            GetDesc: usize,
        }
        windows_core::imp::define_interface!(
            ID3D11VertexShader,
            ID3D11VertexShader_Vtbl,
            0x3b301d64_d678_4289_8897_22f8928b72f3
        );
        impl core::ops::Deref for ID3D11VertexShader {
            type Target = ID3D11DeviceChild;
            fn deref(&self) -> &Self::Target {
                unsafe { core::mem::transmute(self) }
            }
        }
        windows_core::imp::interface_hierarchy!(ID3D11VertexShader, windows_core::IUnknown, ID3D11DeviceChild);
        #[repr(C)]
        pub struct ID3D11VertexShader_Vtbl {
            pub base__: ID3D11DeviceChild_Vtbl,
        }
        windows_core::imp::define_interface!(ID3D11View, ID3D11View_Vtbl, 0x839d1216_bb2e_412b_b7f4_a9dbebe08ed1);
        impl core::ops::Deref for ID3D11View {
            type Target = ID3D11DeviceChild;
            fn deref(&self) -> &Self::Target {
                unsafe { core::mem::transmute(self) }
            }
        }
        windows_core::imp::interface_hierarchy!(ID3D11View, windows_core::IUnknown, ID3D11DeviceChild);
        #[repr(C)]
        pub struct ID3D11View_Vtbl {
            pub base__: ID3D11DeviceChild_Vtbl,
            GetResource: usize,
        }
        windows_core::imp::define_interface!(IDXGIAdapter, IDXGIAdapter_Vtbl, 0x2411e7e1_12ac_4ccf_bd14_9798e8534dc0);
        impl core::ops::Deref for IDXGIAdapter {
            type Target = IDXGIObject;
            fn deref(&self) -> &Self::Target {
                unsafe { core::mem::transmute(self) }
            }
        }
        windows_core::imp::interface_hierarchy!(IDXGIAdapter, windows_core::IUnknown, IDXGIObject);
        impl IDXGIAdapter {
            pub unsafe fn EnumOutputs(&self, output: UINT) -> windows_core::Result<IDXGIOutput> {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).EnumOutputs)(
                        windows_core::Interface::as_raw(self),
                        output,
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                }
            }
            pub unsafe fn GetDesc(&self, pdesc: *mut DXGI_ADAPTER_DESC) -> windows_core::HRESULT {
                unsafe {
                    (windows_core::Interface::vtable(self).GetDesc)(windows_core::Interface::as_raw(self), pdesc as _)
                }
            }
            pub unsafe fn CheckInterfaceSupport(
                &self,
                interfacename: *const windows_core::GUID,
                pumdversion: *mut LARGE_INTEGER,
            ) -> windows_core::HRESULT {
                unsafe {
                    (windows_core::Interface::vtable(self).CheckInterfaceSupport)(
                        windows_core::Interface::as_raw(self),
                        interfacename,
                        pumdversion as _,
                    )
                }
            }
        }
        #[repr(C)]
        pub struct IDXGIAdapter_Vtbl {
            pub base__: IDXGIObject_Vtbl,
            pub EnumOutputs: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                UINT,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub GetDesc:
                unsafe extern "system" fn(*mut core::ffi::c_void, *mut DXGI_ADAPTER_DESC) -> windows_core::HRESULT,
            pub CheckInterfaceSupport: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *const windows_core::GUID,
                *mut LARGE_INTEGER,
            ) -> windows_core::HRESULT,
        }
        windows_core::imp::define_interface!(IDXGIDevice, IDXGIDevice_Vtbl, 0x54ec77fa_1377_44e6_8c32_88fd5f44c84c);
        impl core::ops::Deref for IDXGIDevice {
            type Target = IDXGIObject;
            fn deref(&self) -> &Self::Target {
                unsafe { core::mem::transmute(self) }
            }
        }
        windows_core::imp::interface_hierarchy!(IDXGIDevice, windows_core::IUnknown, IDXGIObject);
        impl IDXGIDevice {
            pub unsafe fn GetAdapter(&self) -> windows_core::Result<IDXGIAdapter> {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).GetAdapter)(
                        windows_core::Interface::as_raw(self),
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                }
            }
            pub unsafe fn CreateSurface(
                &self,
                pdesc: *const DXGI_SURFACE_DESC,
                numsurfaces: UINT,
                usage: DXGI_USAGE,
                psharedresource: Option<*const DXGI_SHARED_RESOURCE>,
                ppsurface: *mut Option<IDXGISurface>,
            ) -> windows_core::HRESULT {
                unsafe {
                    (windows_core::Interface::vtable(self).CreateSurface)(
                        windows_core::Interface::as_raw(self),
                        pdesc,
                        numsurfaces,
                        usage,
                        psharedresource.unwrap_or(core::mem::zeroed()) as _,
                        ppsurface as _,
                    )
                }
            }
            pub unsafe fn QueryResourceResidency(
                &self,
                ppresources: *const Option<windows_core::IUnknown>,
                presidencystatus: *mut DXGI_RESIDENCY,
                numresources: UINT,
            ) -> windows_core::HRESULT {
                unsafe {
                    (windows_core::Interface::vtable(self).QueryResourceResidency)(
                        windows_core::Interface::as_raw(self),
                        ppresources as _,
                        presidencystatus as _,
                        numresources,
                    )
                }
            }
            pub unsafe fn SetGPUThreadPriority(&self, priority: INT) -> windows_core::HRESULT {
                unsafe {
                    (windows_core::Interface::vtable(self).SetGPUThreadPriority)(
                        windows_core::Interface::as_raw(self),
                        priority,
                    )
                }
            }
            pub unsafe fn GetGPUThreadPriority(&self) -> windows_core::Result<INT> {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).GetGPUThreadPriority)(
                        windows_core::Interface::as_raw(self),
                        &mut result__,
                    )
                    .map(|| result__)
                }
            }
        }
        #[repr(C)]
        pub struct IDXGIDevice_Vtbl {
            pub base__: IDXGIObject_Vtbl,
            pub GetAdapter:
                unsafe extern "system" fn(*mut core::ffi::c_void, *mut *mut core::ffi::c_void) -> windows_core::HRESULT,
            pub CreateSurface: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *const DXGI_SURFACE_DESC,
                UINT,
                DXGI_USAGE,
                *const DXGI_SHARED_RESOURCE,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub QueryResourceResidency: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *const *mut core::ffi::c_void,
                *mut DXGI_RESIDENCY,
                UINT,
            ) -> windows_core::HRESULT,
            pub SetGPUThreadPriority: unsafe extern "system" fn(*mut core::ffi::c_void, INT) -> windows_core::HRESULT,
            pub GetGPUThreadPriority:
                unsafe extern "system" fn(*mut core::ffi::c_void, *mut INT) -> windows_core::HRESULT,
        }
        windows_core::imp::define_interface!(IDXGIDevice1, IDXGIDevice1_Vtbl, 0x77db970f_6276_48ba_ba28_070143b4392c);
        impl core::ops::Deref for IDXGIDevice1 {
            type Target = IDXGIDevice;
            fn deref(&self) -> &Self::Target {
                unsafe { core::mem::transmute(self) }
            }
        }
        windows_core::imp::interface_hierarchy!(IDXGIDevice1, windows_core::IUnknown, IDXGIObject, IDXGIDevice);
        #[repr(C)]
        pub struct IDXGIDevice1_Vtbl {
            pub base__: IDXGIDevice_Vtbl,
            SetMaximumFrameLatency: usize,
            GetMaximumFrameLatency: usize,
        }
        windows_core::imp::define_interface!(IDXGIDevice2, IDXGIDevice2_Vtbl, 0x05008617_fbfd_4051_a790_144884b4f6a9);
        impl core::ops::Deref for IDXGIDevice2 {
            type Target = IDXGIDevice1;
            fn deref(&self) -> &Self::Target {
                unsafe { core::mem::transmute(self) }
            }
        }
        windows_core::imp::interface_hierarchy!(
            IDXGIDevice2,
            windows_core::IUnknown,
            IDXGIObject,
            IDXGIDevice,
            IDXGIDevice1
        );
        #[repr(C)]
        pub struct IDXGIDevice2_Vtbl {
            pub base__: IDXGIDevice1_Vtbl,
            OfferResources: usize,
            ReclaimResources: usize,
            EnqueueSetEvent: usize,
        }
        windows_core::imp::define_interface!(IDXGIDevice3, IDXGIDevice3_Vtbl, 0x6007896c_3244_4afd_bf18_a6d3beda5023);
        impl core::ops::Deref for IDXGIDevice3 {
            type Target = IDXGIDevice2;
            fn deref(&self) -> &Self::Target {
                unsafe { core::mem::transmute(self) }
            }
        }
        windows_core::imp::interface_hierarchy!(
            IDXGIDevice3,
            windows_core::IUnknown,
            IDXGIObject,
            IDXGIDevice,
            IDXGIDevice1,
            IDXGIDevice2
        );
        #[repr(C)]
        pub struct IDXGIDevice3_Vtbl {
            pub base__: IDXGIDevice2_Vtbl,
            Trim: usize,
        }
        windows_core::imp::define_interface!(IDXGIDevice4, IDXGIDevice4_Vtbl, 0x95b4f95f_d8da_4ca4_9ee6_3b76d5968a10);
        impl core::ops::Deref for IDXGIDevice4 {
            type Target = IDXGIDevice3;
            fn deref(&self) -> &Self::Target {
                unsafe { core::mem::transmute(self) }
            }
        }
        windows_core::imp::interface_hierarchy!(
            IDXGIDevice4,
            windows_core::IUnknown,
            IDXGIObject,
            IDXGIDevice,
            IDXGIDevice1,
            IDXGIDevice2,
            IDXGIDevice3
        );
        impl IDXGIDevice4 {
            pub unsafe fn OfferResources1(
                &self,
                numresources: UINT,
                ppresources: *const Option<IDXGIResource>,
                priority: DXGI_OFFER_RESOURCE_PRIORITY,
                flags: UINT,
            ) -> windows_core::HRESULT {
                unsafe {
                    (windows_core::Interface::vtable(self).OfferResources1)(
                        windows_core::Interface::as_raw(self),
                        numresources,
                        ppresources as _,
                        priority,
                        flags,
                    )
                }
            }
            pub unsafe fn ReclaimResources1(
                &self,
                numresources: UINT,
                ppresources: *const Option<IDXGIResource>,
                presults: *mut DXGI_RECLAIM_RESOURCE_RESULTS,
            ) -> windows_core::HRESULT {
                unsafe {
                    (windows_core::Interface::vtable(self).ReclaimResources1)(
                        windows_core::Interface::as_raw(self),
                        numresources,
                        ppresources as _,
                        presults as _,
                    )
                }
            }
        }
        #[repr(C)]
        pub struct IDXGIDevice4_Vtbl {
            pub base__: IDXGIDevice3_Vtbl,
            pub OfferResources1: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                UINT,
                *const *mut core::ffi::c_void,
                DXGI_OFFER_RESOURCE_PRIORITY,
                UINT,
            ) -> windows_core::HRESULT,
            pub ReclaimResources1: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                UINT,
                *const *mut core::ffi::c_void,
                *mut DXGI_RECLAIM_RESOURCE_RESULTS,
            ) -> windows_core::HRESULT,
        }
        windows_core::imp::define_interface!(
            IDXGIDeviceSubObject,
            IDXGIDeviceSubObject_Vtbl,
            0x3d3e0379_f9de_4d58_bb6c_18d62992f1a6
        );
        impl core::ops::Deref for IDXGIDeviceSubObject {
            type Target = IDXGIObject;
            fn deref(&self) -> &Self::Target {
                unsafe { core::mem::transmute(self) }
            }
        }
        windows_core::imp::interface_hierarchy!(IDXGIDeviceSubObject, windows_core::IUnknown, IDXGIObject);
        #[repr(C)]
        pub struct IDXGIDeviceSubObject_Vtbl {
            pub base__: IDXGIObject_Vtbl,
            GetDevice: usize,
        }
        windows_core::imp::define_interface!(IDXGIObject, IDXGIObject_Vtbl, 0xaec22fb8_76f3_4639_9be0_28eb43a67a2e);
        windows_core::imp::interface_hierarchy!(IDXGIObject, windows_core::IUnknown);
        #[repr(C)]
        pub struct IDXGIObject_Vtbl {
            pub base__: windows_core::IUnknown_Vtbl,
            SetPrivateData: usize,
            SetPrivateDataInterface: usize,
            GetPrivateData: usize,
            GetParent: usize,
        }
        windows_core::imp::define_interface!(IDXGIOutput, IDXGIOutput_Vtbl, 0xae02eedb_c735_4690_8d52_5a8dc20213aa);
        impl core::ops::Deref for IDXGIOutput {
            type Target = IDXGIObject;
            fn deref(&self) -> &Self::Target {
                unsafe { core::mem::transmute(self) }
            }
        }
        windows_core::imp::interface_hierarchy!(IDXGIOutput, windows_core::IUnknown, IDXGIObject);
        impl IDXGIOutput {
            pub unsafe fn GetDesc(&self, pdesc: *mut DXGI_OUTPUT_DESC) -> windows_core::HRESULT {
                unsafe {
                    (windows_core::Interface::vtable(self).GetDesc)(windows_core::Interface::as_raw(self), pdesc as _)
                }
            }
            pub unsafe fn GetDisplayModeList(
                &self,
                enumformat: DXGI_FORMAT,
                flags: UINT,
                pnummodes: *mut UINT,
                pdesc: Option<*mut DXGI_MODE_DESC>,
            ) -> windows_core::HRESULT {
                unsafe {
                    (windows_core::Interface::vtable(self).GetDisplayModeList)(
                        windows_core::Interface::as_raw(self),
                        enumformat,
                        flags,
                        pnummodes as _,
                        pdesc.unwrap_or(core::mem::zeroed()) as _,
                    )
                }
            }
            pub unsafe fn FindClosestMatchingMode<P2>(
                &self,
                pmodetomatch: *const DXGI_MODE_DESC,
                pclosestmatch: *mut DXGI_MODE_DESC,
                pconcerneddevice: P2,
            ) -> windows_core::HRESULT
            where
                P2: windows_core::Param<windows_core::IUnknown>,
            {
                unsafe {
                    (windows_core::Interface::vtable(self).FindClosestMatchingMode)(
                        windows_core::Interface::as_raw(self),
                        pmodetomatch,
                        pclosestmatch as _,
                        pconcerneddevice.param().abi(),
                    )
                }
            }
            pub unsafe fn WaitForVBlank(&self) -> windows_core::HRESULT {
                unsafe { (windows_core::Interface::vtable(self).WaitForVBlank)(windows_core::Interface::as_raw(self)) }
            }
            pub unsafe fn TakeOwnership<P0>(&self, pdevice: P0, exclusive: bool) -> windows_core::HRESULT
            where
                P0: windows_core::Param<windows_core::IUnknown>,
            {
                unsafe {
                    (windows_core::Interface::vtable(self).TakeOwnership)(
                        windows_core::Interface::as_raw(self),
                        pdevice.param().abi(),
                        exclusive.into(),
                    )
                }
            }
            pub unsafe fn ReleaseOwnership(&self) {
                unsafe {
                    (windows_core::Interface::vtable(self).ReleaseOwnership)(windows_core::Interface::as_raw(self));
                }
            }
            pub unsafe fn GetGammaControlCapabilities(
                &self,
                pgammacaps: *mut DXGI_GAMMA_CONTROL_CAPABILITIES,
            ) -> windows_core::HRESULT {
                unsafe {
                    (windows_core::Interface::vtable(self).GetGammaControlCapabilities)(
                        windows_core::Interface::as_raw(self),
                        pgammacaps as _,
                    )
                }
            }
            pub unsafe fn SetGammaControl(&self, parray: *const DXGI_GAMMA_CONTROL) -> windows_core::HRESULT {
                unsafe {
                    (windows_core::Interface::vtable(self).SetGammaControl)(
                        windows_core::Interface::as_raw(self),
                        parray,
                    )
                }
            }
            pub unsafe fn GetGammaControl(&self, parray: *mut DXGI_GAMMA_CONTROL) -> windows_core::HRESULT {
                unsafe {
                    (windows_core::Interface::vtable(self).GetGammaControl)(
                        windows_core::Interface::as_raw(self),
                        parray as _,
                    )
                }
            }
            pub unsafe fn SetDisplaySurface<P0>(&self, pscanoutsurface: P0) -> windows_core::HRESULT
            where
                P0: windows_core::Param<IDXGISurface>,
            {
                unsafe {
                    (windows_core::Interface::vtable(self).SetDisplaySurface)(
                        windows_core::Interface::as_raw(self),
                        pscanoutsurface.param().abi(),
                    )
                }
            }
            pub unsafe fn GetDisplaySurfaceData<P0>(&self, pdestination: P0) -> windows_core::HRESULT
            where
                P0: windows_core::Param<IDXGISurface>,
            {
                unsafe {
                    (windows_core::Interface::vtable(self).GetDisplaySurfaceData)(
                        windows_core::Interface::as_raw(self),
                        pdestination.param().abi(),
                    )
                }
            }
            pub unsafe fn GetFrameStatistics(&self, pstats: *mut DXGI_FRAME_STATISTICS) -> windows_core::HRESULT {
                unsafe {
                    (windows_core::Interface::vtable(self).GetFrameStatistics)(
                        windows_core::Interface::as_raw(self),
                        pstats as _,
                    )
                }
            }
        }
        #[repr(C)]
        pub struct IDXGIOutput_Vtbl {
            pub base__: IDXGIObject_Vtbl,
            pub GetDesc:
                unsafe extern "system" fn(*mut core::ffi::c_void, *mut DXGI_OUTPUT_DESC) -> windows_core::HRESULT,
            pub GetDisplayModeList: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                DXGI_FORMAT,
                UINT,
                *mut UINT,
                *mut DXGI_MODE_DESC,
            ) -> windows_core::HRESULT,
            pub FindClosestMatchingMode: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *const DXGI_MODE_DESC,
                *mut DXGI_MODE_DESC,
                *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub WaitForVBlank: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
            pub TakeOwnership: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *mut core::ffi::c_void,
                windows_core::BOOL,
            ) -> windows_core::HRESULT,
            pub ReleaseOwnership: unsafe extern "system" fn(*mut core::ffi::c_void),
            pub GetGammaControlCapabilities: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *mut DXGI_GAMMA_CONTROL_CAPABILITIES,
            ) -> windows_core::HRESULT,
            pub SetGammaControl:
                unsafe extern "system" fn(*mut core::ffi::c_void, *const DXGI_GAMMA_CONTROL) -> windows_core::HRESULT,
            pub GetGammaControl:
                unsafe extern "system" fn(*mut core::ffi::c_void, *mut DXGI_GAMMA_CONTROL) -> windows_core::HRESULT,
            pub SetDisplaySurface:
                unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> windows_core::HRESULT,
            pub GetDisplaySurfaceData:
                unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> windows_core::HRESULT,
            pub GetFrameStatistics:
                unsafe extern "system" fn(*mut core::ffi::c_void, *mut DXGI_FRAME_STATISTICS) -> windows_core::HRESULT,
        }
        windows_core::imp::define_interface!(IDXGIOutput1, IDXGIOutput1_Vtbl, 0x00cddea8_939b_4b83_a340_a685226666cc);
        impl core::ops::Deref for IDXGIOutput1 {
            type Target = IDXGIOutput;
            fn deref(&self) -> &Self::Target {
                unsafe { core::mem::transmute(self) }
            }
        }
        windows_core::imp::interface_hierarchy!(IDXGIOutput1, windows_core::IUnknown, IDXGIObject, IDXGIOutput);
        #[repr(C)]
        pub struct IDXGIOutput1_Vtbl {
            pub base__: IDXGIOutput_Vtbl,
            GetDisplayModeList1: usize,
            FindClosestMatchingMode1: usize,
            GetDisplaySurfaceData1: usize,
            DuplicateOutput: usize,
        }
        windows_core::imp::define_interface!(IDXGIOutput2, IDXGIOutput2_Vtbl, 0x595e39d1_2724_4663_99b1_da969de28364);
        impl core::ops::Deref for IDXGIOutput2 {
            type Target = IDXGIOutput1;
            fn deref(&self) -> &Self::Target {
                unsafe { core::mem::transmute(self) }
            }
        }
        windows_core::imp::interface_hierarchy!(
            IDXGIOutput2,
            windows_core::IUnknown,
            IDXGIObject,
            IDXGIOutput,
            IDXGIOutput1
        );
        #[repr(C)]
        pub struct IDXGIOutput2_Vtbl {
            pub base__: IDXGIOutput1_Vtbl,
            SupportsOverlays: usize,
        }
        windows_core::imp::define_interface!(IDXGIOutput3, IDXGIOutput3_Vtbl, 0x8a6bb301_7e7e_41f4_a8e0_5b32f7f99b18);
        impl core::ops::Deref for IDXGIOutput3 {
            type Target = IDXGIOutput2;
            fn deref(&self) -> &Self::Target {
                unsafe { core::mem::transmute(self) }
            }
        }
        windows_core::imp::interface_hierarchy!(
            IDXGIOutput3,
            windows_core::IUnknown,
            IDXGIObject,
            IDXGIOutput,
            IDXGIOutput1,
            IDXGIOutput2
        );
        #[repr(C)]
        pub struct IDXGIOutput3_Vtbl {
            pub base__: IDXGIOutput2_Vtbl,
            CheckOverlaySupport: usize,
        }
        windows_core::imp::define_interface!(IDXGIOutput4, IDXGIOutput4_Vtbl, 0xdc7dca35_2196_414d_9f53_617884032a60);
        impl core::ops::Deref for IDXGIOutput4 {
            type Target = IDXGIOutput3;
            fn deref(&self) -> &Self::Target {
                unsafe { core::mem::transmute(self) }
            }
        }
        windows_core::imp::interface_hierarchy!(
            IDXGIOutput4,
            windows_core::IUnknown,
            IDXGIObject,
            IDXGIOutput,
            IDXGIOutput1,
            IDXGIOutput2,
            IDXGIOutput3
        );
        #[repr(C)]
        pub struct IDXGIOutput4_Vtbl {
            pub base__: IDXGIOutput3_Vtbl,
            CheckOverlayColorSpaceSupport: usize,
        }
        windows_core::imp::define_interface!(IDXGIOutput5, IDXGIOutput5_Vtbl, 0x80a07424_ab52_42eb_833c_0c42fd282d98);
        impl core::ops::Deref for IDXGIOutput5 {
            type Target = IDXGIOutput4;
            fn deref(&self) -> &Self::Target {
                unsafe { core::mem::transmute(self) }
            }
        }
        windows_core::imp::interface_hierarchy!(
            IDXGIOutput5,
            windows_core::IUnknown,
            IDXGIObject,
            IDXGIOutput,
            IDXGIOutput1,
            IDXGIOutput2,
            IDXGIOutput3,
            IDXGIOutput4
        );
        impl IDXGIOutput5 {
            pub unsafe fn DuplicateOutput1<P0>(
                &self,
                pdevice: P0,
                flags: UINT,
                supportedformatscount: UINT,
                psupportedformats: *const DXGI_FORMAT,
            ) -> windows_core::Result<IDXGIOutputDuplication>
            where
                P0: windows_core::Param<windows_core::IUnknown>,
            {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).DuplicateOutput1)(
                        windows_core::Interface::as_raw(self),
                        pdevice.param().abi(),
                        flags,
                        supportedformatscount,
                        psupportedformats,
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                }
            }
        }
        #[repr(C)]
        pub struct IDXGIOutput5_Vtbl {
            pub base__: IDXGIOutput4_Vtbl,
            pub DuplicateOutput1: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *mut core::ffi::c_void,
                UINT,
                UINT,
                *const DXGI_FORMAT,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
        }
        windows_core::imp::define_interface!(IDXGIOutput6, IDXGIOutput6_Vtbl, 0x068346e8_aaec_4b84_add7_137f513f77a1);
        impl core::ops::Deref for IDXGIOutput6 {
            type Target = IDXGIOutput5;
            fn deref(&self) -> &Self::Target {
                unsafe { core::mem::transmute(self) }
            }
        }
        windows_core::imp::interface_hierarchy!(
            IDXGIOutput6,
            windows_core::IUnknown,
            IDXGIObject,
            IDXGIOutput,
            IDXGIOutput1,
            IDXGIOutput2,
            IDXGIOutput3,
            IDXGIOutput4,
            IDXGIOutput5
        );
        impl IDXGIOutput6 {
            pub unsafe fn GetDesc1(&self, pdesc: *mut DXGI_OUTPUT_DESC1) -> windows_core::HRESULT {
                unsafe {
                    (windows_core::Interface::vtable(self).GetDesc1)(windows_core::Interface::as_raw(self), pdesc as _)
                }
            }
            pub unsafe fn CheckHardwareCompositionSupport(&self, pflags: *mut UINT) -> windows_core::HRESULT {
                unsafe {
                    (windows_core::Interface::vtable(self).CheckHardwareCompositionSupport)(
                        windows_core::Interface::as_raw(self),
                        pflags as _,
                    )
                }
            }
        }
        #[repr(C)]
        pub struct IDXGIOutput6_Vtbl {
            pub base__: IDXGIOutput5_Vtbl,
            pub GetDesc1:
                unsafe extern "system" fn(*mut core::ffi::c_void, *mut DXGI_OUTPUT_DESC1) -> windows_core::HRESULT,
            pub CheckHardwareCompositionSupport:
                unsafe extern "system" fn(*mut core::ffi::c_void, *mut UINT) -> windows_core::HRESULT,
        }
        windows_core::imp::define_interface!(
            IDXGIOutputDuplication,
            IDXGIOutputDuplication_Vtbl,
            0x191cfac3_a341_470d_b26e_a864f428319c
        );
        impl core::ops::Deref for IDXGIOutputDuplication {
            type Target = IDXGIObject;
            fn deref(&self) -> &Self::Target {
                unsafe { core::mem::transmute(self) }
            }
        }
        windows_core::imp::interface_hierarchy!(IDXGIOutputDuplication, windows_core::IUnknown, IDXGIObject);
        impl IDXGIOutputDuplication {
            pub unsafe fn GetDesc(&self, pdesc: *mut DXGI_OUTDUPL_DESC) {
                unsafe {
                    (windows_core::Interface::vtable(self).GetDesc)(windows_core::Interface::as_raw(self), pdesc as _);
                }
            }
            pub unsafe fn AcquireNextFrame(
                &self,
                timeoutinmilliseconds: UINT,
                pframeinfo: *mut DXGI_OUTDUPL_FRAME_INFO,
            ) -> windows_core::Result<IDXGIResource> {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).AcquireNextFrame)(
                        windows_core::Interface::as_raw(self),
                        timeoutinmilliseconds,
                        pframeinfo as _,
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                }
            }
            pub unsafe fn GetFrameDirtyRects(
                &self,
                dirtyrectsbuffersize: UINT,
                pdirtyrectsbuffer: *mut RECT,
                pdirtyrectsbuffersizerequired: *mut UINT,
            ) -> windows_core::HRESULT {
                unsafe {
                    (windows_core::Interface::vtable(self).GetFrameDirtyRects)(
                        windows_core::Interface::as_raw(self),
                        dirtyrectsbuffersize,
                        pdirtyrectsbuffer as _,
                        pdirtyrectsbuffersizerequired as _,
                    )
                }
            }
            pub unsafe fn GetFrameMoveRects(
                &self,
                moverectsbuffersize: UINT,
                pmoverectbuffer: *mut DXGI_OUTDUPL_MOVE_RECT,
                pmoverectsbuffersizerequired: *mut UINT,
            ) -> windows_core::HRESULT {
                unsafe {
                    (windows_core::Interface::vtable(self).GetFrameMoveRects)(
                        windows_core::Interface::as_raw(self),
                        moverectsbuffersize,
                        pmoverectbuffer as _,
                        pmoverectsbuffersizerequired as _,
                    )
                }
            }
            pub unsafe fn GetFramePointerShape(
                &self,
                pointershapebuffersize: UINT,
                ppointershapebuffer: *mut core::ffi::c_void,
                ppointershapebuffersizerequired: *mut UINT,
                ppointershapeinfo: *mut DXGI_OUTDUPL_POINTER_SHAPE_INFO,
            ) -> windows_core::HRESULT {
                unsafe {
                    (windows_core::Interface::vtable(self).GetFramePointerShape)(
                        windows_core::Interface::as_raw(self),
                        pointershapebuffersize,
                        ppointershapebuffer as _,
                        ppointershapebuffersizerequired as _,
                        ppointershapeinfo as _,
                    )
                }
            }
            pub unsafe fn MapDesktopSurface(&self, plockedrect: *mut DXGI_MAPPED_RECT) -> windows_core::HRESULT {
                unsafe {
                    (windows_core::Interface::vtable(self).MapDesktopSurface)(
                        windows_core::Interface::as_raw(self),
                        plockedrect as _,
                    )
                }
            }
            pub unsafe fn UnMapDesktopSurface(&self) -> windows_core::HRESULT {
                unsafe {
                    (windows_core::Interface::vtable(self).UnMapDesktopSurface)(windows_core::Interface::as_raw(self))
                }
            }
            pub unsafe fn ReleaseFrame(&self) -> windows_core::HRESULT {
                unsafe { (windows_core::Interface::vtable(self).ReleaseFrame)(windows_core::Interface::as_raw(self)) }
            }
        }
        #[repr(C)]
        pub struct IDXGIOutputDuplication_Vtbl {
            pub base__: IDXGIObject_Vtbl,
            pub GetDesc: unsafe extern "system" fn(*mut core::ffi::c_void, *mut DXGI_OUTDUPL_DESC),
            pub AcquireNextFrame: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                UINT,
                *mut DXGI_OUTDUPL_FRAME_INFO,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub GetFrameDirtyRects:
                unsafe extern "system" fn(*mut core::ffi::c_void, UINT, *mut RECT, *mut UINT) -> windows_core::HRESULT,
            pub GetFrameMoveRects: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                UINT,
                *mut DXGI_OUTDUPL_MOVE_RECT,
                *mut UINT,
            ) -> windows_core::HRESULT,
            pub GetFramePointerShape: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                UINT,
                *mut core::ffi::c_void,
                *mut UINT,
                *mut DXGI_OUTDUPL_POINTER_SHAPE_INFO,
            ) -> windows_core::HRESULT,
            pub MapDesktopSurface:
                unsafe extern "system" fn(*mut core::ffi::c_void, *mut DXGI_MAPPED_RECT) -> windows_core::HRESULT,
            pub UnMapDesktopSurface: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
            pub ReleaseFrame: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
        }
        windows_core::imp::define_interface!(IDXGIResource, IDXGIResource_Vtbl, 0x035f3ab4_482e_4e50_b41f_8a7f8bd8960b);
        impl core::ops::Deref for IDXGIResource {
            type Target = IDXGIDeviceSubObject;
            fn deref(&self) -> &Self::Target {
                unsafe { core::mem::transmute(self) }
            }
        }
        windows_core::imp::interface_hierarchy!(
            IDXGIResource,
            windows_core::IUnknown,
            IDXGIObject,
            IDXGIDeviceSubObject
        );
        #[repr(C)]
        pub struct IDXGIResource_Vtbl {
            pub base__: IDXGIDeviceSubObject_Vtbl,
            GetSharedHandle: usize,
            GetUsage: usize,
            SetEvictionPriority: usize,
            GetEvictionPriority: usize,
        }
        windows_core::imp::define_interface!(IDXGISurface, IDXGISurface_Vtbl, 0xcafcb56c_6ac3_4889_bf47_9e23bbd260ec);
        impl core::ops::Deref for IDXGISurface {
            type Target = IDXGIDeviceSubObject;
            fn deref(&self) -> &Self::Target {
                unsafe { core::mem::transmute(self) }
            }
        }
        windows_core::imp::interface_hierarchy!(
            IDXGISurface,
            windows_core::IUnknown,
            IDXGIObject,
            IDXGIDeviceSubObject
        );
        impl IDXGISurface {
            pub unsafe fn GetDesc(&self, pdesc: *mut DXGI_SURFACE_DESC) -> windows_core::HRESULT {
                unsafe {
                    (windows_core::Interface::vtable(self).GetDesc)(windows_core::Interface::as_raw(self), pdesc as _)
                }
            }
            pub unsafe fn Map(&self, plockedrect: *mut DXGI_MAPPED_RECT, mapflags: UINT) -> windows_core::HRESULT {
                unsafe {
                    (windows_core::Interface::vtable(self).Map)(
                        windows_core::Interface::as_raw(self),
                        plockedrect as _,
                        mapflags,
                    )
                }
            }
            pub unsafe fn Unmap(&self) -> windows_core::HRESULT {
                unsafe { (windows_core::Interface::vtable(self).Unmap)(windows_core::Interface::as_raw(self)) }
            }
        }
        #[repr(C)]
        pub struct IDXGISurface_Vtbl {
            pub base__: IDXGIDeviceSubObject_Vtbl,
            pub GetDesc:
                unsafe extern "system" fn(*mut core::ffi::c_void, *mut DXGI_SURFACE_DESC) -> windows_core::HRESULT,
            pub Map:
                unsafe extern "system" fn(*mut core::ffi::c_void, *mut DXGI_MAPPED_RECT, UINT) -> windows_core::HRESULT,
            pub Unmap: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
        }
        windows_core::imp::define_interface!(
            IDirect3DDxgiInterfaceAccess,
            IDirect3DDxgiInterfaceAccess_Vtbl,
            0xa9b3d012_3df2_4ee3_b8d1_8695f457d3c1
        );
        windows_core::imp::interface_hierarchy!(IDirect3DDxgiInterfaceAccess, windows_core::IUnknown);
        impl IDirect3DDxgiInterfaceAccess {
            pub unsafe fn GetInterface<T>(&self) -> windows_core::Result<T>
            where
                T: windows_core::Interface,
            {
                let mut result__ = core::ptr::null_mut();
                unsafe {
                    (windows_core::Interface::vtable(self).GetInterface)(
                        windows_core::Interface::as_raw(self),
                        &T::IID,
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                }
            }
        }
        #[repr(C)]
        pub struct IDirect3DDxgiInterfaceAccess_Vtbl {
            pub base__: windows_core::IUnknown_Vtbl,
            pub GetInterface: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *const IID,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
        }
        windows_core::imp::define_interface!(
            IGraphicsCaptureItemInterop,
            IGraphicsCaptureItemInterop_Vtbl,
            0x3628e81b_3cac_4c60_b7f4_23ce0e0c3356
        );
        windows_core::imp::interface_hierarchy!(IGraphicsCaptureItemInterop, windows_core::IUnknown);
        impl IGraphicsCaptureItemInterop {
            pub unsafe fn CreateForWindow<T>(&self, window: HWND) -> windows_core::Result<T>
            where
                T: windows_core::Interface,
            {
                let mut result__ = core::ptr::null_mut();
                unsafe {
                    (windows_core::Interface::vtable(self).CreateForWindow)(
                        windows_core::Interface::as_raw(self),
                        window as _,
                        &T::IID,
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                }
            }
            pub unsafe fn CreateForMonitor<T>(&self, monitor: HMONITOR) -> windows_core::Result<T>
            where
                T: windows_core::Interface,
            {
                let mut result__ = core::ptr::null_mut();
                unsafe {
                    (windows_core::Interface::vtable(self).CreateForMonitor)(
                        windows_core::Interface::as_raw(self),
                        monitor as _,
                        &T::IID,
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                }
            }
        }
        #[repr(C)]
        pub struct IGraphicsCaptureItemInterop_Vtbl {
            pub base__: windows_core::IUnknown_Vtbl,
            pub CreateForWindow: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                HWND,
                *const IID,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub CreateForMonitor: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                HMONITOR,
                *const IID,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
        }
        pub type IID = windows_core::GUID;
        windows_core::imp::define_interface!(
            IInitializeWithWindow,
            IInitializeWithWindow_Vtbl,
            0x3e68d4bd_7135_4d10_8018_9fb6d9f33fa1
        );
        windows_core::imp::interface_hierarchy!(IInitializeWithWindow, windows_core::IUnknown);
        impl IInitializeWithWindow {
            pub unsafe fn Initialize(&self, hwnd: HWND) -> windows_core::HRESULT {
                unsafe {
                    (windows_core::Interface::vtable(self).Initialize)(windows_core::Interface::as_raw(self), hwnd)
                }
            }
        }
        #[repr(C)]
        pub struct IInitializeWithWindow_Vtbl {
            pub base__: windows_core::IUnknown_Vtbl,
            pub Initialize: unsafe extern "system" fn(*mut core::ffi::c_void, HWND) -> windows_core::HRESULT,
        }
        pub type INT = i32;
        #[repr(C)]
        #[derive(Clone, Copy)]
        pub union LARGE_INTEGER {
            pub Anonymous: LARGE_INTEGER_0,
            pub u: LARGE_INTEGER_1,
            pub QuadPart: LONGLONG,
        }
        impl Default for LARGE_INTEGER {
            fn default() -> Self {
                unsafe { core::mem::zeroed() }
            }
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct LARGE_INTEGER_0 {
            pub LowPart: DWORD,
            pub HighPart: LONG,
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct LARGE_INTEGER_1 {
            pub LowPart: DWORD,
            pub HighPart: LONG,
        }
        pub type LONG = i32;
        pub type LONGLONG = i64;
        pub type LONG_PTR = isize;
        pub type LPARAM = isize;
        pub type LPCRECT = *const RECT;
        pub type LPDWORD = *mut u32;
        pub type LPMONITORINFO = *mut MONITORINFO;
        pub type LPMSG = *mut MSG;
        pub type LPRECT = *mut RECT;
        pub type LPVOID = *mut core::ffi::c_void;
        pub type LRESULT = isize;
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct LUID {
            pub LowPart: DWORD,
            pub HighPart: LONG,
        }
        pub type MONITORENUMPROC = Option<
            unsafe extern "system" fn(
                param0: HMONITOR,
                param1: HDC,
                param2: LPRECT,
                param3: LPARAM,
            ) -> windows_core::BOOL,
        >;
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct MONITORINFO {
            pub cbSize: DWORD,
            pub rcMonitor: RECT,
            pub rcWork: RECT,
            pub dwFlags: DWORD,
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub struct MONITORINFOEXW {
            pub base: MONITORINFO,
            pub szDevice: [WCHAR; 32],
        }
        impl Default for MONITORINFOEXW {
            fn default() -> Self {
                unsafe { core::mem::zeroed() }
            }
        }
        pub const MONITOR_DEFAULTTONULL: i32 = 0;
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub struct MSG {
            pub hwnd: HWND,
            pub message: UINT,
            pub wParam: WPARAM,
            pub lParam: LPARAM,
            pub time: DWORD,
            pub pt: POINT,
        }
        impl Default for MSG {
            fn default() -> Self {
                unsafe { core::mem::zeroed() }
            }
        }
        pub type PDISPLAY_DEVICEW = *mut DISPLAY_DEVICEW;
        pub const PM_REMOVE: i32 = 1;
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct POINT {
            pub x: LONG,
            pub y: LONG,
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct POINTL {
            pub x: LONG,
            pub y: LONG,
        }
        pub const PROCESS_QUERY_INFORMATION: i32 = 1024;
        pub const PROCESS_VM_READ: i32 = 16;
        pub type PVOID = *mut core::ffi::c_void;
        pub const QDC_ONLY_ACTIVE_PATHS: i32 = 2;
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct RECT {
            pub left: LONG,
            pub top: LONG,
            pub right: LONG,
            pub bottom: LONG,
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct RECTL {
            pub left: LONG,
            pub top: LONG,
            pub right: LONG,
            pub bottom: LONG,
        }
        pub const RO_INIT_MULTITHREADED: RO_INIT_TYPE = 1;
        pub type RO_INIT_TYPE = i32;
        pub type SIZE_T = usize;
        pub const S_FALSE: windows_core::HRESULT = windows_core::HRESULT(0x1_u32 as _);
        pub const TRUE: i32 = 1;
        pub type UINT = u32;
        pub type UINT16 = u16;
        pub type UINT32 = u32;
        pub type UINT64 = u64;
        pub type UINT8 = u8;
        pub type WCHAR = u16;
        pub const WM_DESTROY: i32 = 2;
        pub const WM_QUIT: i32 = 18;
        #[repr(C)]
        #[derive(Clone, Copy, Debug)]
        pub struct WNDCLASSEXW {
            pub cbSize: UINT,
            pub style: UINT,
            pub lpfnWndProc: WNDPROC,
            pub cbClsExtra: i32,
            pub cbWndExtra: i32,
            pub hInstance: HINSTANCE,
            pub hIcon: HICON,
            pub hCursor: HCURSOR,
            pub hbrBackground: HBRUSH,
            pub lpszMenuName: windows_core::PCWSTR,
            pub lpszClassName: windows_core::PCWSTR,
            pub hIconSm: HICON,
        }
        impl Default for WNDCLASSEXW {
            fn default() -> Self {
                unsafe { core::mem::zeroed() }
            }
        }
        pub type WNDENUMPROC = Option<unsafe extern "system" fn(param0: HWND, param1: LPARAM) -> windows_core::BOOL>;
        pub type WNDPROC =
            Option<unsafe extern "system" fn(param0: HWND, param1: UINT, param2: WPARAM, param3: LPARAM) -> LRESULT>;
        pub type WORD = u16;
        pub type WPARAM = usize;
        pub const WS_CHILD: i32 = 1073741824;
        pub const WS_EX_TOOLWINDOW: i32 = 128;
        pub const WS_POPUP: u32 = 2147483648;
        pub const WS_VISIBLE: i32 = 268435456;
        pub type eAVEncCommonRateControlMode = i32;
        pub const eAVEncCommonRateControlMode_CBR: eAVEncCommonRateControlMode = 0;
        pub const eAVEncCommonRateControlMode_PeakConstrainedVBR: eAVEncCommonRateControlMode = 1;
        pub const eAVEncCommonRateControlMode_Quality: eAVEncCommonRateControlMode = 3;
        pub const eAVEncCommonRateControlMode_UnconstrainedVBR: eAVEncCommonRateControlMode = 2;
    }
}
