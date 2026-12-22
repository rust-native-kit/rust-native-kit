//! Register values are raw bits, with the upper half of 32-bit values zero.
use crate::Trap;
#[cfg(feature = "compiler")]
use wasmparser::Operator;

// WebAssembly min/max propagate NaN and distinguish the signs of equal zeros.
macro_rules! extreme {
    ($x:expr,$y:expr,$ord:tt,$bits:tt) => {{
        let (x,y)=($x,$y);
        if x.is_nan() || y.is_nan() {(x+y).to_bits()}
        else if x==y {x.to_bits() $bits y.to_bits()}
        else if x $ord y {x.to_bits()} else {y.to_bits()}
    }};
}

// WebAssembly quiets a signaling NaN. The rounding of some C libraries, such as
// the one of Linux, returns it as it came.
macro_rules! rounded {
    ($x:expr,$op:ident) => {{
        let x = $x;
        if x.is_nan() {
            (x + x).to_bits()
        } else {
            x.$op().to_bits()
        }
    }};
}

fn trunc(x: f64, low: f64, high: f64) -> Result<f64, Trap> {
    if x.is_nan() {
        return Err(Trap::InvalidConversion);
    }
    let n = x.trunc();
    if n < low || n >= high {
        Err(Trap::IntegerOverflow)
    } else {
        Ok(n)
    }
}

// Keep decoding, arity and arithmetic together to avoid parallel opcode lists.
macro_rules! arithmetic {
    ($a:ident, $b:ident; unary {$($u:ident => $one:expr,)*} binary {$($v:ident => $two:expr,)*})=>{
        #[derive(Clone, Copy, Debug, PartialEq, serde::Serialize,serde::Deserialize)]
        pub(super) enum Math { $($u,)* $($v,)* }
        impl Math {
            #[cfg(all(test,feature="compiler"))]
            pub(super) const ALL: &[Self] = &[$(Self::$u,)* $(Self::$v,)*];
            #[cfg(feature="compiler")]
            pub(super) fn decode(op:&Operator<'_>)->Option<(Self,bool)>{
                match op {
                    $(Operator::$u=>Some((Self::$u,false)),)*
                    $(Operator::$v=>Some((Self::$v,true)),)*
                    _=>None,
                }
            }
            pub(super) fn unary(self)->bool{ matches!(self, $(Self::$u)|*) }
            pub(super) fn lanes<const N: usize>(self, x: &[u64; N], y:&[u64; N], out:&mut [u64; N]) -> Option<()> {
                match self {
                    $(Self::$u => for (i, slot) in out.iter_mut().enumerate() {
                        *slot = Self::$u.eval(x[i],0).ok()?;
                    },)*
                    $(Self::$v => for (i, slot) in out.iter_mut().enumerate() {
                        *slot = Self::$v.eval(x[i],y[i]).ok()?;
                    },)*
                }
                Some(())
            }
            pub(super) fn eval(self,$a:u64,$b:u64)->Result<u64,Trap>{
                Ok(match self {
                    $(Self::$u=>$one,)*
                    $(Self::$v=>$two,)*
                })
            }
        }
    };
}

