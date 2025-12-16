//==================================================================================================
use fxhash::FxHashMap;

// JsonValue - Zero-copy JSON value representation
//==================================================================================================
/// JSON value representation for parsing - uses references to avoid heap allocation
/// for Ai migration from JSON to EATS
#[derive(Debug, Clone, PartialEq)]
pub enum EnumValueJSon<'a> {
    /// JSON null
    Null,
    /// JSON boolean
    Bool(bool),
    /// JSON number (reference to source - zero-copy)
    Number(&'a str),
    /// JSON string (reference when no escapes, owned when escapes present)
    String(std::borrow::Cow<'a, str>),
    /// JSON array
    Array(Vec<EnumValueJSon<'a>>),
    /// JSON object (FxHashMap for fast O(1) field lookup)
    Object(FxHashMap<&'a str, EnumValueJSon<'a>>),
}

impl<'a> EnumValueJSon<'a> {
    /// Get value as bool
    #[inline]
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            EnumValueJSon::Bool(b) => Some(*b),
            _ => None,
        }
    }

    /// Get value as string reference
    #[inline]
    pub fn as_str(&self) -> Option<&str> {
        match self {
            EnumValueJSon::String(s) => Some(s.as_ref()),
            _ => None,
        }
    }

    /// Get value as number string reference
    #[inline]
    pub fn as_number_str(&self) -> Option<&str> {
        match self {
            EnumValueJSon::Number(s) => Some(s),
            _ => None,
        }
    }

    /// Get value as array reference
    #[inline]
    pub fn as_array(&self) -> Option<&Vec<EnumValueJSon<'a>>> {
        match self {
            EnumValueJSon::Array(arr) => Some(arr),
            _ => None,
        }
    }

    /// Get value as object reference
    #[inline]
    pub fn as_object(&self) -> Option<&FxHashMap<&'a str, EnumValueJSon<'a>>> {
        match self {
            EnumValueJSon::Object(obj) => Some(obj),
            _ => None,
        }
    }

    /// Check if value is null
    #[inline]
    pub fn is_null(&self) -> bool {
        matches!(self, EnumValueJSon::Null)
    }

    /// Get property from object by key - O(1) FxHashMap lookup
    #[inline]
    pub fn get(&self, key: &str) -> Option<&EnumValueJSon<'a>> {
        match self {
            EnumValueJSon::Object(obj) => obj.get(key),
            _ => None,
        }
    }
}
//==================================================================================================
