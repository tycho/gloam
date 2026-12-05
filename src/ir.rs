//! All IR types produced by the XML parser. These are "raw" — direct
//! representations of what the XML says, before feature-set resolution or
//! index assignment.

use indexmap::IndexMap;

// ---------------------------------------------------------------------------
// Version
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Version {
    pub major: u32,
    pub minor: u32,
}

impl Version {
    pub fn new(major: u32, minor: u32) -> Self {
        Self { major, minor }
    }
    /// Pack into a u16 for cheap comparisons: (major << 8) | minor.
    pub fn packed(&self) -> u16 {
        ((self.major as u16) << 8) | (self.minor as u16)
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Version {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.packed().cmp(&other.packed())
    }
}

impl std::fmt::Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}", self.major, self.minor)
    }
}

// ---------------------------------------------------------------------------
// Types
// ---------------------------------------------------------------------------

/// Category of a `<type>` element.  The Khronos XML uses a closed set of
/// category strings; a missing or unrecognized `category=` attribute maps to
/// `None` (plain typedef text), which is treated identically everywhere.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TypeCategory {
    Basetype,
    Bitmask,
    Define,
    Enum,
    Funcpointer,
    Group,
    Handle,
    Include,
    Struct,
    Union,
    None,
}

impl TypeCategory {
    pub fn from_attr(attr: Option<&str>) -> TypeCategory {
        match attr.unwrap_or("") {
            "basetype" => TypeCategory::Basetype,
            "bitmask" => TypeCategory::Bitmask,
            "define" => TypeCategory::Define,
            "enum" => TypeCategory::Enum,
            "funcpointer" => TypeCategory::Funcpointer,
            "group" => TypeCategory::Group,
            "handle" => TypeCategory::Handle,
            "include" => TypeCategory::Include,
            "struct" => TypeCategory::Struct,
            "union" => TypeCategory::Union,
            // Absent or unrecognized: plain typedef text.  Unrecognized
            // strings previously just never matched any comparison, which is
            // exactly how `None` behaves.
            _ => TypeCategory::None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            TypeCategory::Basetype => "basetype",
            TypeCategory::Bitmask => "bitmask",
            TypeCategory::Define => "define",
            TypeCategory::Enum => "enum",
            TypeCategory::Funcpointer => "funcpointer",
            TypeCategory::Group => "group",
            TypeCategory::Handle => "handle",
            TypeCategory::Include => "include",
            TypeCategory::Struct => "struct",
            TypeCategory::Union => "union",
            TypeCategory::None => "",
        }
    }

    /// Vulkan categories that are auto-included for the matching API even
    /// when no `<require><type>` block lists them (VK_DEFINE_HANDLE, VkFlags,
    /// VkBool32, funcpointers, ...).
    pub fn is_vulkan_auto(self) -> bool {
        matches!(
            self,
            TypeCategory::Define
                | TypeCategory::Basetype
                | TypeCategory::Bitmask
                | TypeCategory::Funcpointer
                | TypeCategory::Enum
                | TypeCategory::Handle
        )
    }

    /// Categories whose raw_c bodies are scanned for type-ordering
    /// dependencies.  Other categories don't reference types in
    /// ordering-relevant ways, and scanning them can create false cycle edges.
    pub fn scans_for_deps(self) -> bool {
        matches!(
            self,
            TypeCategory::Struct | TypeCategory::Union | TypeCategory::Funcpointer
        )
    }
}

impl serde::Serialize for TypeCategory {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}

