//! A bound scalar event avoids symbol lookup and repeated type checks. Check
//! identity on every call so a stale handler cannot enter a replacement module.
use super::*;
use std::marker::PhantomData;

mod sealed {
    pub trait Scalar: Copy {
        const TYPE: super::ValType;
        fn bits(self) -> u64;
        fn from_raw(bits: u64) -> Self;
    }
}
use sealed::Scalar;
macro_rules! scalar {
    ($t:ty, $k:ident, $x:ident, $out:expr, $input:expr) => {
        impl Scalar for $t {
            const TYPE: ValType = ValType::$k;
            fn bits(self) -> u64 {
                let $x = self;
                $out
            }
            fn from_raw($x: u64) -> Self {
                $input
            }
        }
    };
}
scalar!(i32, I32, x, x as u32 as u64, x as i32);
scalar!(i64, I64, x, x as u64, x as i64);
scalar!(f32, F32, x, x.to_bits() as u64, f32::from_bits(x as u32));
scalar!(f64, F64, x, x.to_bits(), f64::from_bits(x));

pub struct Unary<'a, A, R> {
    program: &'a Program,
    function: Function,
    index: u32,
    signature: PhantomData<fn(A) -> R>,
}
impl Module {
    pub fn unary<A: Scalar, R: Scalar>(&self, name: &str) -> Result<Unary<'_, A, R>, Trap> {
        let index = *self.0.exports.get(name).ok_or(Trap::UnknownExport)?;
        let function = self.0.functions[index as usize];
        let sig = &self.0.signatures[function.signature as usize];
        if sig.params() != [A::TYPE] || sig.results() != [R::TYPE] {
            return Err(Trap::Signature);
        }
        Ok(Unary {
            program: &self.0,
            function,
            index,
            signature: PhantomData,
        })
    }
}
impl<A: Scalar, R: Scalar> Unary<'_, A, R> {
    #[inline]
    pub fn call(&self, vm: &mut Instance<'_>, arg: A) -> Result<R, Trap> {
        if !std::ptr::eq(self.program, vm.program()) {
            return Err(Trap::UnknownExport);
        }
        vm.invoke_scalar(self.function, self.index, arg.bits())
            .map(R::from_raw)
    }
}
