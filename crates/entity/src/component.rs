use crate::Entity;
use das_math::{DVec3, Quat, Vec3};

/// What a field holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Kind {
    F32,
    F64,
    U8,
    U16,
    U32,
    U64,
    I32,
    Bool,
    Vec3,
    DVec3,
    Quat,
    Entity,
    I16,
}

impl Kind {
    pub const ALL: [Self; 13] = [
        Self::F32,
        Self::F64,
        Self::U8,
        Self::U16,
        Self::U32,
        Self::U64,
        Self::I32,
        Self::Bool,
        Self::Vec3,
        Self::DVec3,
        Self::Quat,
        Self::Entity,
        Self::I16,
    ];

    pub const fn size(self) -> usize {
        match self {
            Self::U8 | Self::Bool => 1,
            Self::U16 | Self::I16 => 2,
            Self::F32 | Self::U32 | Self::I32 => 4,
            Self::F64 | Self::U64 | Self::Entity => 8,
            Self::Vec3 => 12,
            Self::Quat => 16,
            Self::DVec3 => 24,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::F32 => "f32",
            Self::F64 => "f64",
            Self::U8 => "u8",
            Self::U16 => "u16",
            Self::U32 => "u32",
            Self::U64 => "u64",
            Self::I16 => "i16",
            Self::I32 => "i32",
            Self::Bool => "bool",
            Self::Vec3 => "vec3",
            Self::DVec3 => "dvec3",
            Self::Quat => "quat",
            Self::Entity => "entity",
        }
    }
}

/// Types that a component field may have.
pub trait FieldKind {
    const KIND: Kind;
}

macro_rules! field_kinds {
    ($($rust:ty => $kind:ident,)*) => { $(impl FieldKind for $rust { const KIND: Kind = Kind::$kind; })* };
}
field_kinds! {
    f32 => F32, f64 => F64, u8 => U8, u16 => U16, u32 => U32, u64 => U64, i16 => I16,
    i32 => I32, bool => Bool,
    Vec3 => Vec3, DVec3 => DVec3, Quat => Quat, Entity => Entity,
}

#[derive(Clone, Copy, Debug)]
pub struct Field {
    pub name: &'static str,
    pub kind: Kind,
    pub offset: usize,
}

/// Who may be sent a component. Nobody, unless its author says so.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Audience {
    /// Stays on the server.
    Nobody,
    /// The player who owns the entity.
    Owner,
    /// Every player who could soon see or hear the entity.
    Nearby,
}

/// Describes a component to tools, saving and sync.
#[derive(Debug)]
pub struct Info {
    pub name: &'static str,
    pub size: usize,
    pub fields: &'static [Field],
    pub audience: Audience,
    /// The owner's browser guesses it, and the server corrects.
    pub predicted: bool,
    pub default: fn(&mut [u8]),
}

impl Info {
    pub fn field(&self, name: &str) -> Option<&'static Field> {
        self.fields.iter().find(|field| field.name == name)
    }

    /// Whether bytes from outside are a component of this kind. Not every byte is a bool, and pretending
    /// otherwise would be unsafe.
    pub fn check(&self, bytes: &[u8]) -> Result<(), String> {
        if bytes.len() != self.size {
            return Err(format!("{} is {} bytes, not {}", self.name, self.size, bytes.len()));
        }
        let bad = |field: &&Field| field.kind == Kind::Bool && bytes[field.offset] > 1;
        match self.fields.iter().find(bad) {
            Some(field) => Err(format!("{}.{} is neither true nor false", self.name, field.name)),
            None => Ok(()),
        }
    }
}

/// Plain data that can be attached to an entity. Write one with [`component!`](crate::component).
///
/// # Safety
/// The type must be `repr(C)`, have no gaps between fields, be aligned to 8 bytes or less, and match
/// its `INFO` exactly. The `component!` macro checks all of this.
pub unsafe trait Component: Copy + Default + Send + Sync + 'static {
    const INFO: &'static Info;
}

pub fn write_component<T: Component>(bytes: &mut [u8], value: T) {
    assert_eq!(bytes.len(), size_of::<T>());
    // Safety: the length matches, and a component is plain data with no gaps.
    unsafe { bytes.as_mut_ptr().cast::<T>().write_unaligned(value) }
}

pub(crate) fn bytes_of<T: Component>(value: &T) -> &[u8] {
    // Safety: a component is plain data with no gaps, so every byte of it has a value.
    unsafe { std::slice::from_raw_parts(std::ptr::from_ref(value).cast(), size_of::<T>()) }
}

/// `None` if the bytes are not a valid `T`, which can only happen with bytes from outside.
pub fn read_component<T: Component>(bytes: &[u8]) -> Option<T> {
    T::INFO.check(bytes).ok()?;
    // Safety: the length matches, a component is plain data with no gaps, and every bool is 0 or 1.
    Some(unsafe { bytes.as_ptr().cast::<T>().read_unaligned() })
}

