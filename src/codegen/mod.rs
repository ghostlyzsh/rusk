use std::collections::HashMap;
use llvm_sys::core::*;
use llvm_sys::prelude::*;
use crate::parser::ast::{BinOpKind, Expr, ExprKind, LitKind};
use crate::span::SourceFile;
use anyhow::Result;

#[derive(Debug, Clone)]
pub struct CodegenContext {
    pub source_file: SourceFile,
    pub context: LLVMContextRef,
    pub builder: LLVMBuilderRef,
    pub module: LLVMModuleRef,
    pub named_values: HashMap<String, LLVMValueRef>,
}
impl CodegenContext {
    pub fn new(source_file: SourceFile) -> Self {
        let context = unsafe { LLVMContextCreate() };
        let builder = unsafe { LLVMCreateBuilderInContext(context) };
        let module = unsafe { LLVMModuleCreateWithNameInContext(b"rusk\0".as_ptr() as *const i8, context) };
        Self {
            source_file,
            context,
            builder,
            module,
            named_values: HashMap::new(),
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
pub unsafe fn start_codegen(context: &CodegenContext, exprs: Vec<&Expr>) -> Result<LLVMValueRef> { unsafe {
    let void = LLVMVoidTypeInContext(context.context);
    let function_type = LLVMFunctionType(void, std::ptr::null_mut(), 0, LLVMBool::from(false));
    let main = LLVMAddFunction(context.module, b"main\0".as_ptr() as *const i8, function_type);

    let bb = LLVMAppendBasicBlockInContext(context.context, main, b"entry\0".as_ptr() as *const i8);
    LLVMPositionBuilderAtEnd(context.builder, bb);

    for expr in exprs {
        match_expr(context, expr)?;
    }

    LLVMPositionBuilderAtEnd(context.builder, bb);
    LLVMBuildRetVoid(context.builder);

    Ok(main)
} }
pub unsafe fn match_expr(context: &CodegenContext, expr: &Expr) -> Result<LLVMValueRef> {
    match &expr.kind {
        ExprKind::BinOp(kind, lhs, rhs) => unsafe {
            bin_op(context, expr, kind, lhs, rhs)
        }
        ExprKind::Literal(lit) => unsafe {
            literal(context, expr, lit)
        }
        _ => {
            Err(anyhow::anyhow!("Unimplemented expression"))
        }
    }
}

pub unsafe fn bin_op(context: &CodegenContext, expr: &Expr, kind: &BinOpKind, lhs: &Expr, rhs: &Expr) -> Result<LLVMValueRef> { unsafe {
    let lhs_val = match_expr(context, lhs)?;
    let rhs_val = match_expr(context, rhs)?;
    let result = match kind {
        BinOpKind::Add => LLVMBuildFAdd(context.builder, lhs_val, rhs_val, b"addtmp\0".as_ptr() as *const i8),
        BinOpKind::Sub => LLVMBuildFSub(context.builder, lhs_val, rhs_val, b"subtmp\0".as_ptr() as *const i8),
        BinOpKind::Mul => LLVMBuildFMul(context.builder, lhs_val, rhs_val, b"multmp\0".as_ptr() as *const i8),
        BinOpKind::Div => LLVMBuildFDiv(context.builder, lhs_val, rhs_val, b"divtmp\0".as_ptr() as *const i8),
    };
    Ok(result)
} }
pub unsafe fn literal(context: &CodegenContext, expr: &Expr, lit_kind: &LitKind) -> Result<LLVMValueRef> { unsafe {
    match lit_kind {
        LitKind::Number(n) => {
            Ok(LLVMConstReal(LLVMDoubleTypeInContext(context.context), *n))
        }
        _ => {
            Err(anyhow::anyhow!("Unimplemented literal"))
        }
    }
} }