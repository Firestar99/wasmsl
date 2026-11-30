//! spirv instructions

use crate::MachLabel;
pub use crate::isa::spirv::inst::emit::EmitInfo;
pub use crate::isa::spirv::lower::isle::generated_code::{
    BoolDef, BoolUse, Def, MInst as Inst, Sign, SpvLabel, TypeInt, Use,
};
use crate::isa::ssa::{SsaAbi, SsaInst};
use crate::machinst::{
    ArgPair, CallType, Callee, MachTerminator, OperandVisitor, OperandVisitorImpl, RetPair,
    SmallInstVec,
};
use alloc::vec::Vec;
use cranelift_entity::EntityRef;
use regalloc2::{OperandConstraint, OperandKind, OperandPos};
use rspirv2::core::inst::{OpAccessChain, OpLoad, OpStore};
pub use rspirv2::core::inst_set::CoreInstSet as MInstRaw;
use rspirv2::operand::{IdRef, IdResult};

mod emit;
mod reg;
mod ty;

/// [`Callee`] for spirv
pub type SpirvCallee = Callee<SsaAbi<Inst>>;
/// A Vec of [`Use`]
pub type UseVec = Vec<Use>;

impl SsaInst for Inst {
    type F = super::spirv_settings::Flags;

    fn word_bits() -> u32 {
        64
    }

    fn gen_args(args: Vec<ArgPair>) -> Self {
        Inst::Args { args }
    }

    fn gen_rets(rets: Vec<RetPair>) -> Self {
        Inst::Rets { rets }
    }

    fn gen_return(_isa_flags: &Self::F) -> SmallInstVec<Self> {
        SmallInstVec::from_iter([Inst::Return])
    }

    fn gen_nop(_preferred_size: usize) -> Self {
        Inst::Nop
    }

    /// only used in wasmtime
    fn gen_nop_units() -> Vec<Vec<u8>> {
        Vec::new()
    }

    fn gen_block_start(block: MachLabel) -> Option<Self> {
        Some(Inst::Label(SpvLabel::new(block.index())))
    }

    fn get_operands(&mut self, collector: &mut impl OperandVisitor) {
        Inst::get_operands(self, collector)
    }

    fn is_term(&self) -> MachTerminator {
        match self {
            Inst::Return | Inst::Rets { .. } => MachTerminator::Ret,
            Inst::Jump { .. } => MachTerminator::Branch,
            _ => MachTerminator::None,
        }
    }

    fn is_trap(&self) -> bool {
        false
    }

    fn is_args(&self) -> bool {
        matches!(self, Inst::Args { .. })
    }

    fn call_type(&self) -> CallType {
        CallType::None
    }

    fn is_mem_access(&self) -> bool {
        false
    }

    fn is_safepoint(&self) -> bool {
        true
    }
}

/// [`OperandVisitor`] extensions for [`Def`] and [`Use`]
pub trait SsaOperantVisitorExt: OperandVisitor {
    /// register a definition
    fn ssa_def(&mut self, reg: &mut Def) {
        self.add_operand(
            &mut reg.0,
            OperandConstraint::Reg,
            OperandKind::Def,
            OperandPos::Late,
        );
    }

    /// register a use
    fn ssa_use(&mut self, reg: &mut Use) {
        self.add_operand(
            &mut reg.0,
            OperandConstraint::Reg,
            OperandKind::Use,
            OperandPos::Early,
        );
    }
    /// register a definition
    fn ssa_bool_def(&mut self, reg: &mut BoolDef) {
        self.add_operand(
            &mut reg.0,
            OperandConstraint::Reg,
            OperandKind::Def,
            OperandPos::Late,
        );
    }

    /// register a use
    fn ssa_bool_use(&mut self, reg: &mut BoolUse) {
        self.add_operand(
            &mut reg.0,
            OperandConstraint::Reg,
            OperandKind::Use,
            OperandPos::Early,
        );
    }

    /// register a definition
    fn rspirv2_def(&mut self, id: &mut IdResult) {
        let mut reg = Def::from(*id);
        self.ssa_def(&mut reg);
        *id = reg.to_rspirv2();
    }

    /// register a use
    fn rspirv2_use(&mut self, id: &mut IdRef) {
        let mut reg = Use::from(id.0);
        self.ssa_use(&mut reg);
        *id = reg.to_rspirv2();
    }
}

impl<T: OperandVisitor> SsaOperantVisitorExt for T {}

impl Inst {
    fn get_operands(&mut self, v: &mut impl OperandVisitor) {
        match self {
            Inst::Nop => {}
            // TODO this is nigh impossible to implement without refactoring rspirv2 into a visitor pattern
            Inst::Raw(inst) => {
                use rspirv2::core::inst_set::CoreInstSet::*;
                match inst {
                    AccessChain(OpAccessChain {
                        id_result,
                        // base,
                        indexes,
                        ..
                    }) => {
                        v.rspirv2_def(id_result);
                        // HACK: base is not an ssa-allocated value and should be kept as is
                        // v.rspirv2_use(base);
                        for i in indexes {
                            v.rspirv2_use(i);
                        }
                    }
                    Load(OpLoad {
                        id_result, pointer, ..
                    }) => {
                        v.rspirv2_def(id_result);
                        v.rspirv2_use(pointer);
                    }
                    Store(OpStore {
                        pointer, object, ..
                    }) => {
                        v.rspirv2_use(pointer);
                        v.rspirv2_use(object);
                    }
                    _ => panic!("unsupported inline asm instruction"),
                }
            }
            Inst::Imm { d, .. } => v.ssa_def(d),
            Inst::AluR { d, a, .. } => {
                v.ssa_def(d);
                v.ssa_use(a);
            }
            Inst::AluRR { d, a, b, .. } => {
                v.ssa_def(d);
                v.ssa_use(a);
                v.ssa_use(b);
            }
            Inst::Convert { d, a, .. } => {
                v.ssa_def(d);
                v.ssa_use(a);
            }
            Inst::AluCmp { d, a, b, .. } => {
                v.ssa_bool_def(d);
                v.ssa_use(a);
                v.ssa_use(b);
            }
            Inst::Select { d, c, a, b, .. } => {
                v.ssa_def(d);
                v.ssa_bool_use(c);
                v.ssa_use(a);
                v.ssa_use(b);
            }
            Inst::Return => {}
            Inst::Label(_) => {}
            Inst::Jump { args, .. } => {
                for arg in args {
                    v.ssa_use(arg);
                }
            }

            // since SSA IRs don't have physical register, these just forward their virtual ones
            Inst::Args { args } => {
                for arg in args {
                    v.reg_def(&mut arg.vreg)
                }
            }
            Inst::Rets { rets } => {
                for ret in rets {
                    v.reg_use(&mut ret.vreg)
                }
            }
        }
    }
}
