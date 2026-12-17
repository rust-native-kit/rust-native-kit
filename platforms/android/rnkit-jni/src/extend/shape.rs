//! The bytes of a class that extends a Java class with Rust.
//!
//! The class has one field, the constructors of the class above it and one
//! method for every method that Rust overrides. In Java it would read:
//!
//! ```java
//! public final class Name extends Above implements More {
//!     private final AtomicLong rnkit;
//!
//!     public Name(A a, AtomicLong rnkit) {
//!         this.rnkit = rnkit; // before `super`, which may already call a method below
//!         super(a);
//!     }
//!
//!     public R method(A a) {
//!         return (R) rnkit$method(rnkit.get(), this, a);
//!     }
//!
//!     private static native Object rnkit$method(long state, Object self, A a);
//! }
//! ```
//!
//! `rnkit` holds the address of the Rust value, and zero once the value is
//! dropped. A method that another class above declares with another result
//! type is written once more for that type, as a Java compiler does. `More`
//! are the interfaces that the class has besides the ones of `Above`.
//!
//! Names and descriptors are the bytes that JNI takes, in modified UTF-8.
use std::collections::{BTreeSet, HashMap};

/// A class to write.
#[derive(Debug, Clone, Copy)]
pub struct Shape<'a> {
    /// The internal name, such as `dev/rnkit/extend/View_1`.
    pub name: &'a [u8],
    /// The internal name of the class above, such as `android/view/View`.
    pub above: &'a [u8],
    /// The internal names of the interfaces that the class has itself, such
    /// as `android/widget/Checkable`, each once.
    pub interfaces: &'a [&'a [u8]],
    /// The descriptors of the constructors of the class above to pass on,
    /// such as `(Landroid/content/Context;)V`.
    pub constructors: &'a [&'a [u8]],
    pub methods: &'a [Override<'a>],
}

/// A method that Rust overrides.
#[derive(Debug, Clone, Copy)]
pub struct Override<'a> {
    pub name: &'a [u8],
    /// The descriptor of the method, and after it the descriptors with the
    /// same parameters and another result that classes above declare.
    pub descriptors: &'a [&'a [u8]],
}

/// The class of the field that holds the Rust value.
pub const PEER: &[u8] = b"Ljava/util/concurrent/atomic/AtomicLong;";
/// The name of the field that holds the Rust value.
pub const FIELD: &[u8] = b"rnkit";
const OBJECT: &[u8] = b"Ljava/lang/Object;";
const INIT: &[u8] = b"<init>";

/// The name of the native method behind an override.
pub fn native_name(name: &[u8]) -> Vec<u8> {
    [b"rnkit$", name].concat()
}

/// The descriptor of the native method behind an override: the address of the
/// Rust value, the object, and the parameters. A reference comes back as an
/// `Object`, which the method casts.
pub fn native_descriptor(descriptor: &[u8]) -> Vec<u8> {
    let (parameters, result) = split(descriptor);
    let mut out = b"(J".to_vec();
    out.extend_from_slice(OBJECT);
    for parameter in parameters {
        out.extend_from_slice(parameter);
    }
    out.push(b')');
    out.extend_from_slice(if reference(result) { OBJECT } else { result });
    out
}

/// The descriptor of the constructor that passes `descriptor` on: the same
/// parameters and the holder of the Rust value after them.
pub fn constructor_descriptor(descriptor: &[u8]) -> Vec<u8> {
    let (parameters, _) = split(descriptor);
    let mut out = vec![b'('];
    for parameter in parameters {
        out.extend_from_slice(parameter);
    }
    out.extend_from_slice(PEER);
    out.extend_from_slice(b")V");
    out
}

/// The parameter types and the result type of a method descriptor.
///
/// # Panics
/// When the bytes are not a method descriptor.
pub fn split(descriptor: &[u8]) -> (Vec<&[u8]>, &[u8]) {
    assert!(
        descriptor.first() == Some(&b'('),
        "not a method descriptor: {}",
        String::from_utf8_lossy(descriptor)
    );
    let mut at = 1;
    let mut parameters = Vec::new();
    while descriptor[at] != b')' {
        let start = at;
        while descriptor[at] == b'[' {
            at += 1;
        }
        if descriptor[at] == b'L' {
            while descriptor[at] != b';' {
                at += 1;
            }
        }
        at += 1;
        parameters.push(&descriptor[start..at]);
    }
    (parameters, &descriptor[at + 1..])
}

fn reference(kind: &[u8]) -> bool {
    matches!(kind.first(), Some(b'L' | b'['))
}

/// The registers, or the slots of the stack, that a value takes.
fn words(kind: &[u8]) -> usize {
    if kind == b"J" || kind == b"D" { 2 } else { 1 }
}

