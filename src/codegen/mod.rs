use std::collections::HashMap;
use llvm_sys::core::*;
use llvm_sys::prelude::*;
use crate::span::SourceFile;
use anyhow::{anyhow, Result};
use llvm_sys::LLVMRealPredicate;
use crate::analysis::BindingId;
use crate::analysis::ty::Ty;
use crate::analysis::typed_ast::{BinOpKind, Block, Expr, ExprKind, LitKind, Variable};

/// AnyValue is essentially a tagged union.
/// Type ids: 0: Void, 1: Number, 2: Text, 3: Bool
#[derive(Debug, Clone, Copy)]
pub struct AnyValue {
    pub type_id: LLVMValueRef,
    pub value: LLVMValueRef,
}
impl AnyValue {
    pub fn new(type_id: LLVMValueRef, value: LLVMValueRef) -> Self {
        Self { type_id, value }
    }
    pub fn new_void(context: &mut CodegenContext) -> Self {
        let void_id = unsafe {
            LLVMConstInt(LLVMInt64TypeInContext(context.context), 0, LLVMBool::from(false))
        };
        let value = unsafe {
            LLVMConstNull(context.get_type(Ty::Void))
        };
        Self { type_id: void_id, value }
    }
    pub fn new_number(context: &mut CodegenContext, value: f64) -> Self {
        let number_id = unsafe {
            LLVMConstInt(LLVMInt64TypeInContext(context.context), 1, LLVMBool::from(false))
        };
        let value = unsafe {
            LLVMConstBitCast(LLVMConstReal(context.get_type(Ty::Number), value), context.value_type)
        };
        Self { type_id: number_id, value }
    }
    pub fn new_text(context: &mut CodegenContext, value: &String) -> Self {
        let text_id = unsafe {
            LLVMConstInt(LLVMInt64TypeInContext(context.context), 2, LLVMBool::from(true))
        };
        let value = unsafe {
            let c_string = std::ffi::CString::new(value.as_str()).expect("Failed to create CString");
            let global_var = LLVMAddGlobal(context.module, LLVMPointerTypeInContext(context.context, 0), c".str".as_ptr());
            LLVMSetInitializer(global_var, LLVMConstStringInContext2(context.context, c_string.as_ptr(), value.len(), LLVMBool::from(false)));
            LLVMSetGlobalConstant(global_var, LLVMBool::from(true));
            global_var
        };
        Self { type_id: text_id, value }
    }
    pub fn new_bool(context: &mut CodegenContext, value: bool) -> Self {
        let bool_id = unsafe {
            LLVMConstInt(LLVMInt64TypeInContext(context.context), 3, LLVMBool::from(false))
        };
        let value = unsafe {
            LLVMConstInt(LLVMInt64TypeInContext(context.context), if value { 1 } else { 0 }, LLVMBool::from(false))
        };
        Self { type_id: bool_id, value }
    }
}

#[derive(Debug, Clone)]
pub struct CodegenContext {
    pub source_file: SourceFile,
    pub context: LLVMContextRef,
    pub builder: LLVMBuilderRef,
    pub module: LLVMModuleRef,
    pub type_id_type: LLVMTypeRef,
    pub value_type: LLVMTypeRef,
    pub named_values: HashMap<BindingId, (String, AnyValue)>,
    pub types: HashMap<Ty, LLVMTypeRef>,
}
impl CodegenContext {
    pub fn new(source_file: SourceFile) -> Self {
        let context = unsafe { LLVMContextCreate() };
        let builder = unsafe { LLVMCreateBuilderInContext(context) };
        let module = unsafe { LLVMModuleCreateWithNameInContext(c"rusk".as_ptr(), context) };
        let type_id_type = unsafe { LLVMInt64TypeInContext(context) };
        let value_type = unsafe { LLVMInt64TypeInContext(context) };
        Self {
            source_file,
            context,
            builder,
            module,
            type_id_type,
            value_type,
            named_values: HashMap::new(),
            types: HashMap::new(),
        }
    }
    pub fn get_type(&mut self, ty: Ty) -> LLVMTypeRef {
        if let Some(llvm_ty) = self.types.get(&ty) {
            *llvm_ty
        } else {
            let llvm_ty = match ty {
                Ty::Void => unsafe { LLVMVoidTypeInContext(self.context) },
                Ty::Number => unsafe { LLVMDoubleTypeInContext(self.context) },
                Ty::Text => unsafe { LLVMPointerTypeInContext(self.context, 0) },
                Ty::Bool => unsafe { LLVMInt8TypeInContext(self.context) },
                Ty::Any => unsafe {
                    let any = LLVMStructCreateNamed(self.context, c"Any".as_ptr());
                    LLVMStructSetBody(any, [LLVMInt8TypeInContext(self.context),
                        LLVMPointerTypeInContext(self.context, 0)].as_mut_ptr(),
                        2, LLVMBool::from(false));
                    any
                },
            };
            self.types.insert(ty, llvm_ty);
            llvm_ty
        }
    }
}
impl Drop for CodegenContext {
    fn drop(&mut self) {
        unsafe {
            LLVMDisposeBuilder(self.builder);
            LLVMDisposeModule(self.module);
            LLVMContextDispose(self.context);
        }
    }
}