/// A single `<type>` element from the XML, before any deduplication.
/// Multiple variants of the same name (differing by `api=`) are kept as
/// separate entries; the resolver picks the right one later.
#[derive(Debug, Clone)]
pub struct RawType {
    pub name: String,
    pub api: Option<String>,
    pub category: TypeCategory,
    /// Name of another type this one depends on (from `requires=` attr).
    pub requires: Option<String>,
    /// If present, this type is an alias of another.
    pub alias: Option<String>,
    /// 32 or 64 for Vulkan bitmask types; None otherwise.
    pub bitwidth: Option<u32>,
    /// The fully-assembled C text (apientry substituted, name/type sub-elements
    /// inlined). Ready to emit verbatim into a C header.
    pub raw_c: String,
    /// Structured view of the body, kept alongside the C text.  `raw_c`
    /// remains the C backend's source of truth; non-C backends print from
    /// this.  `Opaque` marks bodies with no structured form (includes,
    /// `#define` aliases, platform forward declarations).
    pub payload: TypePayload,
    /// Platform protection macro (e.g. "VK_USE_PLATFORM_WIN32_KHR").
    pub protect: Option<String>,
}

/// Structured body of a `<type>` element.  Built at parse time from the same
/// XML walk (structs/funcpointers) or text shape (typedefs) that assembles
/// `raw_c`, so the two views cannot drift.
///
/// The C backend never reads this (raw_c is its source of truth); the Rust
/// backend's type printer consumes it.
#[derive(Debug, Clone, Default)]
pub enum TypePayload {
    /// No structured form.  The C backend emits `raw_c` verbatim; a non-C
    /// backend that needs this type must satisfy it another way (platform
    /// handle policy) or fail loudly.
    #[default]
    Opaque,
    /// struct/union members (which of the two is `RawType.category`).
    Members(Vec<RawMember>),
    /// Function-pointer typedef signature.
    Funcpointer(RawFnSig),
    /// One `typedef <decl> <name>;`, possibly split into preprocessor arms.
    /// A single arm with `condition: None` is unconditional; in a multi-arm
    /// set, `None` marks the `#else` arm.
    Typedef(Vec<TypedefArm>),
    /// Vulkan handle (`VK_DEFINE_HANDLE` / `VK_DEFINE_NON_DISPATCHABLE_HANDLE`).
    Handle { dispatchable: bool },
}

/// One struct/union member: the assembled C text (as embedded in `raw_c`,
/// without the trailing `;`) plus the typed declarator parsed from it.
#[derive(Debug, Clone)]
pub struct RawMember {
    /// The member's exact C declarator spelling.  Emission works from `ty`;
    /// this keeps the C text recoverable without re-parsing (test-verified
    /// to agree with `ty`).
    #[allow(dead_code)]
    pub raw_c: String,
    pub name: String,
    pub ty: crate::parse::ctype::TypeRef,
    /// The `values=` attribute (Vulkan `sType` member defaults), if present.
    /// The generated loader deliberately emits no sType defaults (it is a
    /// loader, not a bindings crate); carried so the structured view stays
    /// complete.
    #[allow(dead_code)]
    pub values: Option<String>,
}

/// A function-pointer typedef signature.  The calling convention is a C
/// emission concern (`raw_c` carries it); non-C backends supply their own.
#[derive(Debug, Clone)]
pub struct RawFnSig {
    pub ret: crate::parse::ctype::TypeRef,
    /// `(name, type)` pairs; empty for `(void)`.
    pub params: Vec<(String, crate::parse::ctype::TypeRef)>,
}

/// One arm of a (possibly preprocessor-conditional) typedef.  `ty.decl_name`
/// is the typedef'd name; the rest of the `TypeRef` is the target type.
#[derive(Debug, Clone)]
pub struct TypedefArm {
    /// Raw C preprocessor condition (`defined(__APPLE__)`), `None` for the
    /// unconditional/`#else` arm.
    pub condition: Option<String>,
    pub ty: crate::parse::ctype::TypeRef,
}

// ---------------------------------------------------------------------------
// Enums
// ---------------------------------------------------------------------------

/// A single enum value, either from a flat `<enums>` block or from an
/// `<enum extends=...>` inside an `<extension>`.
#[derive(Debug, Clone)]
pub struct RawEnum {
    pub name: String,
    /// Computed string value (decimal or 0x-hex). None for pure alias enums.
    pub value: Option<String>,
    /// This enum is an alias of another enum name.
    pub alias: Option<String>,
    pub comment: String,
    /// Defined inside a GL `<enums type="bitmask">` block.  Typed backends use
    /// this to give the constant the bitfield type (e.g. Rust `GLbitfield`);
    /// the C backend's untyped `#define`s ignore it.  Always false for Vulkan
    /// (whose bitmask blocks become typed groups, not flat enums).
    pub is_bitmask: bool,
}

