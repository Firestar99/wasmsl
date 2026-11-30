use crate::ir::UserStackMap;
use crate::isa::spirv::inst::{Def, Inst, Sign, SpirvCallee, TypeInt};
use crate::isa::spirv::lower::isle::generated_code::{AluOpR, AluOpRR};
use crate::isa::spirv::preamble::{SPIRV_BOOL, SPIRV_EXT_INST_GLSL, dis_context};
use crate::opts::IntCC;
use crate::{FrameLayout, MachBuffer, MachInstEmit, MachInstEmitState, VCodeInst, settings};
use alloc::string::String;
use core::fmt::Write;
use cranelift_control::ControlPlane;
use rspirv2::Word;
use rspirv2::binary::WordWriter;
use rspirv2::core::inst_set::CoreInstSet;
use rspirv2::inst::InstEncoding;
use rspirv2::operand::{IdRef, LiteralConst, LiteralInteger};
use smallvec::SmallVec;

/// spirv EmitInfo
pub struct EmitInfo {
    #[expect(dead_code, reason = "may want to be used in the future")]
    shared_flag: settings::Flags,
    #[expect(dead_code, reason = "may want to be used in the future")]
    isa_flags: super::super::spirv_settings::Flags,
}

impl EmitInfo {
    pub(crate) fn new(
        shared_flag: settings::Flags,
        isa_flags: super::super::spirv_settings::Flags,
    ) -> Self {
        Self {
            shared_flag,
            isa_flags,
        }
    }
}

/// State carried between emissions of a sequence of instructions.
#[derive(Default, Clone, Debug)]
pub struct EmitState {
    ctrl_plane: ControlPlane,
    frame_layout: FrameLayout,
}

impl MachInstEmitState<Inst> for EmitState {
    fn new(abi: &SpirvCallee, ctrl_plane: ControlPlane) -> Self {
        Self {
            ctrl_plane,
            frame_layout: abi.frame_layout().clone(),
        }
    }

    fn pre_safepoint(&mut self, _: Option<UserStackMap>) {}

    fn ctrl_plane_mut(&mut self) -> &mut ControlPlane {
        &mut self.ctrl_plane
    }

    fn take_ctrl_plane(self) -> ControlPlane {
        self.ctrl_plane
    }

    fn frame_layout(&self) -> &FrameLayout {
        &self.frame_layout
    }
}

impl MachInstEmit for Inst {
    type State = EmitState;
    type Info = EmitInfo;

    fn emit(&self, code: &mut MachBuffer<Self>, _info: &Self::Info, _state: &mut Self::State) {
        if let Some(inst) = self.to_rspirv2() {
            inst.encode(&mut MachWordWriter(code))
        }
    }

    fn pretty_print_inst(&self, _state: &mut Self::State) -> String {
        match self {
            Inst::Args { args } => {
                let mut f = String::from("Args { ");
                for (i, arg) in args.iter().enumerate() {
                    if i != 0 {
                        write!(f, ", ").unwrap();
                    }
                    write!(f, "{}", Def(arg.vreg.to_reg())).unwrap();
                }
                write!(f, " }}").unwrap();
                f
            }
            Inst::Rets { rets } => {
                let mut f = String::from("Rets { ");
                for (i, ret) in rets.iter().enumerate() {
                    if i != 0 {
                        write!(f, ", ").unwrap();
                    }
                    write!(f, "{}", Def(ret.vreg)).unwrap();
                }
                write!(f, " }}").unwrap();
                f
            }
            _ => self
                .to_rspirv2()
                .map_or_default(|inst| format!("{}", inst.dis(&dis_context()))),
        }
    }
}

