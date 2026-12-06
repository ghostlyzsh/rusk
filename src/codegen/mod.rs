use std::collections::HashMap;
use llvm_sys::core::*;
use llvm_sys::prelude::*;
use crate::parser::ast::{BinOpKind, Expr, ExprKind, LitKind, Variable};
use crate::span::SourceFile;
use anyhow::Result;
use crate::analysis::BindingId;
use crate::analysis::ty::Ty;

#[derive(Debug, Clone)]
pub struct CodegenContext {
    pub source_file: SourceFile,
    pub context: LLVMContextRef,
    pub builder: LLVMBuilderRef,
    pub module: LLVMModuleRef,
    pub named_values: HashMap<BindingId, (String, LLVMValueRef)>,
    pub types: HashMap<Ty, LLVMTypeRef>,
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
            types: HashMap::new(),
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
pub unsafe fn start_codegen(context: &mut CodegenContext, exprs: Vec<Expr>) -> Result<LLVMValueRef> { unsafe {
    let void = LLVMVoidTypeInContext(context.context);
    let function_type = LLVMFunctionType(void, std::ptr::null_mut(), 0, LLVMBool::from(false));
    let main = LLVMAddFunction(context.module, b"main\0".as_ptr() as *const i8, function_type);

    let bb = LLVMAppendBasicBlockInContext(context.context, main, b"entry\0".as_ptr() as *const i8);
    LLVMPositionBuilderAtEnd(context.builder, bb);

    for expr in exprs {
        match_expr(context, &expr)?;
    }

    LLVMPositionBuilderAtEnd(context.builder, bb);
    LLVMBuildRetVoid(context.builder);

    Ok(main)
} }
pub unsafe fn match_expr(context: &mut CodegenContext, expr: &Expr) -> Result<LLVMValueRef> {
    match &expr.kind {
        ExprKind::BinOp(kind, lhs, rhs) => unsafe {
            bin_op(context, expr, kind, lhs, rhs)
        }
        ExprKind::Literal(lit) => unsafe {
            literal(context, expr, lit)
        }
        ExprKind::Set(variable, value) => unsafe {
            set_expr(context, variable, value)
        }
        ExprKind::Variable(variable) => unsafe {
            emit_variable(context, variable)
        }
        _ => {
            Err(anyhow::anyhow!("Unimplemented expression"))
        }
    }
}

pub unsafe fn set_expr(context: &mut CodegenContext, variable: &Variable, value: &Expr) -> Result<LLVMValueRef> { unsafe {
    let any_type = context.types.entry(Ty::Any).or_insert(LLVMPointerTypeInContext(context.context, 0));
    let binding_id = variable.binding_id.expect("Name resolution failed to provide binding id.");
    let alloca = LLVMBuildAlloca(context.builder, *any_type, variable.name.as_ptr() as *const i8);
    let value = match_expr(context, value)?;
    LLVMBuildStore(context.builder, value, alloca);
    // binding_id.unwrap() is safe here because the resolver is guaranteed to have worked
    context.named_values.insert(binding_id, (variable.name.clone(), alloca));
    Ok(value)
} }

pub unsafe fn emit_variable(context: &mut CodegenContext, variable: &Variable) -> Result<LLVMValueRef> { unsafe {
    let binding_id = variable.binding_id.expect("Name resolution failed to provide binding id.");
    if let Some((name, alloca)) = context.named_values.get(&binding_id) {
        let any_type = context.types.entry(Ty::Any).or_insert(LLVMPointerTypeInContext(context.context, 0));
        let value = LLVMBuildLoad2(context.builder, *any_type, *alloca, name.as_ptr() as *const i8);
        Ok(value)
    } else {
        Err(anyhow::anyhow!("Undefined variable: {}", variable.name))
    }
} }
pub unsafe fn bin_op(context: &mut CodegenContext, expr: &Expr, kind: &BinOpKind, lhs: &Expr, rhs: &Expr) -> Result<LLVMValueRef> { unsafe {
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