fn all_words(parameters: &[&[u8]]) -> usize {
    parameters.iter().map(|kind| words(kind)).sum()
}

fn class_type(name: &[u8]) -> Vec<u8> {
    [b"L", name, b";"].concat()
}

fn method_descriptor(parameters: &[&[u8]], result: &[u8]) -> Vec<u8> {
    let mut out = vec![b'('];
    for parameter in parameters {
        out.extend_from_slice(parameter);
    }
    out.push(b')');
    out.extend_from_slice(result);
    out
}

// ---------------------------------------------------------------------------
// Dalvik: what Android loads.
// ---------------------------------------------------------------------------

const PUBLIC: u32 = 0x1;
const PRIVATE: u32 = 0x2;
const STATIC: u32 = 0x8;
const FINAL: u32 = 0x10;
const SUPER: u32 = 0x20;
const BRIDGE: u32 = 0x40;
const NATIVE: u32 = 0x100;
const SYNTHETIC: u32 = 0x1000;
const CONSTRUCTOR: u32 = 0x10000;

/// The result type and the parameter types. The order of the fields is the
/// order of the prototypes in a dex file.
type Proto = (Vec<u8>, Vec<Vec<u8>>);
/// The class, the name and the prototype of a method, in the order of a dex file.
type MethodId = (Vec<u8>, Vec<u8>, Proto);

fn proto(parameters: &[&[u8]], result: &[u8]) -> Proto {
    (
        result.to_vec(),
        parameters.iter().map(|kind| kind.to_vec()).collect(),
    )
}

fn shorty(proto: &Proto) -> Vec<u8> {
    let letter = |kind: &Vec<u8>| if reference(kind) { b'L' } else { kind[0] };
    std::iter::once(&proto.0)
        .chain(&proto.1)
        .map(letter)
        .collect()
}

struct Code {
    registers: u16,
    ins: u16,
    outs: u16,
    units: Vec<u16>,
}

struct Defined {
    id: MethodId,
    flags: u32,
    code: Option<Code>,
}

fn uleb(out: &mut Vec<u8>, mut value: u32) {
    loop {
        let byte = (value & 0x7f) as u8;
        value >>= 7;
        if value == 0 {
            out.push(byte);
            return;
        }
        out.push(byte | 0x80);
    }
}

fn align(out: &mut Vec<u8>) {
    while !out.len().is_multiple_of(4) {
        out.push(0);
    }
}

fn u16_of(value: usize) -> u16 {
    u16::try_from(value).expect("a class with fewer than 65536 of everything")
}

fn position<T: Ord>(sorted: &[T], item: &T) -> usize {
    sorted.binary_search(item).expect("collected before")
}

fn adler32(bytes: &[u8]) -> u32 {
    let (mut a, mut b) = (1u32, 0u32);
    for chunk in bytes.chunks(5552) {
        for &byte in chunk {
            a += u32::from(byte);
            b += a;
        }
        a %= 65521;
        b %= 65521;
    }
    (b << 16) | a
}

fn sha1(bytes: &[u8]) -> [u8; 20] {
    let mut state: [u32; 5] = [
        0x6745_2301,
        0xefcd_ab89,
        0x98ba_dcfe,
        0x1032_5476,
        0xc3d2_e1f0,
    ];
    let mut message = bytes.to_vec();
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend_from_slice(&(bytes.len() as u64 * 8).to_be_bytes());
    for block in message.chunks(64) {
        let mut w = [0u32; 80];
        for (index, word) in block.chunks(4).enumerate() {
            w[index] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]);
        }
        for index in 16..80 {
            w[index] = (w[index - 3] ^ w[index - 8] ^ w[index - 14] ^ w[index - 16]).rotate_left(1);
        }
        let [mut a, mut b, mut c, mut d, mut e] = state;
        for (index, word) in w.iter().enumerate() {
            let (f, k) = match index {
                0..20 => ((b & c) | (!b & d), 0x5a82_7999),
                20..40 => (b ^ c ^ d, 0x6ed9_eba1),
                40..60 => ((b & c) | (b & d) | (c & d), 0x8f1b_bcdc),
                _ => (b ^ c ^ d, 0xca62_c1d6),
            };
            let next = a
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(*word);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = next;
        }
        for (slot, value) in state.iter_mut().zip([a, b, c, d, e]) {
            *slot = slot.wrapping_add(value);
        }
    }
    let mut out = [0; 20];
    for (index, word) in state.iter().enumerate() {
        out[index * 4..index * 4 + 4].copy_from_slice(&word.to_be_bytes());
    }
    out
}

/// The number of UTF-16 code units in modified UTF-8, which writes each of
/// them as one to three bytes.
fn code_units(text: &[u8]) -> u32 {
    text.iter().filter(|byte| **byte & 0xc0 != 0x80).count() as u32
}

