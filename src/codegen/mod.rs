use std::collections::HashMap;
use llvm_sys::core::*;
use llvm_sys::prelude::*;
use crate::span::SourceFile;
use anyhow::{anyhow, Result};
use llvm_sys::LLVMRealPredicate;
use crate::analysis::BindingId;
use crate::analysis::ty::Ty;
use crate::analysis::typed_ast::{BinOpKind, Block, Expr, ExprKind, LitKind, Variable};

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
        let module = unsafe { LLVMModuleCreateWithNameInContext(c"rusk".as_ptr(), context) };
        Self {
            source_file,
            context,
            builder,
            module,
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
                Ty::Any => unsafe { LLVMPointerTypeInContext(self.context, 0) },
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
pub fn match_expr(context: &mut CodegenContext, expr: &Expr) -> Result<LLVMValueRef> {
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

pub fn if_stmt(context: &mut CodegenContext, cond: &Expr, then: &Block, else_expr: Option<&Expr>) -> Result<LLVMValueRef> { unsafe {
    let cond_val = match_expr(context, cond)?;

    let function = LLVMGetBasicBlockParent(LLVMGetInsertBlock(context.builder));
    let then_bb = LLVMAppendBasicBlockInContext(context.context, function, c"then".as_ptr());
    let else_bb = LLVMCreateBasicBlockInContext(context.context, c"else".as_ptr());
    let merge_bb = LLVMCreateBasicBlockInContext(context.context, c"ifcont".as_ptr());

    LLVMBuildCondBr(context.builder, cond_val, then_bb, else_bb);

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
        LLVMConstNull(context.get_type(Ty::Void))
    };
    LLVMBuildBr(context.builder, merge_bb);
    let else_bb = LLVMGetInsertBlock(context.builder);

    LLVMAppendExistingBasicBlock(function, merge_bb);
    LLVMPositionBuilderAtEnd(context.builder, merge_bb);
    let phi_node = LLVMBuildPhi(context.builder, context.get_type(Ty::Void), c"iftmp".as_ptr());
    LLVMAddIncoming(phi_node, [then_val, else_val].as_mut_ptr(), [then_bb, else_bb].as_mut_ptr(), 2);
    Ok(phi_node)
} }

pub fn emit_block(context: &mut CodegenContext, block: &Block) -> Result<LLVMValueRef> { unsafe {
    for expr in &block.exprs {
        match_expr(context, &expr)?;
    }
    Ok(LLVMConstNull(context.get_type(Ty::Void)))
} }

pub fn set_expr(context: &mut CodegenContext, _expr: &Expr, variable: &Variable, value: &Expr) -> Result<LLVMValueRef> { unsafe {
    let var_type = context.get_type(value.ty);
    let binding_id = variable.binding_id;
    let alloca = if let Some(alloca) = context.named_values.get(&binding_id).map(|(_, alloca)| *alloca) {
        alloca
    } else {
        LLVMBuildAlloca(context.builder, var_type, variable.name.as_ptr() as *const i8)
    };
    let value = match_expr(context, value)?;
    LLVMBuildStore(context.builder, value, alloca);
    // binding_id.unwrap() is safe here because the resolver is guaranteed to have worked
    context.named_values.insert(binding_id, (variable.name.clone(), alloca));
    Ok(value)
} }

pub fn emit_variable(context: &mut CodegenContext, expr: &Expr, variable: &Variable) -> Result<LLVMValueRef> { unsafe {
    let binding_id = variable.binding_id;
    let var_type = context.get_type(expr.ty);
    if let Some((name, alloca)) = context.named_values.get(&binding_id) {
        let value = LLVMBuildLoad2(context.builder, var_type, *alloca, name.as_ptr() as *const i8);
        Ok(value)
    } else {
        Err(anyhow::anyhow!("Undefined variable: {}", variable.name))
    }
} }
pub fn bin_op(context: &mut CodegenContext, _expr: &Expr, kind: &BinOpKind, lhs: &Expr, rhs: &Expr) -> Result<LLVMValueRef> { unsafe {
    let lhs_val = match_expr(context, lhs)?;
    let rhs_val = match_expr(context, rhs)?;
    let result = match kind {
        BinOpKind::Add => LLVMBuildFAdd(context.builder, lhs_val, rhs_val, c"".as_ptr()),
        BinOpKind::Sub => LLVMBuildFSub(context.builder, lhs_val, rhs_val, c"".as_ptr()),
        BinOpKind::Mul => LLVMBuildFMul(context.builder, lhs_val, rhs_val, c"".as_ptr()),
        BinOpKind::Div => LLVMBuildFDiv(context.builder, lhs_val, rhs_val, c"".as_ptr()),
        BinOpKind::Gt => LLVMBuildFCmp(context.builder, LLVMRealPredicate::LLVMRealOGT, lhs_val, rhs_val, c"".as_ptr()),
        BinOpKind::Lt => LLVMBuildFCmp(context.builder, LLVMRealPredicate::LLVMRealOLT, lhs_val, rhs_val, c"".as_ptr()),
        BinOpKind::GtEq => LLVMBuildFCmp(context.builder, LLVMRealPredicate::LLVMRealOGE, lhs_val, rhs_val, c"".as_ptr()),
        BinOpKind::LtEq => LLVMBuildFCmp(context.builder, LLVMRealPredicate::LLVMRealOLE, lhs_val, rhs_val, c"".as_ptr()),
        BinOpKind::Eq => LLVMBuildFCmp(context.builder, LLVMRealPredicate::LLVMRealOEQ, lhs_val, rhs_val, c"".as_ptr()),
    };
    Ok(result)
} }
pub fn literal(context: &CodegenContext, _expr: &Expr, lit_kind: &LitKind) -> Result<LLVMValueRef> { unsafe {
    match lit_kind {
        LitKind::Number(n) => {
            Ok(LLVMConstReal(LLVMDoubleTypeInContext(context.context), *n))
        }
        LitKind::Bool(value) => {
            Ok(LLVMConstInt(LLVMInt8TypeInContext(context.context), if *value { 1 } else { 0 }, LLVMBool::from(false)))
        }
        LitKind::Text(text ) => {
            let c_string = std::ffi::CString::new(text.as_str()).map_err(|e| anyhow!("Failed to create CString: {}", e))?;
            let global_var = LLVMAddGlobal(context.module, LLVMPointerTypeInContext(context.context, 0), c".str".as_ptr());
            LLVMSetInitializer(global_var, LLVMConstStringInContext2(context.context, c_string.as_ptr(), text.len(), LLVMBool::from(false)));
            LLVMSetGlobalConstant(global_var, LLVMBool::from(true));
            Ok(global_var)
        }
        _ => {
            Err(anyhow::anyhow!("Unimplemented literal"))
        }
    }
} }