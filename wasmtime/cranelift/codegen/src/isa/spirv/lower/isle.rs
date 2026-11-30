//! ISLE integration glue code for spirv lowering.

use crate::isa::spirv::SpirvBackend;
use crate::isa::spirv::inst::{Def, MInstRaw, Use, UseVec};
use crate::isa::spirv::lower::isle::generated_code::{Context as _, MInst, SpvLabel};
use crate::isa::spirv::preamble::{SPIRV_BUFFER_0, SPIRV_I32, SPIRV_PTR_STORAGE_BUFFER_I32};
use crate::machinst::Reg;
use crate::machinst::{MachInst, isle::*};
use crate::machinst::{VCodeConstant, VCodeConstantData};
use crate::opts::{FloatCC, IntCC};
use crate::{
    ir::{
        BlockCall, ExternalName, Inst, InstructionData, MemFlagsData, Opcode, TrapCode, Value,
        ValueList, immediates::*, types::*,
    },
    machinst::{ArgPair, CallArgList, CallRetList, InstOutput},
};
use alloc::boxed::Box;
use alloc::vec::Vec;
use cranelift_entity::EntityRef;
use regalloc2::PReg;
use rspirv2::core::inst::{OpAccessChain, OpLoad, OpStore};
use rspirv2::core::inst_set::CoreInstSet;
use rspirv2::operand::{IdRef, IdResult};
use rspirv2::vec::InstVec;
use smallvec::SmallVec;

pub mod generated_code;

type VecArgPair = Vec<ArgPair>;

impl IsleContext<'_, '_, MInst, SpirvBackend> {
    #[inline]
    fn alloc_id_result(&mut self) -> IdResult {
        Def(self.alloc_ssa()).to_rspirv2()
    }
}

impl generated_code::Context for IsleContext<'_, '_, MInst, SpirvBackend> {
    isle_lower_prelude_methods!();

    #[inline]
    fn emit(&mut self, arg0: &MInst) -> Unit {
        self.lower_ctx.emit(arg0.clone());
    }

    #[inline]
    fn alloc_ssa(&mut self) -> Reg {
        alloc_ssa(self.lower_ctx)
    }

    fn use_vec_to_value_regs_vec(&mut self, arg0: UseVec) -> ValueRegsVec {
        arg0.iter().map(|u| ValueRegs::one(u.0)).collect()
    }

    fn value_regs_vec_to_use_vec(&mut self, arg0: &ValueRegsVec) -> UseVec {
        arg0.iter().map(|u| Use(u.only_reg().unwrap())).collect()
    }

    fn block_call_uses(&mut self, arg0: BlockCall) -> UseVec {
        arg0.args(&self.dfg().value_lists)
            .map(|arg| arg.as_value().expect("BlockCall with non-value arg"))
            .collect::<SmallVec<[_; 16]>>()
            .into_iter()
            // put_in_reg requires mutable access, so we can't hang on to `arg0.args()` Iterator and need to collect
            .map(|v| Use(self.put_in_reg(v)))
            .collect()
    }

    fn spv_label(&mut self, arg0: MachLabel) -> SpvLabel {
        SpvLabel::new(arg0.index())
    }

    fn spv_inline_asm(&mut self, sig: SigRef, _name: ExternalName, args: UseVec) -> UseVec {
        let sig = &self.lower_ctx.f.dfg.signatures[sig];

        let mut vec = InstVec::<CoreInstSet>::default();
        let gep = vec.push_inst(OpAccessChain {
            id_result_type: SPIRV_PTR_STORAGE_BUFFER_I32,
            id_result: self.alloc_id_result(),
            base: IdRef(SPIRV_BUFFER_0),
            indexes: SmallVec::from_iter([args[0].to_rspirv2()]),
        });
        let ret = match sig.params.len() {
            1 => {
                // load
                let value = vec.push_inst(OpLoad {
                    id_result_type: SPIRV_I32,
                    id_result: self.alloc_id_result(),
                    pointer: IdRef(gep),
                    memory_access: None,
                });
                UseVec::from_iter([Use::from(value)])
            }
            2 => {
                // store
                vec.push_inst(OpStore {
                    pointer: IdRef(gep),
                    object: args[1].to_rspirv2(),
                    memory_access: None,
                });
                UseVec::default()
            }
            _ => panic!(),
        };

        for inst in vec.iter() {
            self.emit(&MInst::Raw(inst))
        }
        ret
    }
}

fn alloc_ssa(lower: &mut Lower<MInst>) -> Reg {
    lower.alloc_tmp(I32).only_reg().unwrap().to_reg()
}

impl LowerBackend for SpirvBackend {
    type MInst = MInst;

    fn lower(&self, lower_ctx: &mut Lower<MInst>, inst: Inst) -> Option<InstOutput> {
        let mut isle_ctx = IsleContext {
            lower_ctx,
            backend: self,
        };
        generated_code::constructor_lower(&mut isle_ctx, inst)
    }

    fn lower_branch(
        &self,
        lower_ctx: &mut Lower<MInst>,
        branch: Inst,
        targets: &[MachLabel],
    ) -> Option<()> {
        let mut isle_ctx = IsleContext {
            lower_ctx,
            backend: self,
        };
        generated_code::constructor_lower_branch(&mut isle_ctx, branch, targets)
    }
}
