//! The pointer and count of a borrowed slice are valid only during a call.
//! Keep the ABI here in lockstep with Bridge.h and Bridge.swift.
#![allow(dead_code)] // Different framework features need different conversions.
use super::Error;
use core::{ffi::c_void, marker::PhantomData, ptr::NonNull};

unsafe extern "C" {
    fn rnkit_swift_value_release(pointer: *mut c_void);
    fn pthread_main_np() -> i32;
    fn rnkit_swift_hasher_begin() -> *mut c_void;
    fn rnkit_swift_hasher_finish(pointer: *const c_void) -> isize;
}

#[derive(Debug)]
#[repr(transparent)]
pub(crate) struct Handle(NonNull<c_void>);
impl Drop for Handle {
    fn drop(&mut self) {
        // SAFETY: Only a retained Swift box can create a handle, and it
        // is neither Copy nor Clone. The box owns its Swift value.
        unsafe { rnkit_swift_value_release(self.0.as_ptr()) }
    }
}
impl Handle {
    pub(crate) fn hasher() -> Self {
        // SAFETY: Swift returns a retained box containing a fresh Hasher.
        let raw = unsafe { rnkit_swift_hasher_begin() };
        Self(NonNull::new(raw).expect("retained Swift hasher"))
    }
    pub(crate) fn hash_value(&self) -> isize {
        // SAFETY: Called only by SwiftHasher on a live, immutably
        // borrowed Hasher box. Swift finalizes a copy of the value.
        unsafe { rnkit_swift_hasher_finish(self.0.as_ptr()) }
    }

    pub(crate) fn borrow(&self) -> Argument<'_> {
        Argument {
            pointer: self.0.as_ptr(),
            ..Argument::ZERO
        }
    }
}

#[repr(C)]
pub(crate) struct Argument<'a> {
    bits: u64,
    pointer: *const c_void,
    count: isize,
    loan: PhantomData<&'a ()>,
}

impl<'a> Argument<'a> {
    const ZERO: Self = Self {
        bits: 0,
        pointer: core::ptr::null(),
        count: 0,
        loan: PhantomData,
    };
    pub(crate) const NONE: Self = Self {
        count: -1,
        ..Self::ZERO
    };
    pub(crate) fn bits(bits: u64) -> Self {
        Self { bits, ..Self::ZERO }
    }
    pub(crate) fn reference<T>(value: &'a T) -> Self {
        Self {
            pointer: core::ptr::from_ref(value).cast(),
            ..Self::ZERO
        }
    }
    pub(crate) fn slice<T>(values: &'a [T]) -> Self {
        Self {
            pointer: values.as_ptr().cast(),
            count: values.len() as isize,
            ..Self::ZERO
        }
    }
}

#[repr(C)]
#[derive(Default)]
pub(crate) struct Output {
    pub(crate) bits: u64,
    pointer: *mut c_void,
    count: isize,
    owner: *mut c_void,
    pub(crate) components: [f64; 6],
}
impl Drop for Output {
    fn drop(&mut self) {
        if !self.owner.is_null() {
            // SAFETY: RNKitStorage owns only the contiguous buffer. A retained
            // pointer in the buffer transfers separately to each Handle.
            unsafe { rnkit_swift_value_release(self.owner) }
        }
    }
}

type Entry = unsafe extern "C" fn(*const Argument<'_>, *mut Output) -> i32;

impl Output {
    /// # Safety
    /// The generator must match the function to its exact argument list,
    /// result conversion and isolation. Each pointer in the list is borrowed
    /// from its typed input. The Swift callee never retains that pointer.
    pub(crate) unsafe fn invoke(
        entry: Entry,
        args: &[Argument<'_>],
        main: bool,
    ) -> Result<Self, Error> {
        // SAFETY: pthread_main_np takes no arguments and is thread-safe.
        if main && unsafe { pthread_main_np() } == 0 {
            return Err(Error::MainThreadRequired);
        }
        let mut out = Self::default();
        // SAFETY: By contract, all loans survive until this call returns.
        let code = unsafe { entry(args.as_ptr(), &mut out) };
        match code {
            0 => Ok(out),
            1 => Err(Error::Unavailable),
            2 => Err(Error::Thrown(out.string()?)),
            3 => Err(Error::InvalidArgument),
            _ => Err(Error::InvalidResult),
        }
    }
    pub(crate) fn missing(&self) -> bool {
        self.count < 0
    }
    pub(crate) fn objc<T>(self) -> *mut T {
        self.pointer.cast()
    }
    pub(crate) fn handle(self) -> Result<Handle, Error> {
        NonNull::new(self.pointer)
            .map(Handle)
            .ok_or(Error::InvalidResult)
    }
    fn checked_len<T>(&self) -> Result<usize, Error> {
        let count = usize::try_from(self.count).map_err(|_| Error::InvalidResult)?;
        let width = size_of::<T>();
        if self.owner.is_null()
            || self.pointer.is_null()
            || !self.pointer.cast::<T>().is_aligned()
            || width == 0
            || count > isize::MAX as usize / width
        {
            return Err(Error::InvalidResult);
        }
        Ok(count)
    }
    pub(crate) fn objects<T>(self, wrap: impl Fn(Handle) -> T) -> Result<Vec<T>, Error> {
        let count = self.checked_len::<NonNull<c_void>>()?;
        // SAFETY: A successful object-list result consists of count
        // non-nil retained opaque boxes until self drops. No other owner
        // takes the retains. The generated wrapper only adds a newtype.
        let values =
            unsafe { core::slice::from_raw_parts(self.pointer.cast::<NonNull<c_void>>(), count) };
        Ok(values.iter().map(|p| wrap(Handle(*p))).collect())
    }
    /// # Safety
    /// T must be the plain scalar type emitted by this exact signature.
    pub(crate) unsafe fn values<T: Copy>(&self) -> Result<Vec<T>, Error> {
        let count = self.checked_len::<T>()?;
        // SAFETY: RNKitStorage<T> is retained for this borrow. The generated
        // code uses the same scalar type with identical size and alignment.
        Ok(unsafe { core::slice::from_raw_parts(self.pointer.cast::<T>(), count) }.to_vec())
    }
    pub(crate) fn bytes(&self) -> Result<Vec<u8>, Error> {
        // SAFETY: Byte storage is initialized with exactly count bytes.
        unsafe { self.values::<u8>() }
    }
    pub(crate) fn string(&self) -> Result<String, Error> {
        String::from_utf8(self.bytes()?).map_err(|_| Error::InvalidResult)
    }
    pub(crate) fn uuid(&self) -> Result<[u8; 16], Error> {
        self.bytes()?.try_into().map_err(|_| Error::InvalidResult)
    }
}

const _: () = {
    assert!(size_of::<Argument<'static>>() == 24);
    assert!(size_of::<Output>() == 80);
    assert!(size_of::<Handle>() == size_of::<*mut c_void>());
};

#[cfg(test)]
mod tests {
    use super::{Argument, Error, Output};

    unsafe extern "C" fn entry(_: *const Argument<'_>, _: *mut Output) -> i32 {
        3 // distinguish actual entry from the pre-dispatch error
    }

    #[test]
    fn main_thread_is_checked_before_the_swift_call() {
        std::thread::spawn(|| {
            // SAFETY: The stub never dereferences either pointer.
            unsafe {
                assert!(matches!(
                    Output::invoke(entry, &[], true),
                    Err(Error::MainThreadRequired)
                ));
                assert!(matches!(
                    Output::invoke(entry, &[], false),
                    Err(Error::InvalidArgument)
                ));
            }
        })
        .join()
        .unwrap();
    }
}