// &CodegenContext reference is necessary to prevent double frees
pub fn start_codegen(context: &mut CodegenContext, exprs: Vec<Expr>) -> Result<LLVMValueRef> { unsafe {
    let void = LLVMVoidTypeInContext(context.context);
    let function_type = LLVMFunctionType(void, std::ptr::null_mut(), 0, LLVMBool::from(false));
    let main = LLVMAddFunction(context.module, c"main".as_ptr(), function_type);

    let bb = LLVMAppendBasicBlockInContext(context.context, main, c"entry".as_ptr());
    LLVMPositionBuilderAtEnd(context.builder, bb);

    for expr in exprs {
        match_expr(context, &expr)?;
    }

    LLVMPositionBuilderAtEnd(context.builder, bb);
    LLVMBuildRetVoid(context.builder);

    Ok(main)
} }
pub fn match_expr(context: &mut CodegenContext, expr: &Expr) -> Result<AnyValue> {
    match &expr.kind {
        ExprKind::BinOp(kind, lhs, rhs) => {
            bin_op(context, expr, kind, lhs, rhs)
        }
        ExprKind::Literal(lit) => {
            literal(context, expr, lit)
        }
        ExprKind::If(cond, then, else_expr) => {
            if_stmt(context, cond, then, else_expr.as_deref())
        }
        ExprKind::Set(variable, value) => {
            set_expr(context, expr, variable, value)
        }
        ExprKind::Variable(variable) => {
            emit_variable(context, expr, variable)
        }
        ExprKind::Group(inner) => {
            match_expr(context, inner)
        }
        _ => {
            Err(anyhow::anyhow!("Unimplemented expression"))
        }
    }
}

pub fn if_stmt(context: &mut CodegenContext, cond: &Expr, then: &Block, else_expr: Option<&Expr>) -> Result<AnyValue> { unsafe {
    let cond_val = match_expr(context, cond)?;

    let function = LLVMGetBasicBlockParent(LLVMGetInsertBlock(context.builder));
    let then_bb = LLVMAppendBasicBlockInContext(context.context, function, c"then".as_ptr());
    let else_bb = LLVMCreateBasicBlockInContext(context.context, c"else".as_ptr());
    let merge_bb = LLVMCreateBasicBlockInContext(context.context, c"ifcont".as_ptr());

    LLVMBuildCondBr(context.builder, cond_val.value, then_bb, else_bb);

    LLVMPositionBuilderAtEnd(context.builder, then_bb);
    let then_val = emit_block(context, then)?;
    LLVMBuildBr(context.builder, merge_bb);
    let then_bb = LLVMGetInsertBlock(context.builder);

    LLVMAppendExistingBasicBlock(function, else_bb);
    LLVMPositionBuilderAtEnd(context.builder, else_bb);
    let else_val = if let Some(else_expr) = else_expr {
        match &else_expr.kind {
            ExprKind::Block(else_block) => {
                emit_block(context, else_block)?
            }
            ExprKind::If(cond, then, else_expr) => {
                if_stmt(context, &cond, &then, else_expr.as_deref())?
            }
            _ => {
                return Err(anyhow!("Found unexpected expression in else branch: {:?}", else_expr.kind));
            }
        }
    } else {
        AnyValue::new_void(context)
    };
    LLVMBuildBr(context.builder, merge_bb);
    let else_bb = LLVMGetInsertBlock(context.builder);

    LLVMAppendExistingBasicBlock(function, merge_bb);
    LLVMPositionBuilderAtEnd(context.builder, merge_bb);
    let type_phi_node = LLVMBuildPhi(context.builder, context.get_type(Ty::Void), c"iftmp.type".as_ptr());
    let value_phi_node = LLVMBuildPhi(context.builder, context.get_type(Ty::Void), c"iftmp.value".as_ptr());
    LLVMAddIncoming(type_phi_node, [then_val.type_id, else_val.type_id].as_mut_ptr(), [then_bb, else_bb].as_mut_ptr(), 2);
    LLVMAddIncoming(value_phi_node, [then_val.value, else_val.value].as_mut_ptr(), [then_bb, else_bb].as_mut_ptr(), 2);
    Ok(AnyValue { type_id: type_phi_node, value: value_phi_node })
} }