/// A Vulkan typed enum group (the `<enums type="enum"|"bitmask">` element).
#[derive(Debug, Clone)]
pub struct RawEnumGroup {
    pub name: String,
    /// From `<enums type="bitmask">`: the group's values are combinable bit
    /// flags (`Vk*FlagBits`), not an exclusive enumeration.
    pub is_bitmask: bool,
    pub bitwidth: Option<u32>,
    pub values: Vec<RawEnum>,
}

// ---------------------------------------------------------------------------
// Commands
// ---------------------------------------------------------------------------

/// A single parsed command parameter.
#[derive(Debug, Clone)]
pub struct RawParam {
    pub name: String,
    /// Full C type text for the parameter (e.g. "const GLubyte *", "GLenum").
    pub type_raw: String,
    /// The base type name extracted from `<ptype>` or from the text,
    /// used for Vulkan command-scope inference.
    pub type_name: String,
}

/// A single parsed command.
#[derive(Debug, Clone)]
pub struct RawCommand {
    pub name: String,
    /// C return type text (e.g. "void", "const GLubyte *", "VkResult").
    pub return_type: String,
    pub params: Vec<RawParam>,
    /// If non-None, this command is an alias of the named command.
    pub alias: Option<String>,
}

/// Vulkan command scope, inferred from the first parameter type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandScope {
    /// Used exclusively for `vkGetInstanceProcAddr` (must use dlsym).
    Unknown,
    /// First param is absent or not a dispatchable handle.
    Global,
    /// First param is VkInstance or VkPhysicalDevice.
    Instance,
    /// First param is VkDevice, VkQueue, or VkCommandBuffer.
    Device,
}

impl CommandScope {
    pub fn c_name(self) -> &'static str {
        match self {
            Self::Unknown => "GloamCommandScopeUnknown",
            Self::Global => "GloamCommandScopeGlobal",
            Self::Instance => "GloamCommandScopeInstance",
            Self::Device => "GloamCommandScopeDevice",
        }
    }
}

// ---------------------------------------------------------------------------
// Features and extensions
// ---------------------------------------------------------------------------

/// The items required by one `<require>` block inside a feature or extension.
#[derive(Debug, Clone, Default)]
pub struct Require {
    /// API restriction on this block (None = applies to all).
    pub api: Option<String>,
    /// Profile restriction ("core", "compat"), None = all profiles.
    pub profile: Option<String>,
    pub types: Vec<String>,
    pub enums: Vec<String>,
    pub commands: Vec<String>,
}

/// The items removed by one `<remove>` block inside a feature.
#[derive(Debug, Clone, Default)]
pub struct Remove {
    pub profile: Option<String>,
    pub commands: Vec<String>,
    pub enums: Vec<String>,
}

/// A `<feature>` element (a versioned API level).
#[derive(Debug, Clone)]
pub struct RawFeature {
    /// e.g. "GL_VERSION_3_3", "VK_VERSION_1_0"
    pub name: String,
    /// Single API name (already split; a feature with api="gl,gles2" becomes two entries).
    pub api: String,
    pub version: Version,
    pub requires: Vec<Require>,
    pub removes: Vec<Remove>,
}

/// Vulkan extension scope, from the `type=` attribute on `<extension>`.
///
/// Instance extensions are advertised by `vkEnumerateInstanceExtensionProperties`
/// and enabled at instance creation; device extensions come from
/// `vkEnumerateDeviceExtensionProperties` and are enabled per-device.  The
/// generated loaders partition extension detection by this scope so that
/// enumerating one scope never disturbs flags owned by the other.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum VkExtensionScope {
    Instance,
    Device,
}

