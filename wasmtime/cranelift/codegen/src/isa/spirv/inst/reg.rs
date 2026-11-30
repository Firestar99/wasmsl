use crate::Reg;
use crate::isa::spirv::inst::{BoolDef, BoolUse, Def, SpvLabel, Use};
use crate::isa::ssa::SSA_REG_CLASS;
use core::fmt::{Display, Formatter};
use regalloc2::VReg;
use rspirv2::operand::{IdRef, IdResult};

macro_rules! decl_reg_kind {
    ($name:ident: Def) => {
        decl_reg_kind!($name);
        impl $name {
            /// convert to `rspirv2`'s [`IdResult`]
            #[inline]
            pub fn to_rspirv2(&self) -> IdResult {
                IdResult(self.index())
            }
        }
    };
    ($name:ident: Use) => {
        decl_reg_kind!($name);
        impl $name {
            /// convert to `rspirv2`'s [`IdResult`]
            #[inline]
            pub fn to_rspirv2(&self) -> IdRef {
                IdRef(IdResult(self.index()))
            }
        }
    };
    ($name:ident) => {
        impl $name {
            /// create a new Reg of some index
            #[inline]
            pub fn new(index: usize) -> Self {
                Self(Reg::from_virtual_reg(VReg::new(index, SSA_REG_CLASS)))
            }

            /// virtual register index of this Reg
            #[inline]
            pub fn index(&self) -> u32 {
                self.0.to_virtual_reg().unwrap().index() as u32
            }
        }

        impl From<IdResult> for $name {
            fn from(value: IdResult) -> Self {
                Self::new(value.0 as usize)
            }
        }

        impl Display for $name {
            fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
                write!(f, "%{}", self.index())
            }
        }
    };
}

decl_reg_kind!(Def: Def);
decl_reg_kind!(Use: Use);
decl_reg_kind!(BoolDef: Def);
decl_reg_kind!(BoolUse: Use);

/// The bit indicating this is a SpvLabel Register for `OpLabel`s.
///
/// * Must be below `REG_SPILLSLOT_BIT >> 2` or [`Reg::from_virtual_reg`] will panic.
/// * ResultId are bounded to `3FFFFF` ids.
pub const SPIRV_REG_LABEL_BIT: u32 = 0x10_0000;

impl SpvLabel {
    /// create a new SpvLabel of some index
    #[inline]
    pub fn new(index: usize) -> Self {
        Self(Reg::from_virtual_reg(VReg::new(
            index | SPIRV_REG_LABEL_BIT as usize,
            SSA_REG_CLASS,
        )))
    }

    /// virtual register index of this SpvLabel
    #[inline]
    pub fn id_result_index(&self) -> u32 {
        self.0.to_virtual_reg().unwrap().index() as u32
    }

    /// virtual register index of this SpvLabel
    #[inline]
    pub fn index(&self) -> u32 {
        self.id_result_index() & !SPIRV_REG_LABEL_BIT
    }

    /// convert to `rspirv2`'s [`IdResult`]
    #[inline]
    pub fn to_rspirv2(&self) -> IdResult {
        IdResult(self.id_result_index())
    }
}