const fn has_word(text: &str, word: &str) -> bool {
    let (text, word) = (text.as_bytes(), word.as_bytes());
    let mut start = 0;
    while start + word.len() <= text.len() {
        let mut i = 0;
        while i < word.len() && text[start + i] == word[i] {
            i += 1;
        }
        let begins = start == 0 || text[start - 1] == b' ';
        if i == word.len() && begins && text[start + i] == b' ' {
            return true;
        }
        start += 1;
    }
    false
}

/// Used by `component!`.
pub const fn audience_of(marks: &str) -> Audience {
    if has_word(marks, "nearby") {
        Audience::Nearby
    } else if has_word(marks, "owner") {
        Audience::Owner
    } else {
        assert!(marks.is_empty(), "say who is sent this component: nearby or owner");
        Audience::Nobody
    }
}

/// Used by `component!`.
pub const fn is_predicted(marks: &str) -> bool {
    has_word(marks, "predicted")
}

/// How many bytes a component lacks at its end, or `usize::MAX` if there is a gap between two fields. Gaps
/// hold garbage, which would make equal components look different. `fields` are sizes and alignments.
#[doc(hidden)]
pub const fn missing_bytes(fields: &[(usize, usize)], total: usize) -> usize {
    let (mut at, mut i) = (0_usize, 0);
    while i < fields.len() {
        let (size, align) = fields[i];
        if !at.is_multiple_of(align) {
            return usize::MAX;
        }
        at += size;
        i += 1;
    }
    total - at
}

/// Defines a component: a small group of fields, each with a starting value.
///
/// ```
/// das_entity::component! {
///     /// How hurt something is.
///     pub struct Health: nearby {
///         now: f32 = 100.0,
///         most: f32 = 100.0,
///     }
/// }
/// ```
///
/// After the name comes who is sent it: `nearby`, `owner`, or nothing, which keeps it on the server.
/// Add `predicted` when the owner's browser may guess it.
#[macro_export]
macro_rules! component {
    ($($(#[$note:meta])* pub struct $name:ident $(: $($mark:ident)+)? {
        $($(#[$field_note:meta])* $field:ident: $kind:ty = $default:expr),* $(,)?
    })+) => { $(
        $(#[$note])*
        #[derive(Clone, Copy, Debug, PartialEq)]
        #[repr(C)]
        pub struct $name { $($(#[$field_note])* pub $field: $kind,)* }

        impl Default for $name {
            fn default() -> Self {
                Self { $($field: $default,)* }
            }
        }

        const _: () = {
            let missing = $crate::missing_bytes(
                &[$((size_of::<$kind>(), align_of::<$kind>())),*],
                size_of::<$name>(),
            );
            macro_rules! add { ($what:literal) => {
                panic!(concat!(stringify!($name), " must fill its last ", $what))
            } }
            match missing {
                0 => {}
                1 => add!("byte. Add as the last field: spare: u8 = 0"),
                2 => add!("2 bytes. Add as the last field: spare: u16 = 0"),
                3 => add!("3 bytes. Add as the last fields: spare_a: u8 = 0, spare_b: u16 = 0"),
                4 => add!("4 bytes. Add as the last field: spare: u32 = 0"),
                5 => add!("5 bytes. Add as the last fields: spare_a: u8 = 0, spare_b: u32 = 0"),
                6 => add!("6 bytes. Add as the last fields: spare_a: u16 = 0, spare_b: u32 = 0"),
                7 => add!("7 bytes. Add as the last fields: spare_a: u8 = 0, spare_b: u16 = 0, spare_c: u32 = 0"),
                _ => panic!(concat!(stringify!($name), " has a gap between two fields. List them in this order: DVec3, Entity, u64 and f64, then Vec3, Quat, f32, u32 and i32, then u16 and i16, then u8 and bool")),
            }
        };

        // Safety: `repr(C)`, and the check above proves there are no gaps.
        unsafe impl $crate::Component for $name {
            const INFO: &'static $crate::Info = &$crate::Info {
                name: stringify!($name),
                size: size_of::<$name>(),
                fields: &[$($crate::Field {
                    name: stringify!($field),
                    kind: <$kind as $crate::FieldKind>::KIND,
                    offset: std::mem::offset_of!($name, $field),
                },)*],
                audience: $crate::audience_of(concat!($($(stringify!($mark), " ",)+)?)),
                predicted: $crate::is_predicted(concat!($($(stringify!($mark), " ",)+)?)),
                default: |bytes| $crate::write_component(bytes, $name::default()),
            };
        }
    )+ };
}