/// An `<extension>` element.
#[derive(Debug, Clone)]
pub struct RawExtension {
    /// e.g. "GL_ARB_sync"
    pub name: String,
    /// Which API names this extension supports.
    pub supported: Vec<String>,
    pub requires: Vec<Require>,
    /// Platform protection macros (may be multiple).
    pub protect: Vec<String>,
    /// Extensions this one depends on (from `requires=` or `depends=` attribute).
    /// All referenced extension names, regardless of AND/OR semantics in the
    /// original attribute — if a name appears at all, it's a prerequisite the
    /// loader should include.
    pub depends: Vec<String>,
    /// Vulkan only: instance vs device scope (`type=` attribute).  `None` for
    /// the GL-family specs, which have no such distinction.
    pub scope: Option<VkExtensionScope>,
}

// ---------------------------------------------------------------------------
// Top-level raw spec
// ---------------------------------------------------------------------------

/// Everything parsed from one specification's XML (primary + all supplementals),
/// before any feature-set resolution or indexing.
#[derive(Debug)]
pub struct RawSpec {
    /// The spec family this was parsed from.
    pub spec: crate::identity::Spec,

    /// Vulkan platform registry: platform name → protect macro.
    /// e.g. "xlib" → "VK_USE_PLATFORM_XLIB_KHR".
    /// Empty for non-Vulkan specs.
    /// Stored for completeness; the protect strings are propagated onto
    /// RawExtension.protect during parsing and not re-read from here.
    #[allow(dead_code)]
    pub platforms: IndexMap<String, String>,

    /// All type definitions, in topological dependency order.
    /// Multiple entries may share a name if they have different `api=` values.
    pub types: Vec<RawType>,

    /// Vulkan typed enum groups (from `<enums type="enum"|"bitmask">`).
    pub enum_groups: Vec<RawEnumGroup>,

    /// GL-style flat `#define` constants.
    /// Insertion order is preserved (for deterministic output).
    pub flat_enums: IndexMap<String, RawEnum>,

    /// All commands, keyed by name. For commands that exist in multiple API
    /// variants, only one representative is stored (api=None where applicable,
    /// else the most general variant). Alias fixup has already been applied.
    pub commands: IndexMap<String, RawCommand>,

    /// Feature version blocks, sorted by api then ascending version.
    pub features: Vec<RawFeature>,

    /// All extensions from the combined XML.
    pub extensions: Vec<RawExtension>,

    /// Extensions declared in the XML but dropped during parsing
    /// (`supported="disabled"`, known-broken GLX extensions), name → reason.
    /// Never selected; kept only so an explicit `--extensions` request that
    /// names one can be diagnosed instead of silently ignored.
    pub unavailable_extensions: IndexMap<String, String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_ordering() {
        assert!(Version::new(3, 3) > Version::new(3, 2));
        assert!(Version::new(4, 0) > Version::new(3, 9));
        assert!(Version::new(1, 1) > Version::new(1, 0));
        assert_eq!(Version::new(2, 0), Version::new(2, 0));
    }

    #[test]
    fn version_packed_encodes_correctly() {
        assert_eq!(Version::new(3, 3).packed(), 0x0303);
        assert_eq!(Version::new(1, 0).packed(), 0x0100);
        assert_eq!(Version::new(4, 6).packed(), 0x0406);
    }

    #[test]
    fn version_packed_ordering_matches_semantic_ordering() {
        // packed() ordering must agree with Ord so comparisons in generated
        // C are correct (the generated code compares packed versions directly).
        let pairs = [
            (Version::new(1, 0), Version::new(1, 1)),
            (Version::new(3, 2), Version::new(3, 3)),
            (Version::new(3, 9), Version::new(4, 0)),
        ];
        for (a, b) in &pairs {
            assert!(a.packed() < b.packed(), "{a} < {b}");
        }
    }

    #[test]
    fn version_display() {
        assert_eq!(Version::new(3, 3).to_string(), "3.3");
        assert_eq!(Version::new(1, 0).to_string(), "1.0");
    }
}