impl Inst {
    /// convert this instruction to `rspirv2`'s [`CoreInstSet`]
    pub fn to_rspirv2(&self) -> Option<CoreInstSet> {
        use rspirv2::core::inst::*;
        Some(match self {
            Inst::Nop => OpNop {}.into(),
            Inst::Raw(raw) => raw.clone(),
            Inst::Imm { ty, d, imm } => OpConstant {
                id_result_type: ty.to_rspirv2(),
                id_result: d.to_rspirv2(),
                value: match ty {
                    TypeInt::I8 | TypeInt::I16 | TypeInt::I32 => LiteralConst::from(*imm as u32),
                    TypeInt::I64 => LiteralConst::from(*imm),
                },
            }
            .into(),
            Inst::AluR { ty, op, d, a } => {
                let id_result = d.to_rspirv2();
                let id_result_type = ty.to_rspirv2();
                let operand = a.to_rspirv2();
                match op {
                    AluOpR::IAbs => {
                        OpExtInst {
                            id_result_type,
                            id_result,
                            set: IdRef(SPIRV_EXT_INST_GLSL),
                            instruction: LiteralInteger::new(5), // SAbs
                            id_ref: SmallVec::from_iter([operand]),
                        }
                        .into()
                    }
                    AluOpR::INeg => OpSNegate {
                        id_result,
                        id_result_type,
                        operand,
                    }
                    .into(),
                    AluOpR::BNot => OpNot {
                        id_result,
                        id_result_type,
                        operand,
                    }
                    .into(),
                }
            }
            Inst::AluRR { ty, op, d, a, b } => {
                let id_result = d.to_rspirv2();
                let id_result_type = ty.to_rspirv2();
                let operand_1 = a.to_rspirv2();
                let operand_2 = b.to_rspirv2();
                match op {
                    AluOpRR::IAdd => OpIAdd {
                        id_result_type,
                        id_result,
                        operand_1,
                        operand_2,
                    }
                    .into(),
                    AluOpRR::ISub => OpISub {
                        id_result_type,
                        id_result,
                        operand_1,
                        operand_2,
                    }
                    .into(),
                    AluOpRR::IMul => OpIMul {
                        id_result_type,
                        id_result,
                        operand_1,
                        operand_2,
                    }
                    .into(),
                    AluOpRR::UMulExt => OpUMulExtended {
                        id_result_type,
                        id_result,
                        operand_1,
                        operand_2,
                    }
                    .into(),
                    AluOpRR::SMulExt => OpSMulExtended {
                        id_result_type,
                        id_result,
                        operand_1,
                        operand_2,
                    }
                    .into(),
                    AluOpRR::UDiv => OpUDiv {
                        id_result_type,
                        id_result,
                        operand_1,
                        operand_2,
                    }
                    .into(),
                    AluOpRR::SDiv => OpSDiv {
                        id_result_type,
                        id_result,
                        operand_1,
                        operand_2,
                    }
                    .into(),
                    AluOpRR::UMod => OpUMod {
                        id_result_type,
                        id_result,
                        operand_1,
                        operand_2,
                    }
                    .into(),
                    AluOpRR::SMod => OpSMod {
                        id_result_type,
                        id_result,
                        operand_1,
                        operand_2,
                    }
                    .into(),
                    AluOpRR::SRem => OpSRem {
                        id_result_type,
                        id_result,
                        operand_1,
                        operand_2,
                    }
                    .into(),
                    AluOpRR::BAnd => OpBitwiseAnd {
                        id_result_type,
                        id_result,
                        operand_1,
                        operand_2,
                    }
                    .into(),
                    AluOpRR::BOr => OpBitwiseOr {
                        id_result_type,
                        id_result,
                        operand_1,
                        operand_2,
                    }
                    .into(),
                    AluOpRR::BXor => OpBitwiseXor {
                        id_result_type,
                        id_result,
                        operand_1,
                        operand_2,
                    }
                    .into(),
                    AluOpRR::UShr => OpShiftRightLogical {
                        id_result_type,
                        id_result,
                        base: operand_1,
                        shift: operand_2,
                    }
                    .into(),
                    AluOpRR::SShr => OpShiftRightArithmetic {
                        id_result_type,
                        id_result,
                        base: operand_1,
                        shift: operand_2,
                    }
                    .into(),
                    AluOpRR::IShl => OpShiftLeftLogical {
                        id_result_type,
                        id_result,
                        base: operand_1,
                        shift: operand_2,
                    }
                    .into(),
                }
            }
            Inst::Convert {
                from: _,
                to,
                sign,
                d,
                a,
            } => {
                let id_result = d.to_rspirv2();
                let id_result_type = to.to_rspirv2();
                let a = a.to_rspirv2();
                match sign {
                    Sign::U => OpUConvert {
                        id_result_type,
                        id_result,
                        unsigned_value: a,
                    }
                    .into(),
                    Sign::S => OpSConvert {
                        id_result_type,
                        id_result,
                        signed_value: a,
                    }
                    .into(),
                }
            }
            Inst::AluCmp { ty: _, op, d, a, b } => {
                let id_result_type = SPIRV_BOOL;
                let id_result = d.to_rspirv2();
                let operand_1 = a.to_rspirv2();
                let operand_2 = b.to_rspirv2();
                match op {
                    IntCC::Equal => OpIEqual {
                        id_result_type,
                        id_result,
                        operand_1,
                        operand_2,
                    }
                    .into(),
                    IntCC::NotEqual => OpINotEqual {
                        id_result_type,
                        id_result,
                        operand_1,
                        operand_2,
                    }
                    .into(),
                    IntCC::SignedLessThan => OpSLessThan {
                        id_result_type,
                        id_result,
                        operand_1,
                        operand_2,
                    }
                    .into(),
                    IntCC::SignedGreaterThanOrEqual => OpSLessThanEqual {
                        id_result_type,
                        id_result,
                        operand_1,
                        operand_2,
                    }
                    .into(),
                    IntCC::SignedGreaterThan => OpSGreaterThan {
                        id_result_type,
                        id_result,
                        operand_1,
                        operand_2,
                    }
                    .into(),
                    IntCC::SignedLessThanOrEqual => OpSGreaterThanEqual {
                        id_result_type,
                        id_result,
                        operand_1,
                        operand_2,
                    }
                    .into(),
                    IntCC::UnsignedLessThan => OpULessThan {
                        id_result_type,
                        id_result,
                        operand_1,
                        operand_2,
                    }
                    .into(),
                    IntCC::UnsignedGreaterThanOrEqual => OpULessThanEqual {
                        id_result_type,
                        id_result,
                        operand_1,
                        operand_2,
                    }
                    .into(),
                    IntCC::UnsignedGreaterThan => OpUGreaterThan {
                        id_result_type,
                        id_result,
                        operand_1,
                        operand_2,
                    }
                    .into(),
                    IntCC::UnsignedLessThanOrEqual => OpUGreaterThanEqual {
                        id_result_type,
                        id_result,
                        operand_1,
                        operand_2,
                    }
                    .into(),
                }
            }
            Inst::Select { ty, d, c, a, b } => OpSelect {
                id_result_type: ty.to_rspirv2(),
                id_result: d.to_rspirv2(),
                condition: c.to_rspirv2(),
                object_1: a.to_rspirv2(),
                object_2: b.to_rspirv2(),
            }
            .into(),
            Inst::Return => OpReturn {}.into(),
            Inst::Label(label) => OpLabel {
                id_result: label.to_rspirv2(),
            }
            .into(),
            Inst::Jump { label, args } => {
                // TODO bbargs not yet supported, clif opt removes bbargs if value is always dominating
                assert!(args.is_empty(), "bbargs not yet supported");
                OpBranch {
                    target_label: IdRef(label.to_rspirv2()),
                }
                .into()
            }
            Inst::Args { .. } | Inst::Rets { .. } => return None,
        })
    }
}

pub struct MachWordWriter<'a, T: VCodeInst>(pub &'a mut MachBuffer<T>);

impl<'a, T: VCodeInst> WordWriter for MachWordWriter<'a, T> {
    #[inline]
    fn write(&mut self, word: Word) {
        self.0.put4(word)
    }

    #[inline]
    fn write_iter(&mut self, iter: impl IntoIterator<Item = Word>) {
        self.0.extend(iter.into_iter().flat_map(u32::to_ne_bytes))
    }
}
