//! Experimental RNKit interpreter. Translate validated WebAssembly at build time
//! or load a structurally checked local image. Instructions contain no pointers.
#[cfg(feature = "compiler")]
mod compile;
#[cfg(feature = "hybrid")]
pub mod hybrid;
mod image;
#[cfg(feature = "compiler")]
mod optimize;
#[cfg(feature = "compiler")]
mod redirect;
pub use image::BYTECODE_VERSION;
#[cfg(feature = "compiler")]
pub use redirect::redirect;
use serde::{Deserialize, Serialize};
mod batch;
mod bytes;
mod dispatch;
mod execute;
mod flow;
mod memory;
mod resources;
mod tables;
pub use resources::Resource;
use resources::{Init, Required};
mod unary;
pub use unary::Unary;
mod numeric;
mod recursion;
mod rolling;
#[cfg(feature = "sampling")]
pub mod sampling;
pub mod screen;
mod smoothing;
pub use execute::{Host, Instance};
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ValType {
    I32,
    I64,
    F32,
    F64,
    FuncRef,
    ExternRef,
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Signature {
    params: Vec<ValType>,
    result: Vec<ValType>,
}
impl Signature {
    fn params(&self) -> &[ValType] {
        &self.params
    }
    fn results(&self) -> &[ValType] {
        self.result.as_slice()
    }
}

const CODE_LIMIT: usize = 2_000_000;
const TABLE_LIMIT: usize = 65536;
const FUNC_LIMIT: usize = 65536;
const UNSET: u32 = u32::MAX;
use numeric::Math;
use std::collections::BTreeMap;

pub const PAGE: usize = 65536;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trap {
    Unreachable,
    IntegerOverflow,
    DivisionByZero,
    InvalidConversion,
    Bounds,
    TableBounds,
    Uninitialized,
    IndirectSignature,
    Stack,
    Fuel,
    UnknownExport,
    Signature,
    Import,
    Host,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Value {
    I32(i32),
    I64(i64),
    F32(f32),
    F64(f64),
    /// Function index in the current instance. Null is represented by None.
    FuncRef(Option<u32>),
    /// Opaque handles under the caller’s control. Zero is reserved for null.
    ExternRef(Option<std::num::NonZeroU64>),
}

impl Value {
    fn raw(self, ty: ValType) -> Result<u64, Trap> {
        match (self, ty) {
            (Self::I32(n), ValType::I32) => Ok(n as u32 as u64),
            (Self::I64(n), ValType::I64) => Ok(n as u64),
            (Self::F32(x), ValType::F32) => Ok(x.to_bits() as u64),
            (Self::F64(x), ValType::F64) => Ok(x.to_bits()),
            (Self::FuncRef(f), ValType::FuncRef) => Ok(f.map_or(0, |i| u64::from(i) + 1)),
            (Self::ExternRef(r), ValType::ExternRef) => Ok(r.map_or(0, |v| v.get())),
            _ => Err(Trap::Signature),
        }
    }
    fn typed(n: u64, ty: ValType) -> Self {
        match ty {
            ValType::I32 => Self::I32(n as i32),
            ValType::I64 => Self::I64(n as i64),
            ValType::F32 => Self::F32(f32::from_bits(n as u32)),
            ValType::F64 => Self::F64(f64::from_bits(n)),
            ValType::FuncRef => Self::FuncRef(n.checked_sub(1).map(|i| i as u32)),
            ValType::ExternRef => Self::ExternRef(std::num::NonZeroU64::new(n)),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Limits {
    pub pages: u32,
    pub frames: usize,
    pub registers: usize,
    pub fuel: u64,
}
impl Default for Limits {
    fn default() -> Self {
        Self {
            // A gigabyte. A screen gets it only as it asks for more.
            pages: 16384,
            frames: 1024,
            registers: 131072,
            fuel: 10_000_000,
        }
    }
}

type Reg = u16;
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
enum Load {
    Word,
    Double,
    Byte,
    ByteS,
    Half,
    HalfS,
    LongByteS,
    LongHalfS,
    LongWordS,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
enum Op {
    Const(Reg, u64),
    Mov(Reg, Reg),
    Math(Math, Reg, Reg, Reg),
    Imm(Math, Reg, Reg, u32),
    Add(Reg, Reg, u32),
    Plus(Reg, Reg, Reg),
    Minus(Reg, Reg, Reg),
    And(Reg, Reg, u32),
    Plus64(Reg, Reg, Reg),
    Xor64(Reg, Reg, Reg),
    Or64(Reg, Reg, Reg),
    Rot64(Reg, Reg, u32),
    Test(Math, Reg, Reg, u32, bool),
    TestImm(Math, Reg, u32, u32, bool),
    Absolute(Load, Reg, u32),
    Get(Reg, u32),
    Set(u32, Reg),
    Select(Reg, Reg, Reg, Reg),
    Read(Load, Reg, Reg, u32),
    Write(u8, Reg, Reg, u32),
    Copy(Reg, Reg, Reg),
    Fill(Reg, Reg, Reg),
    Size(Reg),
    Grow(Reg, Reg),
    Jump(u32, Reg),
    Branch(u32, Reg, Reg, bool),
    Switch(u32, u32, Reg, Reg),
    Call(u32, Reg),
    Indirect(u32, Reg, Reg, u32),
    Tail(u32, Reg),
    TailIndirect(u32, Reg, Reg, u32),
    Return(Reg),
    ReturnMany(Reg, Reg),
    Trap,
    MemoryInit(Reg, Reg, Reg, u32),
    DataDrop(u32),
    IndexedMemory(u32),
    TableInit(u32, u32, Reg, Reg, Reg),
    ElemDrop(u32),
    TableCopy(u32, u32, Reg, Reg, Reg),
    TableFill(u32, Reg, Reg, Reg),
    TableGet(u32, Reg, Reg),
    TableSet(u32, Reg, Reg),
    TableGrow(u32, Reg, Reg, Reg),
    TableSize(u32, Reg),
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
struct Target {
    pc: u32,
    result: Option<Reg>,
    count: Reg,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
struct Function {
    signature: u32,
    entry: u32,
    locals: usize,
    registers: usize,
}

#[derive(Clone, Copy)]
struct FrameLayout {
    registers: usize,
    locals: usize,
    params: usize,
}

impl Function {
    fn layout(self, params: usize) -> FrameLayout {
        FrameLayout {
            registers: self.registers,
            locals: self.locals,
            params,
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
struct DataSegment {
    target: Option<(u32, Init)>,
    bytes: Vec<u8>,
}

/// A reusable, immutable program. All mutable state belongs to an instance.
#[derive(Default, Debug)]
pub struct Module(Program);

// Only this private representation can be decoded. All paths into Module
// must first validate Wasm or check the executable image.
#[derive(Default, Debug, Serialize, Deserialize)]
struct Program {
    #[cfg(feature = "hybrid")]
    #[serde(skip)]
    native: hybrid::Plan,
    #[serde(skip)]
    linked: std::sync::OnceLock<dispatch::Linked>,
    code: Vec<Op>,
    targets: Vec<Target>,
    switches: Vec<u32>,
    signatures: Vec<Signature>,
    functions: Vec<Function>,
    imports: Vec<(String, String)>,
    exports: BTreeMap<String, u32>,
    tables: Vec<tables::Table>,
    elements: Vec<Vec<u64>>,
    element_oob: bool,
    globals: Vec<Init>,
    resources: Vec<(String, String, Required)>,
    table_initializers: Vec<(u32, Init, Vec<u64>)>,
    // Preserve section indices. Active segments are consumed when linking.
    data: Vec<DataSegment>,
    start: Option<u32>,
    memories: Vec<memory::Decl>,
    indexed: Vec<memory::Access>,
}

impl Module {
    #[cfg(feature = "compiler")]
    pub fn compile(wasm: &[u8]) -> Result<Self, String> {
        compile::read(wasm, true, false)
    }
    /// Reference lowering for differential tests and measuring optimizations.
    #[cfg(feature = "compiler")]
    pub fn unoptimized(wasm: &[u8]) -> Result<Self, String> {
        compile::read(wasm, false, false)
    }
    /// Parse the WebAssembly 1.0 binary grammar, including 32-bit memory
    /// operands. The default grammar accepts extensions such as memory64.
    #[cfg(feature = "compiler")]
    pub fn compile_v1(wasm: &[u8], optimize: bool) -> Result<Self, String> {
        compile::read(wasm, optimize, true)
    }
    pub fn instruction_count(&self) -> usize {
        self.0.code.len()
    }
    /// A start function runs during instantiation, never during compilation or loading.
    pub fn has_start(&self) -> bool {
        self.0.start.is_some()
    }

    /// Initialize a fresh instance and execute its start function, if present.
    pub fn instantiate(&self, limits: Limits) -> Result<Instance<'_>, Trap> {
        self.link(limits, vec![])
    }
    /// The functions that this program asks its host for, as module and
    /// name, in the order that [`Self::link`] takes them.
    pub fn imports(&self) -> impl Iterator<Item = (&str, &str)> {
        self.0
            .imports
            .iter()
            .map(|(module, name)| (module.as_str(), name.as_str()))
    }
}