/// The class as a dex file, which `dalvik.system.InMemoryDexClassLoader` loads.
///
/// # Panics
/// When a descriptor is malformed, or a method takes more than the Java VM allows.
pub fn dex(shape: &Shape<'_>) -> Vec<u8> {
    let this = class_type(shape.name);
    let above = class_type(shape.above);
    let field = (this.clone(), FIELD.to_vec(), PEER.to_vec());
    let get: MethodId = (PEER.to_vec(), b"get".to_vec(), proto(&[], b"J"));

    // What the class defines, with the code. An index into a table of the file
    // is known only when everything is collected, so the code is written as a
    // closure over the tables.
    type Write<'w> = Box<dyn Fn(&Tables) -> Code + 'w>;
    let mut defined: Vec<(MethodId, u32, Option<Write<'_>>)> = Vec::new();
    let mut used: Vec<MethodId> = vec![get.clone()];
    let mut casts: Vec<Vec<u8>> = Vec::new();

    for descriptor in shape.constructors {
        let (parameters, _) = split(descriptor);
        let count = all_words(&parameters);
        assert!(count <= 250, "a constructor with too many parameters");
        let passed: MethodId = (above.clone(), INIT.to_vec(), proto(&parameters, b"V"));
        let mut own = parameters.clone();
        own.push(PEER);
        let id: MethodId = (this.clone(), INIT.to_vec(), proto(&own, b"V"));
        used.push(passed.clone());
        let field = field.clone();
        let count = count as u16;
        defined.push((
            id,
            PUBLIC | CONSTRUCTOR,
            Some(Box::new(move |tables: &Tables| Code {
                // v0 is free, v1 is the object, then the parameters, then the holder.
                registers: 3 + count,
                ins: 2 + count,
                outs: 1 + count,
                units: vec![
                    0x0008,
                    2 + count, // move-object/from16 v0, holder
                    0x105b,
                    tables.field(&field), // iput-object v0, v1, rnkit
                    0x0076 | ((1 + count) << 8),
                    tables.method(&passed),
                    1,      // invoke-direct/range {v1 ..}, Above.<init>
                    0x000e, // return-void
                ],
            })),
        ));
    }

    for method in shape.methods {
        let first = method
            .descriptors
            .first()
            .expect("a method has a descriptor");
        let (parameters, _) = split(first);
        let count = all_words(&parameters);
        assert!(count <= 250, "a method with too many parameters");
        let count = count as u16;
        let native_descriptor = native_descriptor(first);
        let (native_parameters, native_result) = split(&native_descriptor);
        let native: MethodId = (
            this.clone(),
            native_name(method.name),
            proto(&native_parameters, native_result),
        );
        defined.push((native.clone(), PRIVATE | STATIC | NATIVE, None));
        for (index, descriptor) in method.descriptors.iter().enumerate() {
            let (same, result) = split(descriptor);
            assert!(
                same == parameters,
                "a bridge has the parameters of its method"
            );
            let id: MethodId = (
                this.clone(),
                method.name.to_vec(),
                proto(&parameters, result),
            );
            let cast = (reference(result) && result != OBJECT).then(|| result.to_vec());
            casts.extend(cast.clone());
            let (field, get, native) = (field.clone(), get.clone(), native.clone());
            let result = result.to_vec();
            let flags = if index == 0 {
                PUBLIC
            } else {
                PUBLIC | BRIDGE | SYNTHETIC
            };
            defined.push((
                id,
                flags,
                Some(Box::new(move |tables: &Tables| {
                    // v0 and v1 take the address, v2 is the object, then the parameters.
                    let mut units = vec![
                        0x2154,
                        tables.field(&field), // iget-object v1, v2, rnkit
                        0x106e,
                        tables.method(&get),
                        0x0001, // invoke-virtual {v1}, AtomicLong.get
                        0x000b, // move-result-wide v0
                        0x0077 | ((3 + count) << 8),
                        tables.method(&native),
                        0, // invoke-static/range {v0 ..}, rnkit$method
                    ];
                    match result.as_slice() {
                        b"V" => units.push(0x000e),                    // return-void
                        b"J" | b"D" => units.extend([0x000b, 0x0010]), // move-result-wide v0, return-wide v0
                        kind if reference(kind) => {
                            units.push(0x000c); // move-result-object v0
                            if let Some(cast) = &cast {
                                units.extend([0x001f, tables.kind(cast)]); // check-cast v0
                            }
                            units.push(0x0011); // return-object v0
                        }
                        _ => units.extend([0x000a, 0x000f]), // move-result v0, return v0
                    }
                    Code {
                        registers: 3 + count,
                        ins: 1 + count,
                        outs: 3 + count,
                        units,
                    }
                })),
            ));
        }
    }

    // Every string, type, prototype, field and method of the file, sorted as the format asks.
    let mut strings: BTreeSet<Vec<u8>> = BTreeSet::new();
    let mut kinds: BTreeSet<Vec<u8>> = BTreeSet::new();
    let mut protos: BTreeSet<Proto> = BTreeSet::new();
    let mut methods: BTreeSet<MethodId> = BTreeSet::new();
    let interfaces: Vec<Vec<u8>> = shape
        .interfaces
        .iter()
        .map(|name| class_type(name))
        .collect();
    kinds.extend([this.clone(), above.clone(), PEER.to_vec()]);
    kinds.extend(interfaces.iter().cloned());
    kinds.extend(casts);
    for id in defined.iter().map(|(id, ..)| id).chain(&used) {
        methods.insert(id.clone());
        protos.insert(id.2.clone());
        kinds.insert(id.0.clone());
        strings.insert(id.1.clone());
    }
    for proto in &protos {
        kinds.insert(proto.0.clone());
        kinds.extend(proto.1.iter().cloned());
        strings.insert(shorty(proto));
    }
    strings.insert(FIELD.to_vec());
    strings.extend(kinds.iter().cloned());
    let tables = Tables {
        strings: strings.into_iter().collect(),
        kinds: kinds.into_iter().collect(),
        protos: protos.into_iter().collect(),
        fields: vec![field.clone()],
        methods: methods.into_iter().collect(),
    };

    // The lists of types: the parameters of the prototypes and the interfaces.
    let lists: BTreeSet<&Vec<Vec<u8>>> = tables
        .protos
        .iter()
        .map(|proto| &proto.1)
        .chain([&interfaces])
        .filter(|list| !list.is_empty())
        .collect();
    let mut defined: Vec<Defined> = defined
        .into_iter()
        .map(|(id, flags, write)| Defined {
            id,
            flags,
            code: write.map(|write| write(&tables)),
        })
        .collect();
    defined.sort_by_key(|method| tables.method(&method.id));

    let ids = 0x70
        + tables.strings.len() * 4
        + tables.kinds.len() * 4
        + tables.protos.len() * 12
        + tables.fields.len() * 8
        + tables.methods.len() * 8
        + 32;
    // The data section, written with the offsets it will have in the file.
    let mut data: Vec<u8> = Vec::new();
    let mut map: Vec<(u16, u32, u32)> = Vec::new();
    let here = |data: &Vec<u8>| (ids + data.len()) as u32;

    let mut list_at: HashMap<&Vec<Vec<u8>>, u32> = HashMap::new();
    if !lists.is_empty() {
        map.push((0x1001, lists.len() as u32, here(&data)));
    }
    for list in &lists {
        align(&mut data);
        list_at.insert(*list, here(&data));
        data.extend_from_slice(&(list.len() as u32).to_le_bytes());
        for kind in *list {
            data.extend_from_slice(&tables.kind(kind).to_le_bytes());
        }
    }
    align(&mut data);

    let mut code_at: Vec<u32> = Vec::new();
    let with_code = defined
        .iter()
        .filter(|method| method.code.is_some())
        .count();
    if with_code != 0 {
        map.push((0x2001, with_code as u32, here(&data)));
    }
    for method in &defined {
        let Some(code) = &method.code else {
            code_at.push(0);
            continue;
        };
        align(&mut data);
        code_at.push(here(&data));
        for value in [code.registers, code.ins, code.outs, 0] {
            data.extend_from_slice(&value.to_le_bytes());
        }
        data.extend_from_slice(&0u32.to_le_bytes());
        data.extend_from_slice(&(code.units.len() as u32).to_le_bytes());
        for unit in &code.units {
            data.extend_from_slice(&unit.to_le_bytes());
        }
    }

    map.push((0x2002, tables.strings.len() as u32, here(&data)));
    let mut string_at: Vec<u32> = Vec::new();
    for text in &tables.strings {
        string_at.push(here(&data));
        uleb(&mut data, code_units(text));
        data.extend_from_slice(text);
        data.push(0);
    }

    let class_data = here(&data);
    map.push((0x2000, 1, class_data));
    // A constructor, a private method and a static method are direct in a dex file.
    let direct = |method: &&Defined| method.flags & (STATIC | PRIVATE | CONSTRUCTOR) != 0;
    let groups: [Vec<usize>; 2] = [
        (0..defined.len())
            .filter(|at| direct(&&defined[*at]))
            .collect(),
        (0..defined.len())
            .filter(|at| !direct(&&defined[*at]))
            .collect(),
    ];
    uleb(&mut data, 0);
    uleb(&mut data, 1);
    uleb(&mut data, groups[0].len() as u32);
    uleb(&mut data, groups[1].len() as u32);
    uleb(&mut data, 0);
    uleb(&mut data, PRIVATE | FINAL);
    for group in &groups {
        let mut last = 0;
        for &index in group {
            let method = &defined[index];
            let id = u32::from(tables.method(&method.id));
            uleb(&mut data, id - last);
            uleb(&mut data, method.flags);
            uleb(&mut data, code_at[index]);
            last = id;
        }
    }

    align(&mut data);
    let map_at = here(&data);
    map.push((0x1000, 1, map_at));

    let mut out: Vec<u8> = Vec::with_capacity(ids + data.len() + 256);
    out.extend_from_slice(b"dex\n035\0");
    out.extend_from_slice(&[0; 24]); // The checksum and the signature, written last.
    let mut sections: Vec<(u16, u32, u32)> = vec![(0x0000, 1, 0)];
    let mut at = 0x70u32;
    for (kind, count, size) in [
        (0x0001, tables.strings.len(), 4),
        (0x0002, tables.kinds.len(), 4),
        (0x0003, tables.protos.len(), 12),
        (0x0004, tables.fields.len(), 8),
        (0x0005, tables.methods.len(), 8),
        (0x0006, 1, 32),
    ] {
        sections.push((kind, count as u32, at));
        at += (count * size) as u32;
    }
    sections.extend(map);
    let file_size = ids + data.len() + 4 + sections.len() * 12;
    let word = |out: &mut Vec<u8>, value: u32| out.extend_from_slice(&value.to_le_bytes());
    word(&mut out, file_size as u32);
    word(&mut out, 0x70);
    word(&mut out, 0x1234_5678);
    word(&mut out, 0);
    word(&mut out, 0);
    word(&mut out, map_at);
    for &(_, count, offset) in &sections[1..7] {
        word(&mut out, count);
        word(&mut out, offset);
    }
    word(&mut out, (file_size - ids) as u32);
    word(&mut out, ids as u32);
    debug_assert_eq!(out.len(), 0x70);

    for offset in &string_at {
        word(&mut out, *offset);
    }
    for kind in &tables.kinds {
        word(&mut out, tables.string(kind));
    }
    for proto in &tables.protos {
        word(&mut out, tables.string(&shorty(proto)));
        word(&mut out, u32::from(tables.kind(&proto.0)));
        word(&mut out, list_at.get(&proto.1).copied().unwrap_or(0));
    }
    for (class, name, kind) in &tables.fields {
        out.extend_from_slice(&tables.kind(class).to_le_bytes());
        out.extend_from_slice(&tables.kind(kind).to_le_bytes());
        word(&mut out, tables.string(name));
    }
    for (class, name, proto) in &tables.methods {
        out.extend_from_slice(&tables.kind(class).to_le_bytes());
        out.extend_from_slice(&u16_of(position(&tables.protos, proto)).to_le_bytes());
        word(&mut out, tables.string(name));
    }
    word(&mut out, u32::from(tables.kind(&this)));
    word(&mut out, PUBLIC | FINAL);
    word(&mut out, u32::from(tables.kind(&above)));
    word(&mut out, list_at.get(&interfaces).copied().unwrap_or(0));
    word(&mut out, 0xffff_ffff);
    word(&mut out, 0);
    word(&mut out, class_data);
    word(&mut out, 0);
    debug_assert_eq!(out.len(), ids);

    out.extend_from_slice(&data);
    word(&mut out, sections.len() as u32);
    for (kind, count, offset) in sections {
        out.extend_from_slice(&kind.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        word(&mut out, count);
        word(&mut out, offset);
    }
    debug_assert_eq!(out.len(), file_size);

    let signature = sha1(&out[32..]);
    out[12..32].copy_from_slice(&signature);
    let checksum = adler32(&out[12..]);
    out[8..12].copy_from_slice(&checksum.to_le_bytes());
    out
}

/// The sorted tables of a dex file. The place of an item is its index.
struct Tables {
    strings: Vec<Vec<u8>>,
    kinds: Vec<Vec<u8>>,
    protos: Vec<Proto>,
    fields: Vec<(Vec<u8>, Vec<u8>, Vec<u8>)>,
    methods: Vec<MethodId>,
}

impl Tables {
    fn string(&self, text: &Vec<u8>) -> u32 {
        position(&self.strings, text) as u32
    }

    fn kind(&self, kind: &Vec<u8>) -> u16 {
        u16_of(position(&self.kinds, kind))
    }

    fn field(&self, field: &(Vec<u8>, Vec<u8>, Vec<u8>)) -> u16 {
        u16_of(position(&self.fields, field))
    }

    fn method(&self, method: &MethodId) -> u16 {
        u16_of(position(&self.methods, method))
    }
}

// ---------------------------------------------------------------------------
// The class file: what a Java VM of a desktop loads.
// ---------------------------------------------------------------------------

#[derive(Default)]
struct Constants {
    bytes: Vec<u8>,
    count: u16,
    seen: HashMap<Vec<u8>, u16>,
}

impl Constants {
    fn add(&mut self, entry: Vec<u8>) -> u16 {
        if let Some(index) = self.seen.get(&entry) {
            return *index;
        }
        self.count += 1;
        self.bytes.extend_from_slice(&entry);
        self.seen.insert(entry, self.count);
        self.count
    }

    fn text(&mut self, text: &[u8]) -> u16 {
        let mut entry = vec![1];
        entry.extend_from_slice(&u16_of(text.len()).to_be_bytes());
        entry.extend_from_slice(text);
        self.add(entry)
    }

    fn pair(&mut self, tag: u8, first: u16, second: u16) -> u16 {
        let mut entry = vec![tag];
        entry.extend_from_slice(&first.to_be_bytes());
        entry.extend_from_slice(&second.to_be_bytes());
        self.add(entry)
    }

    /// A class by its internal name, or an array type by its descriptor.
    fn class(&mut self, name: &[u8]) -> u16 {
        let name = self.text(name);
        let mut entry = vec![7];
        entry.extend_from_slice(&name.to_be_bytes());
        self.add(entry)
    }

    /// A field with the tag 9, a method with the tag 10.
    fn member(&mut self, tag: u8, class: &[u8], name: &[u8], descriptor: &[u8]) -> u16 {
        let class = self.class(class);
        let (name, descriptor) = (self.text(name), self.text(descriptor));
        let both = self.pair(12, name, descriptor);
        self.pair(tag, class, both)
    }
}

/// Pushes the parameters, which start at the local variable `at`.
fn load(code: &mut Vec<u8>, parameters: &[&[u8]], mut at: usize) {
    for kind in parameters {
        let op = match kind[0] {
            b'J' => 0x16,
            b'F' => 0x17,
            b'D' => 0x18,
            b'L' | b'[' => 0x19,
            _ => 0x15,
        };
        code.extend([op, u8::try_from(at).expect("fewer than 256 parameters")]);
        at += words(kind);
    }
}

fn method_info(
    out: &mut Vec<u8>,
    constants: &mut Constants,
    flags: u32,
    name: &[u8],
    descriptor: &[u8],
    code: Option<(u16, u16, Vec<u8>)>,
) {
    out.extend_from_slice(&(flags as u16).to_be_bytes());
    out.extend_from_slice(&constants.text(name).to_be_bytes());
    out.extend_from_slice(&constants.text(descriptor).to_be_bytes());
    let Some((stack, locals, code)) = code else {
        out.extend_from_slice(&0u16.to_be_bytes());
        return;
    };
    out.extend_from_slice(&1u16.to_be_bytes());
    out.extend_from_slice(&constants.text(b"Code").to_be_bytes());
    out.extend_from_slice(&(12 + code.len() as u32).to_be_bytes());
    out.extend_from_slice(&stack.to_be_bytes());
    out.extend_from_slice(&locals.to_be_bytes());
    out.extend_from_slice(&(code.len() as u32).to_be_bytes());
    out.extend_from_slice(&code);
    // No exception table and no attributes. Code without a branch needs no stack map.
    out.extend_from_slice(&[0; 4]);
}

/// The class as a class file of Java 8, which `DefineClass` of JNI loads.
///
/// # Panics
/// When a descriptor is malformed, or a method takes more than the Java VM allows.
pub fn class_file(shape: &Shape<'_>) -> Vec<u8> {
    let mut constants = Constants::default();
    let this = constants.class(shape.name);
    let above = constants.class(shape.above);
    let interfaces: Vec<u16> = shape
        .interfaces
        .iter()
        .map(|name| constants.class(name))
        .collect();
    let holder = &PEER[1..PEER.len() - 1];
    let field = constants.member(9, shape.name, FIELD, PEER);
    let get = constants.member(10, holder, b"get", b"()J");

    let mut methods: Vec<u8> = Vec::new();
    let mut count = 0u16;
    for descriptor in shape.constructors {
        let (parameters, _) = split(descriptor);
        let size = all_words(&parameters);
        assert!(size <= 250, "a constructor with too many parameters");
        let passed = constants.member(10, shape.above, INIT, descriptor);
        // The object, then the holder into its field, before the constructor above runs.
        let mut code = vec![0x2a, 0x19, (1 + size) as u8, 0xb5];
        code.extend_from_slice(&field.to_be_bytes());
        code.push(0x2a);
        load(&mut code, &parameters, 1);
        code.push(0xb7);
        code.extend_from_slice(&passed.to_be_bytes());
        code.push(0xb1);
        method_info(
            &mut methods,
            &mut constants,
            PUBLIC,
            INIT,
            &constructor_descriptor(descriptor),
            Some(((1 + size).max(2) as u16, (2 + size) as u16, code)),
        );
        count += 1;
    }
    for method in shape.methods {
        let first = method
            .descriptors
            .first()
            .expect("a method has a descriptor");
        let (parameters, _) = split(first);
        let size = all_words(&parameters);
        assert!(size <= 250, "a method with too many parameters");
        let native_name = native_name(method.name);
        let native_descriptor = native_descriptor(first);
        let native = constants.member(10, shape.name, &native_name, &native_descriptor);
        method_info(
            &mut methods,
            &mut constants,
            PRIVATE | STATIC | NATIVE,
            &native_name,
            &native_descriptor,
            None,
        );
        count += 1;
        for (index, descriptor) in method.descriptors.iter().enumerate() {
            let (same, result) = split(descriptor);
            assert!(
                same == parameters,
                "a bridge has the parameters of its method"
            );
            // The address out of the holder, the object, the parameters.
            let mut code = vec![0x2a, 0xb4];
            code.extend_from_slice(&field.to_be_bytes());
            code.push(0xb6);
            code.extend_from_slice(&get.to_be_bytes());
            code.push(0x2a);
            load(&mut code, &parameters, 1);
            code.push(0xb8);
            code.extend_from_slice(&native.to_be_bytes());
            if reference(result) && result != OBJECT {
                let class = if result[0] == b'L' {
                    &result[1..result.len() - 1]
                } else {
                    result
                };
                code.push(0xc0);
                code.extend_from_slice(&constants.class(class).to_be_bytes());
            }
            code.push(match result[0] {
                b'V' => 0xb1,
                b'J' => 0xad,
                b'F' => 0xae,
                b'D' => 0xaf,
                b'L' | b'[' => 0xb0,
                _ => 0xac,
            });
            let flags = if index == 0 {
                PUBLIC
            } else {
                PUBLIC | BRIDGE | SYNTHETIC
            };
            method_info(
                &mut methods,
                &mut constants,
                flags,
                method.name,
                &method_descriptor(&parameters, result),
                Some(((3 + size) as u16, (1 + size) as u16, code)),
            );
            count += 1;
        }
    }
    let field_name = constants.text(FIELD);
    let field_kind = constants.text(PEER);

    let mut out = vec![0xca, 0xfe, 0xba, 0xbe, 0, 0, 0, 52];
    out.extend_from_slice(&(constants.count + 1).to_be_bytes());
    out.extend_from_slice(&constants.bytes);
    out.extend_from_slice(&((PUBLIC | FINAL | SUPER) as u16).to_be_bytes());
    out.extend_from_slice(&this.to_be_bytes());
    out.extend_from_slice(&above.to_be_bytes());
    out.extend_from_slice(&u16_of(interfaces.len()).to_be_bytes());
    for interface in &interfaces {
        out.extend_from_slice(&interface.to_be_bytes());
    }
    out.extend_from_slice(&1u16.to_be_bytes());
    out.extend_from_slice(&((PRIVATE | FINAL) as u16).to_be_bytes());
    out.extend_from_slice(&field_name.to_be_bytes());
    out.extend_from_slice(&field_kind.to_be_bytes());
    out.extend_from_slice(&0u16.to_be_bytes());
    out.extend_from_slice(&count.to_be_bytes());
    out.extend_from_slice(&methods);
    out.extend_from_slice(&0u16.to_be_bytes());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHAPE: Shape<'static> = Shape {
        name: b"dev/rnkit/extend/Sample",
        above: b"java/util/AbstractList",
        interfaces: &[b"java/util/RandomAccess", b"java/lang/Runnable"],
        constructors: &[b"()V"],
        methods: &[
            Override {
                name: b"get",
                descriptors: &[b"(I)Ljava/lang/Object;"],
            },
            Override {
                name: b"size",
                descriptors: &[b"()I"],
            },
            Override {
                name: b"subList",
                descriptors: &[b"(II)Ljava/util/List;"],
            },
            Override {
                name: b"mix",
                descriptors: &[
                    b"(JLjava/lang/String;D[I)[Ljava/lang/String;",
                    b"(JLjava/lang/String;D[I)Ljava/lang/Object;",
                ],
            },
        ],
    };

    fn u32_at(bytes: &[u8], at: usize) -> u32 {
        u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap())
    }

    #[test]
    fn a_descriptor_is_split_into_its_types() {
        let (parameters, result) = split(b"(I[JLjava/lang/String;[[Ljava/lang/Object;D)V");
        assert_eq!(
            parameters,
            [
                &b"I"[..],
                b"[J",
                b"Ljava/lang/String;",
                b"[[Ljava/lang/Object;",
                b"D"
            ]
        );
        assert_eq!(result, b"V");
        assert_eq!(all_words(&parameters), 6);
        assert_eq!(
            native_descriptor(b"(IJ)Ljava/util/List;"),
            b"(JLjava/lang/Object;IJ)Ljava/lang/Object;"
        );
        assert_eq!(native_descriptor(b"()Z"), b"(JLjava/lang/Object;)Z");
        assert_eq!(
            constructor_descriptor(b"(I)V"),
            b"(ILjava/util/concurrent/atomic/AtomicLong;)V"
        );
    }

    #[test]
    fn the_checks_of_a_dex_file_are_the_known_ones() {
        assert_eq!(adler32(b"Wikipedia"), 0x11e6_0398);
        let hex: String = sha1(b"abc")
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        assert_eq!(hex, "a9993e364706816aba3e25717850c26c9cd0d89d");
        let long = vec![b'a'; 1000];
        let hex: String = sha1(&long)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        assert_eq!(hex, "291e9a6c66994949b57ba5e650361e98fc36b1ba");
    }

    #[test]
    fn a_dex_file_is_laid_out_as_its_header_says() {
        let bytes = dex(&SHAPE);
        assert_eq!(&bytes[..8], b"dex\n035\0");
        assert_eq!(u32_at(&bytes, 32) as usize, bytes.len());
        assert_eq!(u32_at(&bytes, 8), adler32(&bytes[12..]));
        assert_eq!(bytes[12..32], sha1(&bytes[32..]));
        assert_eq!(bytes.len() % 4, 0);
        // The data runs from the end of the tables to the end of the file.
        let (data_size, data_off) = (u32_at(&bytes, 104), u32_at(&bytes, 108));
        assert_eq!((data_off + data_size) as usize, bytes.len());
        // The strings are sorted and each offset points at its length.
        let (count, at) = (u32_at(&bytes, 56) as usize, u32_at(&bytes, 60) as usize);
        let mut strings: Vec<&[u8]> = Vec::new();
        for index in 0..count {
            let offset = u32_at(&bytes, at + index * 4) as usize;
            let length = bytes[offset] as usize;
            assert!(length < 0x80);
            let text = &bytes[offset + 1..offset + 1 + length];
            assert_eq!(bytes[offset + 1 + length], 0);
            strings.push(text);
        }
        assert!(strings.windows(2).all(|pair| pair[0] < pair[1]));
        for expected in [
            &b"rnkit"[..],
            b"rnkit$get",
            b"<init>",
            b"Ldev/rnkit/extend/Sample;",
            b"LJLDL",
        ] {
            assert!(
                strings.contains(&expected),
                "{}",
                String::from_utf8_lossy(expected)
            );
        }
        // The class lists its interfaces, in the order of the shape.
        let class = u32_at(&bytes, 100) as usize;
        let list = u32_at(&bytes, class + 12) as usize;
        assert_eq!(u32_at(&bytes, list), 2);
        let kinds = u32_at(&bytes, 68) as usize;
        let named = |at: usize| {
            let kind = u16::from_le_bytes([bytes[at], bytes[at + 1]]) as usize;
            strings[u32_at(&bytes, kinds + kind * 4) as usize]
        };
        assert_eq!(named(list + 4), b"Ljava/util/RandomAccess;");
        assert_eq!(named(list + 6), b"Ljava/lang/Runnable;");
        // The map ends the file and lists what the header lists.
        let map = u32_at(&bytes, 52) as usize;
        let entries = u32_at(&bytes, map) as usize;
        assert_eq!(map + 4 + entries * 12, bytes.len());
        let mut last = 0;
        for index in 0..entries {
            let offset = u32_at(&bytes, map + 4 + index * 12 + 8);
            assert!(index == 0 || offset > last);
            last = offset;
        }
        // The same class gives the same bytes.
        assert_eq!(bytes, dex(&SHAPE));
    }

    #[test]
    fn a_class_file_starts_as_one_and_names_its_parts() {
        let bytes = class_file(&SHAPE);
        assert_eq!(bytes[..8], [0xca, 0xfe, 0xba, 0xbe, 0, 0, 0, 52]);
        let find = |text: &[u8]| bytes.windows(text.len()).any(|window| window == text);
        for expected in [
            &b"dev/rnkit/extend/Sample"[..],
            b"java/util/AbstractList",
            b"java/util/RandomAccess",
            b"java/lang/Runnable",
            b"rnkit$subList",
            b"(JLjava/lang/Object;II)Ljava/lang/Object;",
            b"(Ljava/util/concurrent/atomic/AtomicLong;)V",
            b"[Ljava/lang/String;",
        ] {
            assert!(find(expected), "{}", String::from_utf8_lossy(expected));
        }
        assert_eq!(bytes, class_file(&SHAPE));
    }
}