arithmetic! {a,b;
    unary {
        I32Eqz => ((a as u32) == 0) as u64,
        I32Clz => (a as u32).leading_zeros() as u64,
        I32Ctz => (a as u32).trailing_zeros() as u64,
        I32Popcnt => (a as u32).count_ones() as u64,
        I32Extend8S => a as i8 as u32 as u64,
        I32Extend16S => a as i16 as u32 as u64,
        F32Abs => f32::from_bits(a as u32).abs().to_bits() as u64,
        F32Ceil => rounded!(f32::from_bits(a as u32),ceil) as u64,
        F32Floor => rounded!(f32::from_bits(a as u32),floor) as u64,
        F32Trunc => rounded!(f32::from_bits(a as u32),trunc) as u64,
        F32Nearest => rounded!(f32::from_bits(a as u32),round_ties_even) as u64,
        F32Sqrt => f32::from_bits(a as u32).sqrt().to_bits() as u64,
        F32Neg => a ^ (1 << 31),
        I32TruncF32S => trunc(f32::from_bits(a as u32) as f64,i32::MIN as f64,-(i32::MIN as f64))? as i32 as u32 as u64,
        I32TruncSatF32S => f32::from_bits(a as u32) as i32 as u32 as u64,
        F32ConvertI32S => (a as i32 as f32).to_bits() as u64,
        I32TruncF32U => trunc(f32::from_bits(a as u32) as f64,0.0,2.0 * -(i32::MIN as f64))? as u32 as u64,
        I32TruncSatF32U => f32::from_bits(a as u32) as u32 as u64,
        F32ConvertI32U => (a as u32 as f32).to_bits() as u64,
        I32TruncF64S => trunc(f64::from_bits(a),i32::MIN as f64,-(i32::MIN as f64))? as i32 as u32 as u64,
        I32TruncSatF64S => f64::from_bits(a) as i32 as u32 as u64,
        F32ConvertI64S => (a as i64 as f32).to_bits() as u64,
        I32TruncF64U => trunc(f64::from_bits(a),0.0,2.0 * -(i32::MIN as f64))? as u32 as u64,
        I32TruncSatF64U => f64::from_bits(a) as u32 as u64,
        F32ConvertI64U => (a as f32).to_bits() as u64,
        I32ReinterpretF32 => a,
        F32ReinterpretI32 => a,
        I64Eqz => (a == 0) as u64,
        I64Clz => a.leading_zeros() as u64,
        I64Ctz => a.trailing_zeros() as u64,
        I64Popcnt => a.count_ones() as u64,
        I64Extend8S => a as i8 as u64,
        I64Extend16S => a as i16 as u64,
        I64Extend32S => a as i32 as u64,
        F64Abs => f64::from_bits(a).abs().to_bits(),
        F64Ceil => rounded!(f64::from_bits(a),ceil),
        F64Floor => rounded!(f64::from_bits(a),floor),
        F64Trunc => rounded!(f64::from_bits(a),trunc),
        F64Nearest => rounded!(f64::from_bits(a),round_ties_even),
        F64Sqrt => f64::from_bits(a).sqrt().to_bits(),
        F64Neg => a ^ (1 << 63),
        I64TruncF32S => trunc(f32::from_bits(a as u32) as f64,i64::MIN as f64,-(i64::MIN as f64))? as i64 as u64,
        I64TruncSatF32S => f32::from_bits(a as u32) as i64 as u64,
        F64ConvertI32S => (a as i32 as f64).to_bits(),
        I64TruncF32U => trunc(f32::from_bits(a as u32) as f64,0.0,2.0 * -(i64::MIN as f64))? as u64,
        I64TruncSatF32U => f32::from_bits(a as u32) as u64,
        F64ConvertI32U => (a as u32 as f64).to_bits(),
        I64TruncF64S => trunc(f64::from_bits(a),i64::MIN as f64,-(i64::MIN as f64))? as i64 as u64,
        I64TruncSatF64S => f64::from_bits(a) as i64 as u64,
        F64ConvertI64S => (a as i64 as f64).to_bits(),
        I64TruncF64U => trunc(f64::from_bits(a),0.0,2.0 * -(i64::MIN as f64))? as u64,
        I64TruncSatF64U => f64::from_bits(a) as u64,
        F64ConvertI64U => (a as f64).to_bits(),
        I64ReinterpretF64 => a,
        F64ReinterpretI64 => a,
        F32DemoteF64 => (f64::from_bits(a) as f32).to_bits() as u64,
        F64PromoteF32 => (f32::from_bits(a as u32) as f64).to_bits(),
        I32WrapI64 => a as u32 as u64,
        I64ExtendI32S => a as i32 as u64,
        I64ExtendI32U => a,
    }
    binary {
        I32Add => (a as u32).wrapping_add(b as u32) as u64,
        I32Sub => (a as u32).wrapping_sub(b as u32) as u64,
        I32Mul => (a as u32).wrapping_mul(b as u32) as u64,
        I32Shl => (a as u32).wrapping_shl(b as u32) as u64,
        I32ShrU => (a as u32).wrapping_shr(b as u32) as u64,
        I32ShrS => (a as i32).wrapping_shr(b as u32) as u32 as u64,
        I32Rotl => (a as u32).rotate_left(b as u32) as u64,
        I32Rotr => (a as u32).rotate_right(b as u32) as u64,
        I32And => a & b,
        I32Or => a | b,
        I32Xor => a ^ b,
        I32Eq => (a == b) as u64,
        F32Eq => (f32::from_bits(a as u32) == f32::from_bits(b as u32)) as u64,
        I32Ne => (a != b) as u64,
        F32Ne => (f32::from_bits(a as u32) != f32::from_bits(b as u32)) as u64,
        I32LtU => (a < b) as u64,
        I32LtS => ((a as i32) < (b as i32)) as u64,
        F32Lt => (f32::from_bits(a as u32) < f32::from_bits(b as u32)) as u64,
        I32GtU => (a > b) as u64,
        I32GtS => ((a as i32) > (b as i32)) as u64,
        F32Gt => (f32::from_bits(a as u32) > f32::from_bits(b as u32)) as u64,
        I32LeU => (a <= b) as u64,
        I32LeS => ((a as i32) <= (b as i32)) as u64,
        F32Le => (f32::from_bits(a as u32) <= f32::from_bits(b as u32)) as u64,
        I32GeU => (a >= b) as u64,
        I32GeS => ((a as i32) >= (b as i32)) as u64,
        F32Ge => (f32::from_bits(a as u32) >= f32::from_bits(b as u32)) as u64,
        I32DivU => (a as u32).checked_div(b as u32).ok_or(Trap::DivisionByZero)? as u64,
        I32RemU => (a as u32).checked_rem(b as u32).ok_or(Trap::DivisionByZero)? as u64,
        I32DivS => (a as i32).checked_div(b as i32).ok_or(if b==0{Trap::DivisionByZero}else{Trap::IntegerOverflow})? as u32 as u64,
        I32RemS => if b as i32==0{return Err(Trap::DivisionByZero)} else {(a as i32).wrapping_rem(b as i32) as u32 as u64},
        F32Add => (f32::from_bits(a as u32) + f32::from_bits(b as u32)).to_bits() as u64,
        F32Sub => (f32::from_bits(a as u32) - f32::from_bits(b as u32)).to_bits() as u64,
        F32Mul => (f32::from_bits(a as u32) * f32::from_bits(b as u32)).to_bits() as u64,
        F32Div => (f32::from_bits(a as u32) / f32::from_bits(b as u32)).to_bits() as u64,
        F32Min => extreme!(f32::from_bits(a as u32),f32::from_bits(b as u32),<,|) as u64,
        F32Max => extreme!(f32::from_bits(a as u32),f32::from_bits(b as u32),>,&) as u64,
        F32Copysign => f32::from_bits(a as u32).copysign(f32::from_bits(b as u32)).to_bits() as u64,
        I64Add => a.wrapping_add(b),
        I64Sub => a.wrapping_sub(b),
        I64Mul => a.wrapping_mul(b),
        I64Shl => a.wrapping_shl(b as u32),
        I64ShrU => a.wrapping_shr(b as u32),
        I64ShrS => (a as i64).wrapping_shr(b as u32) as u64,
        I64Rotl => a.rotate_left(b as u32),
        I64Rotr => a.rotate_right(b as u32),
        I64And => a & b,
        I64Or => a | b,
        I64Xor => a ^ b,
        I64Eq => (a == b) as u64,
        F64Eq => (f64::from_bits(a) == f64::from_bits(b)) as u64,
        I64Ne => (a != b) as u64,
        F64Ne => (f64::from_bits(a) != f64::from_bits(b)) as u64,
        I64LtU => (a < b) as u64,
        I64LtS => ((a as i64) < (b as i64)) as u64,
        F64Lt => (f64::from_bits(a) < f64::from_bits(b)) as u64,
        I64GtU => (a > b) as u64,
        I64GtS => ((a as i64) > (b as i64)) as u64,
        F64Gt => (f64::from_bits(a) > f64::from_bits(b)) as u64,
        I64LeU => (a <= b) as u64,
        I64LeS => ((a as i64) <= (b as i64)) as u64,
        F64Le => (f64::from_bits(a) <= f64::from_bits(b)) as u64,
        I64GeU => (a >= b) as u64,
        I64GeS => ((a as i64) >= (b as i64)) as u64,
        F64Ge => (f64::from_bits(a) >= f64::from_bits(b)) as u64,
        I64DivU => a.checked_div(b).ok_or(Trap::DivisionByZero)?,
        I64RemU => a.checked_rem(b).ok_or(Trap::DivisionByZero)?,
        I64DivS => (a as i64).checked_div(b as i64).ok_or(if b==0{Trap::DivisionByZero}else{Trap::IntegerOverflow})? as u64,
        I64RemS => if b==0{return Err(Trap::DivisionByZero)} else {(a as i64).wrapping_rem(b as i64) as u64},
        F64Add => (f64::from_bits(a) + f64::from_bits(b)).to_bits(),
        F64Sub => (f64::from_bits(a) - f64::from_bits(b)).to_bits(),
        F64Mul => (f64::from_bits(a) * f64::from_bits(b)).to_bits(),
        F64Div => (f64::from_bits(a) / f64::from_bits(b)).to_bits(),
        F64Min => extreme!(f64::from_bits(a),f64::from_bits(b),<,|),
        F64Max => extreme!(f64::from_bits(a),f64::from_bits(b),>,&),
        F64Copysign => f64::from_bits(a).copysign(f64::from_bits(b)).to_bits(),
    }
}

impl Math {
    pub(super) fn total(self) -> bool {
        use Math::*;
        !matches!(
            self,
            I32DivU
                | I32DivS
                | I32RemU
                | I32RemS
                | I64DivU
                | I64DivS
                | I64RemU
                | I64RemS
                | I32TruncF32S
                | I32TruncF32U
                | I32TruncF64S
                | I32TruncF64U
                | I64TruncF32S
                | I64TruncF32U
                | I64TruncF64S
                | I64TruncF64U
        )
    }
}