pub fn emit_block(context: &mut CodegenContext, block: &Block) -> Result<AnyValue> {
    for expr in &block.exprs {
        match_expr(context, &expr)?;
    }
    Ok(AnyValue::new_void(context))
}

pub fn set_expr(context: &mut CodegenContext, _expr: &Expr, variable: &Variable, value: &Expr) -> Result<AnyValue> { unsafe {
    let binding_id = variable.binding_id;
    let alloca = if let Some(alloca) = context.named_values.get(&binding_id).map(|(_, alloca)| alloca) {
        *alloca
    } else {
        AnyValue::new(
            LLVMBuildAlloca(context.builder, context.type_id_type, (variable.name.clone() + ".type").as_ptr() as *const i8),
            LLVMBuildAlloca(context.builder, context.value_type, (variable.name.clone() + ".value").as_ptr() as *const i8)
        )
    };
    let llvm_value = match_expr(context, value)?;
    LLVMBuildStore(context.builder, llvm_value.type_id, alloca.type_id);
    LLVMBuildStore(context.builder, llvm_value.value, alloca.value);
    // binding_id.unwrap() is safe here because the resolver is guaranteed to have worked
    context.named_values.insert(binding_id, (variable.name.clone(), alloca));
    Ok(llvm_value)
} }

pub fn emit_variable(context: &mut CodegenContext, _expr: &Expr, variable: &Variable) -> Result<AnyValue> { unsafe {
    let binding_id = variable.binding_id;
    if let Some((name, alloca)) = context.named_values.get(&binding_id) {
        let type_id = LLVMBuildLoad2(context.builder, context.type_id_type, alloca.value, (name.clone() + ".type").as_ptr() as *const i8);
        let value = LLVMBuildLoad2(context.builder, context.value_type, alloca.value, (name.clone() + ".value").as_ptr() as *const i8);
        Ok(AnyValue { type_id, value })
    } else {
        Err(anyhow::anyhow!("Undefined variable: {}", variable.name))
    }
} }
pub fn bin_op(context: &mut CodegenContext, _expr: &Expr, kind: &BinOpKind, lhs: &Expr, rhs: &Expr) -> Result<AnyValue> { unsafe {
    let lhs_val = match_expr(context, lhs)?;
    let rhs_val = match_expr(context, rhs)?;
    let result = match kind {
        BinOpKind::Add => LLVMBuildFAdd(context.builder, lhs_val.value, rhs_val.value, c"".as_ptr()),
        BinOpKind::Sub => LLVMBuildFSub(context.builder, lhs_val.value, rhs_val.value, c"".as_ptr()),
        BinOpKind::Mul => LLVMBuildFMul(context.builder, lhs_val.value, rhs_val.value, c"".as_ptr()),
        BinOpKind::Div => LLVMBuildFDiv(context.builder, lhs_val.value, rhs_val.value, c"".as_ptr()),
        BinOpKind::Gt => LLVMBuildFCmp(context.builder, LLVMRealPredicate::LLVMRealOGT, lhs_val.value, rhs_val.value, c"".as_ptr()),
        BinOpKind::Lt => LLVMBuildFCmp(context.builder, LLVMRealPredicate::LLVMRealOLT, lhs_val.value, rhs_val.value, c"".as_ptr()),
        BinOpKind::GtEq => LLVMBuildFCmp(context.builder, LLVMRealPredicate::LLVMRealOGE, lhs_val.value, rhs_val.value, c"".as_ptr()),
        BinOpKind::LtEq => LLVMBuildFCmp(context.builder, LLVMRealPredicate::LLVMRealOLE, lhs_val.value, rhs_val.value, c"".as_ptr()),
        BinOpKind::Eq => LLVMBuildFCmp(context.builder, LLVMRealPredicate::LLVMRealOEQ, lhs_val.value, rhs_val.value, c"".as_ptr()),
    };
    Ok(AnyValue { type_id: LLVMConstInt(LLVMInt64TypeInContext(context.context), 1, 0), value: result })
} }
pub fn literal(context: &mut CodegenContext, _expr: &Expr, lit_kind: &LitKind) -> Result<AnyValue> {
    match lit_kind {
        LitKind::Number(n) => {
            Ok(AnyValue::new_number(context, *n))
        }
        LitKind::Bool(value) => {
            Ok(AnyValue::new_bool(context, *value))
        }
        LitKind::Text(text ) => {
            Ok(AnyValue::new_text(context, text))
        }
    }
}