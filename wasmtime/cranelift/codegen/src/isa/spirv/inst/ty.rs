use crate::isa::spirv::lower::isle::generated_code::TypeInt;
use crate::isa::spirv::preamble::{SPIRV_I8, SPIRV_I16, SPIRV_I32, SPIRV_I64};
use rspirv2::operand::IdResultType;

impl TypeInt {
    /// All [`TypeInt`] variants
    pub const ALL: &[Self] = &[Self::I8, Self::I16, Self::I32, Self::I64];

    /// How many bytes this [`TypeInt`] is.
    #[inline]
    pub fn to_bytes(&self) -> u32 {
        match self {
            Self::I8 => 1,
            Self::I16 => 2,
            Self::I32 => 4,
            Self::I64 => 8,
        }
    }

    /// How many bits this [`TypeInt`] is.
    #[inline]
    pub fn to_bits(&self) -> u32 {
        self.to_bytes() * 8
    }

    /// convert to `rspirv2`'s [`IdResultType`], assuming the module has the [`preamble`]
    #[inline]
    pub fn to_rspirv2(&self) -> IdResultType {
        match self {
            Self::I8 => SPIRV_I8,
            Self::I16 => SPIRV_I16,
            Self::I32 => SPIRV_I32,
            Self::I64 => SPIRV_I64,
        }
    }
}
