//! preamble for spirv types and other ids

use crate::isa::spirv::inst::TypeInt;
use alloc::string::String;
use rspirv2::core::inst::{OpExtInstImport, OpTypeBool, OpTypeInt, OpTypePointer, OpTypeVoid};
use rspirv2::core::inst_set::CoreInstSet;
use rspirv2::core::operands::StorageClass;
use rspirv2::dis::{DisContext, DisOptions};
use rspirv2::operand::{IdRef, IdResult, IdResultType, LiteralInteger, LiteralString};
use rspirv2::vec::InstVec;

// Note that IdResult `0` is reserved and must not be used.

/// The id of the [`OpTypeVoid`] declaration in the [`preamble`]
pub const SPIRV_VOID: IdResultType = IdResultType(IdResult(1));

/// The id of the [`OpTypeBool`] declaration in the [`preamble`]
pub const SPIRV_BOOL: IdResultType = IdResultType(IdResult(2));
/// The id of the `i8` declaration in the [`preamble`]
pub const SPIRV_I8: IdResultType = IdResultType(IdResult(3));
/// The id of the `i16` declaration in the [`preamble`]
pub const SPIRV_I16: IdResultType = IdResultType(IdResult(4));
/// The id of the `i32` declaration in the [`preamble`]
pub const SPIRV_I32: IdResultType = IdResultType(IdResult(5));
/// The id of the `i64` declaration in the [`preamble`]
pub const SPIRV_I64: IdResultType = IdResultType(IdResult(6));
/// The id of the `GLSL` extended instruction set
pub const SPIRV_EXT_INST_GLSL: IdResult = IdResult(7);
/// TODO DERP
pub const SPIRV_PTR_STORAGE_BUFFER_I32: IdResultType = IdResultType(IdResult(8));
/// TODO DERP
pub const SPIRV_BUFFER_0: IdResult = IdResult(9);

/// The global spirv preamble to define all the types
pub fn preamble() -> InstVec<CoreInstSet> {
    let mut vec = InstVec::new();
    push_decl_types(&mut vec);
    push_decl_ext_inst_set_imports(&mut vec);
    vec
}

/// push all type declaration
pub fn push_decl_types(vec: &mut InstVec<CoreInstSet>) {
    vec.push(OpTypeVoid {
        id_result: SPIRV_VOID.0,
    });
    vec.push(OpTypeBool {
        id_result: SPIRV_BOOL.0,
    });
    for i in TypeInt::ALL {
        vec.push(OpTypeInt {
            id_result: i.to_rspirv2().0,
            width: LiteralInteger::new(i.to_bits()),
            signedness: LiteralInteger::new(0),
        });
    }
    vec.push_inst(OpTypePointer {
        id_result: SPIRV_PTR_STORAGE_BUFFER_I32.0,
        storage_class: StorageClass::StorageBuffer,
        ty: IdRef(SPIRV_I32.0),
    });
}

/// push `ExtInstSet` imports
pub fn push_decl_ext_inst_set_imports(vec: &mut InstVec<CoreInstSet>) {
    vec.push(OpExtInstImport {
        id_result: SPIRV_EXT_INST_GLSL,
        name: LiteralString::new(String::from("GLSL.std.450")),
    });
}

/// The main DisContext for disasm
///
/// Could probably be cached in a OnceLock, but that's `std`.
pub fn dis_context() -> DisContext {
    let mut context = DisContext::no_context(DisOptions::simple());
    context.add_context(&preamble());
    context
}
