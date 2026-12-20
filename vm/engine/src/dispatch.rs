//! Directly link common register instructions after image verification.
//! No data from the image is interpreted as a function pointer. Keep each
//! chain bounded even when LLVM declines to emit a tail call.
use super::*;

// Narrow functions can address the whole window with a single byte.
// The verifier checks the smaller logical limit before linking.
pub(super) const WINDOW: usize = 256;
type Regs = [u64; WINDOW];
// Pass all six words in registers on x86-64, including Windows. These
// signatures are internal to Rust, never exported through a C boundary.
#[cfg(target_arch = "x86_64")]
macro_rules! handler {
    ($name:ident $args:tt -> Stop $body:block) => {
        #[allow(improper_ctypes_definitions)]
        extern "sysv64" fn $name $args -> Stop $body
    };
}
#[cfg(not(target_arch = "x86_64"))]
macro_rules! handler {
    ($name:ident $args:tt -> Stop $body:block) => {
        fn $name $args -> Stop $body
    };
}
#[cfg(target_arch = "x86_64")]
#[allow(improper_ctypes_definitions)]
type Handler = extern "sysv64" fn(&[Step], &mut Regs, &mut Data<'_>, usize, u32) -> Stop;
#[cfg(not(target_arch = "x86_64"))]
type Handler = fn(&[Step], &mut Regs, &mut Data<'_>, usize, u32) -> Stop;

#[cfg(target_arch = "wasm32")]
#[derive(Debug, Clone, Copy)]
enum Target {
    One(Kind),
    Group(Handler),
}
#[cfg(not(target_arch = "wasm32"))]
type Target = Handler;
#[cfg(not(target_arch = "wasm32"))]
fn group(h: Handler) -> Target {
    h
}
#[cfg(target_arch = "wasm32")]
fn group(h: Handler) -> Target {
    Target::Group(h)
}

pub(super) struct Data<'a> {
    #[cfg(feature = "hybrid")]
    pub native_blocks: &'a mut u64,
    pub program: &'a Program,
    pub memory: &'a mut [u8],
    pub globals: &'a mut [u64],
}
#[derive(Debug, Clone, Copy)]
pub(super) struct Step {
    run: Target,
    d: u8,
    a: u8,
    b: u8,
    c: u8,
    n: u32,
}

#[derive(Clone, Copy)]
struct Args {
    a: u64,
    b: u64,
    c: u64,
}
impl Args {
    #[inline(always)]
    fn read(r: &Regs, s: &Step) -> Self {
        Self {
            a: r[s.a as usize],
            b: r[s.b as usize],
            c: r[s.c as usize],
        }
    }
}
#[derive(Clone, Copy)]
// A scalar return keeps the tail position intact on Windows x86-64.
// Returning two fields can force a call, an unpack and a repack in each handler.
#[repr(transparent)]
struct Stop(u64);
impl Stop {
    #[inline(always)]
    fn at(pc: usize, left: u32) -> Self {
        Self((pc as u64) | ((left as u64) << 32))
    }
    fn pc(self) -> usize {
        self.0 as u32 as usize
    }
    fn left(self) -> u32 {
        (self.0 >> 32) as u32
    }
}
#[cfg(target_arch = "wasm32")]
mod slow {
    use super::*;
    #[inline(always)]
    pub(super) fn apply(
        _: &Step,
        _: Args,
        _: &mut Regs,
        _: &mut Data<'_>,
        pc: usize,
        left: u32,
    ) -> Result<usize, Stop> {
        Err(Stop::at(pc, left))
    }
}
#[cfg(not(target_arch = "wasm32"))]
handler! {slow(_: &[Step], _: &mut Regs, _: &mut Data<'_>, pc: usize, left: u32) -> Stop {
    Stop::at(pc,left)
}}
#[cfg(target_arch = "wasm32")]
#[inline(always)]
fn next(_: &[Step], _: &mut Regs, _: &mut Data<'_>, pc: usize, left: u32) -> Stop {
    Stop::at(pc, left - 1)
}
#[cfg(not(target_arch = "wasm32"))]
#[inline(always)]
fn next(code: &[Step], regs: &mut Regs, data: &mut Data<'_>, pc: usize, left: u32) -> Stop {
    if left == 1 {
        return Stop::at(pc, 0);
    }
    let Some(step) = code.get(pc) else {
        return Stop::at(pc, left - 1);
    };
    (step.run)(code, regs, data, pc, left - 1)
}

macro_rules! define {
    ($name:ident, |$r:ident,$s:ident,$args:ident,$data:ident,$pc:ident,$left:ident| $body:expr) => {
        mod $name {
            use super::*;
            #[inline(always)]
            #[allow(unused_variables)]
            pub(super) fn apply(
                $s: &Step,
                $args: Args,
                $r: &mut Regs,
                $data: &mut Data<'_>,
                $pc: usize,
                $left: u32,
            ) -> Result<usize, Stop> {
                Ok($body)
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        handler! {$name(
            code: &[Step],
            regs: &mut Regs,
            data: &mut Data<'_>,
            pc: usize,
            left: u32,
        ) -> Stop {
            let Some(step) = code.get(pc) else {
                return Stop::at(pc,left);
            };
            let dest = match $name::apply(step, Args::read(regs,step), regs, data, pc, left) {
                Ok(dest) => dest,
                Err(stop) => return stop,
            };
            next(code, regs, data, dest, left)
        }}
    };
}
macro_rules! assign {
    ($name:ident, |$x:ident,$y:ident,$n:ident| $body:expr) => {
        define!($name, |r, s, args, data, pc, left| {
            let $x = args.a;
            let $y = args.b;
            let $n = s.n;
            r[s.d as usize] = $body;
            pc + 1
        });
    };
}
assign!(constant, |x, y, n| n as u64);
assign!(mov, |x, y, n| x);
assign!(plus, |x, y, n| (x as u32).wrapping_add(y as u32) as u64);
assign!(minus, |x, y, n| (x as u32).wrapping_sub(y as u32) as u64);
assign!(add, |x, y, n| (x as u32).wrapping_add(n) as u64);
assign!(and, |x, y, n| x & n as u64);
assign!(plus64, |x, y, n| x.wrapping_add(y));
assign!(xor64, |x, y, n| x ^ y);
assign!(or64, |x, y, n| x | y);
assign!(rot, |x, y, n| x.rotate_left(n));
define!(get, |r, s, args, data, pc, left| {
    r[s.d as usize] = data.globals[s.n as usize];
    pc + 1
});
define!(set, |r, s, args, data, pc, left| {
    data.globals[s.n as usize] = args.a;
    pc + 1
});
// Common floating point constants have at least eight low zero bits.
// Store their other bits directly in the step, avoiding the bytecode load.
define!(constant64, |r, s, args, data, pc, left| {
    r[s.d as usize] = u64::from_le_bytes([
        0,
        s.a,
        s.b,
        s.c,
        s.n as u8,
        (s.n >> 8) as u8,
        (s.n >> 16) as u8,
        (s.n >> 24) as u8,
    ]);
    pc + 1
});
define!(constant_wide, |r, s, args, data, pc, left| {
    let Some(&Op::Const(_, n)) = data.program.code.get(pc) else {
        return Err(Stop::at(pc, left));
    };
    r[s.d as usize] = n;
    pc + 1
});
define!(select, |r, s, args, data, pc, left| {
    r[s.d as usize] = if args.c != 0 { args.a } else { args.b };
    pc + 1
});
define!(branch, |r, s, args, data, pc, left| {
    if (args.a != 0) == (s.c != 0) {
        s.n as usize
    } else {
        pc + 1
    }
});
define!(jump, |r, s, args, data, pc, left| s.n as usize);
define!(jump_mov, |r, s, args, data, pc, left| {
    r[s.d as usize] = args.a;
    s.n as usize
});
macro_rules! mem {
    ($read:ident,$absolute:ident,$write:ident,$ty:ty) => {
        define!($read, |r, s, args, data, pc, left| {
            let at = (args.a as u32 as usize).saturating_add(s.n as usize);
            let Some(bytes) = data.memory.get(at..).and_then(|m| m.first_chunk()) else {
                return Err(Stop::at(pc, left));
            };
            r[s.d as usize] = <$ty>::from_le_bytes(*bytes) as u64;
            pc + 1
        });
        define!($absolute, |r, s, args, data, pc, left| {
            let Some(bytes) = data
                .memory
                .get(s.n as usize..)
                .and_then(|m| m.first_chunk())
            else {
                return Err(Stop::at(pc, left));
            };
            r[s.d as usize] = <$ty>::from_le_bytes(*bytes) as u64;
            pc + 1
        });
        define!($write, |r, s, args, data, pc, left| {
            let at = (args.a as u32 as usize).saturating_add(s.n as usize);
            let Some(bytes) = data.memory.get_mut(at..).and_then(|m| m.first_chunk_mut()) else {
                return Err(Stop::at(pc, left));
            };
            *bytes = (args.b as $ty).to_le_bytes();
            pc + 1
        });
    };
}
mem!(load8, abs8, store8, u8);
mem!(load16, abs16, store16, u16);
mem!(load32, abs32, store32, u32);
mem!(load64, abs64, store64, u64);

// Small bulk operations cost exactly one unit of fuel. Longer ranges
// and faults resume at the original opcode to preserve trap priority.
define!(small_copy, |r, s, args, data, pc, left| {
    let (dst, src, n) = (args.a as usize, args.b as usize, args.c as usize);
    if n >= 64
        || dst
            .max(src)
            .checked_add(n)
            .is_none_or(|end| end > data.memory.len())
    {
        return Err(Stop::at(pc, left));
    }
    data.memory.copy_within(src..src + n, dst);
    pc + 1
});
define!(small_fill, |r, s, args, data, pc, left| {
    let (dst, n) = (args.a as usize, args.c as usize);
    if n >= 64 || dst.checked_add(n).is_none_or(|end| end > data.memory.len()) {
        return Err(Stop::at(pc, left));
    }
    data.memory[dst..dst + n].fill(args.b as u8);
    pc + 1
});
define!(table_jump, |r, s, args, data, pc, left| {
    let Op::Switch(first, count, ..) = data.program.code[pc] else {
        return Err(Stop::at(pc, left));
    };
    let label = data.program.switches[(first + (args.a as u32).min(count)) as usize];
    let target = data.program.targets[label as usize];
    if target.count > 1 {
        return Err(Stop::at(pc, left));
    }
    if let Some(dst) = target.result {
        r[dst as usize] = args.b
    }
    target.pc as usize
});

// Narrow signed loads have different high bits for i32 and i64.
macro_rules! signed {
    ($name:ident, $ty:ty, $out:ty) => {
        define!($name, |r, s, args, data, pc, left| {
            let offset = if s.c == 0 { args.a as u32 as usize } else { 0 };
            let Some(bytes) = data
                .memory
                .get(offset.saturating_add(s.n as usize)..)
                .and_then(|m| m.first_chunk())
            else {
                return Err(Stop::at(pc, left));
            };
            r[s.d as usize] = <$ty>::from_le_bytes(*bytes) as $out as u64;
            pc + 1
        });
    };
}
signed!(byte_i32, i8, u32);
signed!(half_i32, i16, u32);
signed!(byte_i64, i8, i64);
signed!(half_i64, i16, i64);
signed!(word_i64, i32, i64);

macro_rules! cmp {
    ($test:ident,$imm:ident,$op:tt,$ty:ty) => {
        define!($test, |r,s,args,data,pc,left| {
            if ((args.a as $ty) $op (args.b as $ty))==(s.c!=0) {s.n as usize} else {pc+1}
        });
        define!($imm, |r,s,args,data,pc,left| {
            let delta=i16::from_le_bytes([s.b,s.c]);
            if ((args.a as $ty) $op (s.n as $ty))==(s.d!=0) {pc.wrapping_add_signed(delta as isize)} else {pc+1}
        });
    }
}
cmp!(eq,eq_imm,==,u64);
cmp!(ge,ge_imm,>=,u64);
cmp!(gt,gt_imm,>,u64);
cmp!(le,le_imm,<=,u64);
cmp!(lt,lt_imm,<,u64);
cmp!(ge_s,ge_s_imm,>=,i32);
cmp!(gt_s,gt_s_imm,>,i32);
cmp!(le_s,le_s_imm,<=,i32);
cmp!(lt_s,lt_s_imm,<,i32);

// Keep the list and its two operand forms in sync. On a fault the
// original uncharged instruction runs once in the trap-reporting path.
macro_rules! math {
    (unary { $($op:ident => $one:ident,)* }
     binary { $($kind:ident => ($name:ident, $imm:ident),)* }) => {
        $(
            define!($one, |r, s, args, data, pc, left| {
                let Ok(value) = Math::$op.eval(args.a, 0)
                    else {return Err(Stop::at(pc, left))};
                r[s.d as usize] = value;
                pc + 1
            });
        )*
        $(
            define!($name, |r, s, args, data, pc, left| {
                let Ok(value) = Math::$kind.eval(args.a, args.b)
                    else {return Err(Stop::at(pc, left))};
                r[s.d as usize] = value;
                pc + 1
            });
            define!($imm, |r, s, args, data, pc, left| {
                let Ok(value) = Math::$kind.eval(args.a, s.n as u64)
                    else {return Err(Stop::at(pc, left))};
                r[s.d as usize] = value;
                pc + 1
            });
        )+
        fn numeric(kind: Math, immediate: bool) -> Kind {
            match kind {
                $(Math::$op => Kind::$one,)*
                $(Math::$kind => if immediate {Kind::$imm} else {Kind::$name},)*
                Math::I32WrapI64 => Kind::wrap,
                Math::I32ReinterpretF32 | Math::F32ReinterpretI32 |
                Math::I64ReinterpretF64 | Math::F64ReinterpretI64 => Kind::mov,
            }
        }
        handlers! {
            slow, constant, mov, plus, minus, add, and, plus64, xor64, or64, rot,
            get, set, constant64, constant_wide, select, branch, jump, jump_mov, wrap,
            small_copy, small_fill, table_jump, byte_i32, half_i32, byte_i64, half_i64, word_i64,
            load8, abs8, store8, load16, abs16, store16, load32, abs32, store32,
            load64, abs64, store64, eq, eq_imm, ge, ge_imm, gt, gt_imm, lt, lt_imm,
            le, le_imm, ge_s, gt_s, lt_s, le_s, ge_s_imm, gt_s_imm, lt_s_imm, le_s_imm,
            $($one,)* $($name, $imm,)+
        }
    }
}
assign!(wrap, |x, y, n| x as u32 as u64);

// Bundle straight-line runs. Individual entry points remain addressable.
// A short budget or trap resumes at the exact original instruction.
macro_rules! sequence {
    ($($op:ident $(($($arg:ident:$back:literal),+))?),+) => {{
        handler! {fused(code: &[Step], regs: &mut Regs, data: &mut Data<'_>, pc: usize, left: u32) -> Stop {
            const LEN: usize = [$(stringify!($op)),+].len();
            if left < LEN as u32 {
                return Stop::at(pc, left);
            }
            let Some(block) = code.get(pc..).and_then(|s| s.first_chunk::<LEN>()) else {
                return Stop::at(pc, left);
            };
            let mut i = 0;
            let mut dest = pc;
            // Each entry is the value at this step's destination after
            // committing the write. LLVM can discard unused entries.
            let mut saved = [0u64; LEN];
            $(
                #[allow(unused_mut)]
                let mut args = Args::read(regs, &block[i]);
                $($(args.$arg = saved[i - $back];)+)?
                dest = match $op::apply(&block[i], args, regs, data, dest, left - i as u32) {
                    Ok(next) => next,
                    Err(stop) => return stop,
                };
                saved[i] = regs[block[i].d as usize];
                i += 1;
                // Conditional fall-through may continue inside the group.
                if i < LEN && dest != pc + i {
                    return next(code, regs, data, dest, left - i as u32 + 1);
                }
            )+
            let _ = saved;
            next(code, regs, data, dest, left - i as u32 + 1)
        }}
        fused
    }}
}

// Keep numeric operands, register numbers, jump destinations and guest
// data out of the templates. Every handler reads these from the verified
// program. Only common opcode sequences share dispatch.
macro_rules! handlers {
    ($($op:ident),+ $(,)?) => {
        #[derive(Debug,Clone, Copy)]
        #[allow(non_camel_case_types)]
        enum Kind { $($op),+ }
        impl Kind {
            #[cfg(not(target_arch="wasm32"))]
            fn handler(self)->Target {match self {$( Self::$op => $op, )+}}
            #[cfg(target_arch="wasm32")]
            fn handler(self)->Target {Target::One(self)}
        }
        #[cfg(target_arch="wasm32")]
        fn drive(code:&[Step], r:&mut Regs, data:&mut Data<'_>, mut pc:usize,mut left:u32)->Stop{
            while left!=0 {
                let s=&code[pc];
                match s.run{
                    Target::Group(f)=>{
                        let end=f(code,r,data,pc,left);
                        if end.left()==left {return end}
                        pc=end.pc();
                        left=end.left();
                    }
                    Target::One(k)=>{
                        let dest=match k {$(Kind::$op => $op::apply(s,Args::read(r,s),r,data,pc,left),)+};
                        match dest { Ok(n)=>pc=n,Err(stop)=>return stop }
                        left-=1;
                    }
                }
            }
            Stop::at(pc,0)
        }
    };
}
math! {
    unary {
        I32Eqz => i32eqz,
        I32Clz => i32clz,
        I32Ctz => i32ctz,
        I32Popcnt => i32popcnt,
        I32Extend8S => ex8,
        I32Extend16S => i32extend16s,
        F32Abs => f32abs,
        F32Ceil => f32ceil,
        F32Floor => f32floor,
        F32Trunc => f32trunc,
        F32Nearest => f32nearest,
        F32Sqrt => f32sqrt,
        F32Neg => f32neg,
        I32TruncF32S => i32truncf32s,
        I32TruncSatF32S => i32truncsatf32s,
        F32ConvertI32S => f32converti32s,
        I32TruncF32U => i32truncf32u,
        I32TruncSatF32U => i32truncsatf32u,
        F32ConvertI32U => f32converti32u,
        I32TruncF64S => i32truncf64s,
        I32TruncSatF64S => i32truncsatf64s,
        F32ConvertI64S => f32converti64s,
        I32TruncF64U => i32truncf64u,
        I32TruncSatF64U => i32truncsatf64u,
        F32ConvertI64U => f32converti64u,
        I64Eqz => i64eqz,
        I64Clz => i64clz,
        I64Ctz => ctz64,
        I64Popcnt => i64popcnt,
        I64Extend8S => i64extend8s,
        I64Extend16S => i64extend16s,
        I64Extend32S => i64extend32s,
        F64Abs => f64abs,
        F64Ceil => f64ceil,
        F64Floor => f64floor,
        F64Trunc => f64trunc,
        F64Nearest => f64nearest,
        F64Sqrt => f64sqrt,
        F64Neg => f64neg,
        I64TruncF32S => i64truncf32s,
        I64TruncSatF32S => i64truncsatf32s,
        F64ConvertI32S => f64converti32s,
        I64TruncF32U => i64truncf32u,
        I64TruncSatF32U => i64truncsatf32u,
        F64ConvertI32U => f64converti32u,
        I64TruncF64S => i64truncf64s,
        I64TruncSatF64S => i64truncsatf64s,
        F64ConvertI64S => f64converti64s,
        I64TruncF64U => i64truncf64u,
        I64TruncSatF64U => i64truncsatf64u,
        F64ConvertI64U => f64converti64u,
        F32DemoteF64 => f32demotef64,
        F64PromoteF32 => f64promotef32,
        I64ExtendI32S => i64extendi32s,
        I64ExtendI32U => i64extendi32u,
    }
    binary {
        I32Add => (i32add, i32add_imm),
        I32Sub => (i32sub, i32sub_imm),
        I32Mul => (mul, muli),
        I32Shl => (shl, shli),
        I32ShrU => (shr, shri),
        I32ShrS => (i32shrs, i32shrs_imm),
        I32Rotl => (i32rotl, i32rotl_imm),
        I32Rotr => (i32rotr, i32rotr_imm),
        I32And => (and32, and32i),
        I32Or => (or, ori),
        I32Xor => (xor32, xor32i),
        I32Eq => (equals, equalsi),
        F32Eq => (f32eq, f32eq_imm),
        I32Ne => (different, differenti),
        F32Ne => (f32ne, f32ne_imm),
        I32LtU => (less, lessi),
        I32LtS => (lesss, lesssi),
        F32Lt => (f32lt, f32lt_imm),
        I32GtU => (more, morei),
        I32GtS => (mores, moresi),
        F32Gt => (f32gt, f32gt_imm),
        I32LeU => (i32leu, i32leu_imm),
        I32LeS => (i32les, i32les_imm),
        F32Le => (f32le, f32le_imm),
        I32GeU => (moreeq, moreeqi),
        I32GeS => (i32ges, i32ges_imm),
        F32Ge => (f32ge, f32ge_imm),
        I32DivU => (i32divu, i32divu_imm),
        I32RemU => (i32remu, i32remu_imm),
        I32DivS => (i32divs, i32divs_imm),
        I32RemS => (i32rems, i32rems_imm),
        F32Add => (f32add, f32add_imm),
        F32Sub => (f32sub, f32sub_imm),
        F32Mul => (f32mul, f32mul_imm),
        F32Div => (f32div, f32div_imm),
        F32Min => (f32min, f32min_imm),
        F32Max => (f32max, f32max_imm),
        F32Copysign => (f32copysign, f32copysign_imm),
        I64Add => (i64add, i64add_imm),
        I64Sub => (i64sub, i64sub_imm),
        I64Mul => (mul64, mul64i),
        I64Shl => (shl64, shl64i),
        I64ShrU => (shr64, shr64i),
        I64ShrS => (i64shrs, i64shrs_imm),
        I64Rotl => (i64rotl, i64rotl_imm),
        I64Rotr => (i64rotr, i64rotr_imm),
        I64And => (and64, and64i),
        I64Or => (i64or, i64or_imm),
        I64Xor => (xor, xori),
        I64Eq => (i64eq, i64eq_imm),
        F64Eq => (f64eq, f64eq_imm),
        I64Ne => (i64ne, i64ne_imm),
        F64Ne => (f64ne, f64ne_imm),
        I64LtU => (less64, less64i),
        I64LtS => (i64lts, i64lts_imm),
        F64Lt => (f64lt, f64lt_imm),
        I64GtU => (more64, more64i),
        I64GtS => (i64gts, i64gts_imm),
        F64Gt => (f64gt, f64gt_imm),
        I64LeU => (i64leu, i64leu_imm),
        I64LeS => (i64les, i64les_imm),
        F64Le => (f64le, f64le_imm),
        I64GeU => (i64geu, i64geu_imm),
        I64GeS => (i64ges, i64ges_imm),
        F64Ge => (f64ge, f64ge_imm),
        I64DivU => (i64divu, i64divu_imm),
        I64RemU => (i64remu, i64remu_imm),
        I64DivS => (i64divs, i64divs_imm),
        I64RemS => (i64rems, i64rems_imm),
        F64Add => (f64add, f64add_imm),
        F64Sub => (f64sub, f64sub_imm),
        F64Mul => (f64mul, f64mul_imm),
        F64Div => (f64div, f64div_imm),
        F64Min => (f64min, f64min_imm),
        F64Max => (f64max, f64max_imm),
        F64Copysign => (f64copysign, f64copysign_imm),
    }
}
// Match the actual register flow once, at link time. The result at
// steps[from].d is usable only if no later step overwrote that slot.
fn forwards(steps: &[Step], at: usize, back: usize, src: u8) -> bool {
    let Some(from) = at.checked_sub(back) else {
        return false;
    };
    back > 0 && steps[from].d == src && !steps[from + 1..at].iter().any(|s| s.d == src)
}
// Check register flow once during linking. If a source is different
// or has been overwritten, try a less specialized group or a single step.
macro_rules! guarded {
    ($steps:ident; $($op:ident),+) => { true };
    ($steps:ident; $($op:ident $(($($arg:ident:$back:literal),+))?),+) => {{
        let mut index = 0;
        let mut valid = true;
        $(
            let _ = stringify!($op);
            $($(valid &= forwards($steps, index, $back, $steps[index].$arg);)+)?
            index += 1;
        )+
        let _ = index;
        valid
    }}
}
macro_rules! bundles {
    ($([$($step:ident $(($($arg:ident:$back:literal),+))?),+]),+ $(,)?) => {
        pub(super) fn bundle(ops: &[Kind], steps: &[Step]) -> (Target,usize) {
            match ops {
                $([$(Kind::$step),+, ..] if guarded!(steps; $($step $(($($arg:$back),+))?),+) =>
                    (group(sequence!($($step $(($($arg:$back),+))?),+)), [$(stringify!($step)),+].len()),)+
                _ => (ops[0].handler(),1)
            }
        }
    }
}
mod patterns;

#[derive(Debug)]
pub(super) struct Linked {
    pub steps: Vec<Step>,
    pub batches: Vec<batch::Plan>,
    pub rolls: Vec<rolling::Rolling>,
    pub entries: Vec<recursion::Entry>,
}

// Each generated block ends just before a call or return. The usual
// dispatcher handles that boundary and charges it separately. A short
// budget leaves the first instruction for the single-step evaluator.
#[cfg(feature = "hybrid")]
handler! {native(code: &[Step], r: &mut Regs, data: &mut Data<'_>, pc: usize, left: u32) -> Stop {
    let block = &data.program.native.blocks[code[pc].n as usize];
    if left < block.len as u32 {
        return Stop::at(pc, left);
    }
    (block.run)(r.first_chunk_mut().unwrap());
    *data.native_blocks += 1;
    Stop::at(pc + block.len, left - block.len as u32)
}}

pub(super) fn link(m: &Program) -> Linked {
    let fallback = Step {
        run: Kind::slow.handler(),
        d: 0,
        a: 0,
        b: 0,
        c: 0,
        n: 0,
    };
    // Build once per program. Store the short-lived opcode tags separately
    // so the native path only carries the resolved handler and operands.
    let mut steps = vec![fallback; m.code.len()];
    let mut kinds = vec![Kind::slow; m.code.len()];
    let entries: Vec<_> = (0..m.functions.len())
        .map(|i| recursion::entry(m, i as u32))
        .collect();
    let mut narrow = false;
    let mut funcs = m.functions.iter().skip(m.imports.len()).peekable();
    for (pc, (&op, dest)) in m.code.iter().zip(&mut steps).enumerate() {
        if funcs.peek().is_some_and(|f| f.entry as usize == pc) {
            narrow = funcs.next().unwrap().registers <= WINDOW;
        }
        if !narrow {
            continue;
        }
        use Kind::*;
        use Op::*;
        let (run, d, a, b, c, n): (Kind, Reg, Reg, Reg, Reg, u32) = match op {
            // A direct call already owns a slow dispatch slot. Cache
            // ordinary callee layouts in its spare operands. Verification
            // ensures params <= locals <= registers and registers >= 1.
            Call(index, _)
                if index as usize >= m.imports.len()
                    && matches!(entries[index as usize], recursion::Entry::General) =>
            {
                let f = m.functions[index as usize];
                if f.registers > u8::MAX as usize {
                    continue;
                }
                let params = m.signatures[f.signature as usize].params.len();
                (
                    slow,
                    params as Reg,
                    f.locals as Reg,
                    f.registers as Reg,
                    0,
                    f.entry,
                )
            }
            Const(d, v) if v <= u32::MAX as u64 => (constant, d, 0, 0, 0, v as u32),
            Const(d, v) if v & 255 == 0 => {
                let bytes = v.to_le_bytes();
                (
                    constant64,
                    d,
                    bytes[1].into(),
                    bytes[2].into(),
                    bytes[3].into(),
                    (v >> 32) as u32,
                )
            }
            Const(d, _) => (constant_wide, d, 0, 0, 0, 0),
            Mov(d, a) => (mov, d, a, 0, 0, 0),
            Get(d, i) => (get, d, 0, 0, 0, i),
            Set(i, a) => (set, 0, a, 0, 0, i),
            Plus(d, a, b) => (plus, d, a, b, 0, 0),
            Minus(d, a, b) => (minus, d, a, b, 0, 0),
            Add(d, a, n) => (add, d, a, 0, 0, n),
            And(d, a, n) => (and, d, a, 0, 0, n),
            Plus64(d, a, b) => (plus64, d, a, b, 0, 0),
            Xor64(d, a, b) => (xor64, d, a, b, 0, 0),
            Or64(d, a, b) => (or64, d, a, b, 0, 0),
            Rot64(d, a, n) => (rot, d, a, 0, 0, n),
            Select(d, a, b, c) => (select, d, a, b, c, 0),
            Copy(d, a, b) => (small_copy, 0, d, a, b, 0),
            Fill(d, a, b) => (small_fill, 0, d, a, b, 0),
            Switch(_, _, a, b) => (table_jump, 0, a, b, 0, 0),
            Read(k, d, a, n) => (
                match k {
                    Load::Byte => load8,
                    Load::Half => load16,
                    Load::Word => load32,
                    Load::Double => load64,
                    Load::ByteS => byte_i32,
                    Load::HalfS => half_i32,
                    Load::LongByteS => byte_i64,
                    Load::LongHalfS => half_i64,
                    Load::LongWordS => word_i64,
                },
                d,
                a,
                0,
                0,
                n,
            ),
            Absolute(k, d, n) => (
                match k {
                    Load::Byte => abs8,
                    Load::Half => abs16,
                    Load::Word => abs32,
                    Load::Double => abs64,
                    Load::ByteS => byte_i32,
                    Load::HalfS => half_i32,
                    Load::LongByteS => byte_i64,
                    Load::LongHalfS => half_i64,
                    Load::LongWordS => word_i64,
                },
                d,
                0,
                0,
                1,
                n,
            ),
            Write(k, a, b, n) => (
                match k {
                    1 => store8,
                    2 => store16,
                    4 => store32,
                    8 => store64,
                    _ => continue,
                },
                0,
                a,
                b,
                0,
                n,
            ),
            Branch(l, _, a, yes) if m.targets[l as usize].result.is_none() => {
                (branch, 0, a, 0, yes as Reg, m.targets[l as usize].pc)
            }
            Jump(l, a) => {
                let t = m.targets[l as usize];
                if t.count > 1 {
                    continue;
                }
                match t.result {
                    Some(d) => (jump_mov, d, a, 0, 0, t.pc),
                    None => (jump, 0, 0, 0, 0, t.pc),
                }
            }
            Test(k, a, b, l, yes) => {
                use crate::Math::*;
                let f: Kind = match k {
                    I32Eq | I32Ne | I64Eq | I64Ne => eq,
                    I32LtU | I64LtU => lt,
                    I32LtS => lt_s,
                    I32GeU | I64GeU => ge,
                    I32GeS => ge_s,
                    I32LeU | I64LeU => le,
                    I32LeS => le_s,
                    I32GtU | I64GtU => gt,
                    I32GtS => gt_s,
                    _ => continue,
                };
                (
                    f,
                    0,
                    a,
                    b,
                    (yes ^ matches!(k, I32Ne | I64Ne)) as Reg,
                    m.targets[l as usize].pc,
                )
            }
            TestImm(k, a, n, l, yes) => {
                use crate::Math::*;
                let f: Kind = match k {
                    I32Eq | I32Ne | I64Eq | I64Ne => eq_imm,
                    I32LtU | I64LtU => lt_imm,
                    I32LtS => lt_s_imm,
                    I32GeU | I64GeU => ge_imm,
                    I32GeS => ge_s_imm,
                    I32LeU | I64LeU => le_imm,
                    I32LeS => le_s_imm,
                    I32GtU | I64GtU => gt_imm,
                    I32GtS => gt_s_imm,
                    _ => continue,
                };
                let Ok(delta) = i16::try_from(m.targets[l as usize].pc as i64 - pc as i64) else {
                    continue;
                };
                let [b, c] = delta.to_le_bytes();
                (
                    f,
                    (yes ^ matches!(k, I32Ne | I64Ne)) as Reg,
                    a,
                    b as Reg,
                    c as Reg,
                    n,
                )
            }
            Math(k, d, a, b) => (numeric(k, false), d, a, b, 0, 0),
            Imm(k, d, a, n) => (numeric(k, true), d, a, 0, 0, n),
            _ => continue,
        };
        kinds[pc] = run;
        *dest = Step {
            run: fallback.run,
            d: d as u8,
            a: a as u8,
            b: b as u8,
            c: c as u8,
            n,
        };
    }
    // A constant selector does not imply a constant callee in a mutable table.
    let mutable = tables::written(m);
    let mut batches = Vec::new();
    let mut rolls = Vec::new();
    for (pc, &op) in m.code.iter().enumerate() {
        if let Some(plan) = batch::plan(m, pc, op, &mutable) {
            let head = plan.start;
            kinds[head] = Kind::slow;
            steps[head].n = batches.len() as u32;
            batches.push(plan);
        } else if let Some(roll) = rolling::analyze(m, pc, op) {
            kinds[roll.start] = Kind::slow;
            steps[roll.start].n = rolls.len() as u32;
            rolls.push(roll);
        }
    }
    // Avoid matching long patterns again inside a straight-line group.
    // Branch targets must still get their own full entry. Every other
    // position retains a valid scalar handler for interrupted groups.
    let mut incoming = vec![false; steps.len() + 1];
    for t in &m.targets {
        if let Some(bit) = incoming.get_mut(t.pc as usize) {
            *bit = true;
        }
    }
    let mut covered = 0;
    for pc in 0..steps.len() {
        if pc < covered && !incoming[pc] {
            steps[pc].run = kinds[pc].handler();
        } else {
            let (run, len) = patterns::bundle(&kinds[pc..], &steps[pc..]);
            steps[pc].run = run;
            covered = pc + len;
        }
    }
    #[cfg(feature = "hybrid")]
    for (i, block) in m.native.blocks.iter().enumerate() {
        steps[block.pc] = Step {
            run: group(native),
            n: i as u32,
            ..fallback
        };
    }
    Linked {
        steps,
        batches,
        rolls,
        entries,
    }
}

impl Linked {
    /// Valid only at an Op::Call instruction in this module.
    #[inline(always)]
    pub(super) fn direct(&self, pc: usize) -> Option<(usize, FrameLayout)> {
        let s = &self.steps[pc];
        (s.b != 0).then_some((
            s.n as usize,
            FrameLayout {
                registers: s.b as usize,
                locals: s.a as usize,
                params: s.d as usize,
            },
        ))
    }

    #[inline]
    pub(super) fn rolling(&self, pc: usize) -> Option<&rolling::Rolling> {
        self.rolls
            .get(self.steps[pc].n as usize)
            .filter(|p| p.start == pc)
    }
    pub(super) fn batch(&self, pc: usize) -> Option<&batch::Plan> {
        self.batches
            .get(self.steps[pc].n as usize)
            .filter(|p| p.start == pc)
    }
}

#[inline(always)]
pub(super) fn execute(
    code: &[Step],
    regs: &mut [u64],
    data: &mut Data<'_>,
    pc: &mut usize,
    fuel: &mut u64,
) -> bool {
    // The budget also limits native recursion independently of tail-call
    // optimization. The slow path charges the first unexecuted opcode.
    // The Wasm driver always iterates. No native call chain to bound.
    #[cfg(target_arch = "wasm32")]
    let budget = (*fuel).min(u32::MAX as u64) as u32;
    #[cfg(not(target_arch = "wasm32"))]
    let budget = (*fuel).min(if cfg!(debug_assertions) { 32 } else { 96 }) as u32;
    if budget == 0 {
        return false;
    }
    let r = regs.first_chunk_mut().unwrap();
    #[cfg(target_arch = "wasm32")]
    let stop = drive(code, r, data, *pc, budget);
    #[cfg(not(target_arch = "wasm32"))]
    let stop = (code[*pc].run)(code, r, data, *pc, budget);
    *fuel -= (budget - stop.left()) as u64;
    *pc = stop.pc();
    stop.left() == 0
}

#[cfg(all(test, feature = "compiler"))]
mod tests {
    use super::*;

    // The spec tests may constant-fold arithmetic before reaching the
    // dispatcher. Exercise every real handler with register inputs too.
    #[test]
    fn all_scalar_handlers_match_the_evaluator_or_defer_the_same_fault() {
        let mut data = Data {
            #[cfg(feature = "hybrid")]
            native_blocks: &mut 0,
            program: &Program::default(),
            memory: &mut [],
            globals: &mut [],
        };
        for &kind in Math::ALL {
            for immediate in [false, true] {
                let code = [Step {
                    run: numeric(kind, immediate).handler(),
                    d: 0,
                    a: 0,
                    b: 1,
                    c: 0,
                    n: 3,
                }];
                for (x, y) in [
                    (0, 0),
                    (0x8000_0000, u32::MAX.into()),
                    (42, 7),
                    (1.25f64.to_bits(), 2.5f64.to_bits()),
                    (f64::INFINITY.to_bits(), 1),
                    (u64::MAX, 2),
                    (i64::MIN as u64, u64::MAX),
                ] {
                    let mut regs = [0; WINDOW];
                    regs[0] = x;
                    regs[1] = y;
                    let (mut pc, mut fuel) = (0, 1);
                    let done = execute(&code, &mut regs, &mut data, &mut pc, &mut fuel);
                    let expected = kind.eval(x, if immediate { 3 } else { y });
                    match expected {
                        Ok(value) => {
                            assert_eq!((done, pc, fuel, regs[0]), (true, 1, 0, value), "{kind:?}")
                        }
                        Err(_) => {
                            assert_eq!((done, pc, fuel, regs[0]), (false, 0, 1, x), "{kind:?}")
                        }
                    }
                }
            }
        }
    }

    mod sample {
        use super::*;
        bundles! { [add, add, plus(a:2,b:1)] }
    }

    #[test]
    fn forwarding_requires_the_same_source_without_an_intervening_write() {
        let add = |d, a, n| Step {
            run: Kind::add.handler(),
            d,
            a,
            b: 0,
            c: 0,
            n,
        };
        for (mid, a, expected) in [(2, 1, 17), (1, 1, 22), (2, 4, 18)] {
            let mut code = [
                add(1, 0, 6),
                add(mid, 0, 11),
                Step {
                    run: Kind::plus.handler(),
                    d: 3,
                    a,
                    b: mid,
                    c: 0,
                    n: 0,
                },
            ];
            code[0].run = sample::bundle(&[Kind::add, Kind::add, Kind::plus], &code).0;
            let mut regs = [0; WINDOW];
            regs[4] = 7;
            let mut data = Data {
                #[cfg(feature = "hybrid")]
                native_blocks: &mut 0,
                program: &Program::default(),
                memory: &mut [],
                globals: &mut [],
            };
            let (mut pc, mut fuel) = (0, 3);
            assert!(execute(&code, &mut regs, &mut data, &mut pc, &mut fuel));
            assert_eq!((regs[3], pc, fuel), (expected, 3, 0));
        }
    }

    // Compare the exact same register program with and without linking.
    // Fuel is a property of the lowered program, so comparing against a
    // separately lowered guest would miss partial execution in a group.
    #[test]
    fn every_budget_and_memory_fault_preserves_the_executed_prefix() {
        let module = Module::compile(
            &wat::parse_str(
                r#"(module
            (memory 1)
            (global (mut i32) (i32.const 0))
            (func (export "run") (param i32) (result i32)
                global.get 0 i32.const 1 i32.add global.set 0
                i32.const 0 global.get 0 i32.store
                i32.const 4 i32.const 3 i32.store
                local.get 0 i32.const 9 i32.store offset=4
                local.get 0 i32.load offset=4))"#,
            )
            .unwrap(),
        )
        .unwrap();
        let image = module.image().unwrap();
        let linked = Module::load(&image).unwrap();
        let mut single = link(&module.0);
        single.batches.clear();
        for step in &mut single.steps {
            step.run = Kind::slow.handler();
        }
        module.0.linked.set(single).unwrap();
        for address in [4, 65528, 65529, -4, -1] {
            for fuel in 0..=24 {
                let limits = Limits {
                    fuel,
                    ..Limits::default()
                };
                let mut fast = linked.instantiate(limits).unwrap();
                let mut plain = module.instantiate(limits).unwrap();
                for input in [address, 4] {
                    let go = |vm: &mut Instance<'_>| vm.call("run", &[Value::I32(input)]);
                    assert_eq!(go(&mut fast), go(&mut plain), "input={input}, fuel={fuel}");
                    assert!(
                        fast.memory() == plain.memory(),
                        "input={input}, fuel={fuel}"
                    );
                }
            }
        }
        // Never persist a local dispatch address in a bytecode image.
        assert_eq!(image, linked.image().unwrap());
        assert_eq!(image, module.image().unwrap());
    }
}

#[cfg(all(test, feature = "compiler"))]
mod validation;
