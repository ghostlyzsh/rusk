use std::collections::HashMap;
use llvm_sys::prelude::*;
use crate::span::SourceFile;

pub struct CodegenContext {
    pub source_file: SourceFile,
    pub context: LLVMContextRef,
    pub builder: LLVMBuilderRef,
    pub module: LLVMModuleRef,
    pub named_values: HashMap<String, LLVMValueRef>,
}
impl CodegenContext {
    pub fn new(source_file: SourceFile) -> Self {
        let context = unsafe { llvm_sys::core::LLVMContextCreate() };
        let builder = unsafe { llvm_sys::core::LLVMCreateBuilderInContext(context) };
        let module = unsafe { llvm_sys::core::LLVMModuleCreateWithNameInContext(b"rusk\0".as_ptr() as *const i8, context) };
        Self {
            source_file,
            context,
            builder,
            module,
            named_values: HashMap::new(),
        }
    }
}

/*pub fn match_expr(context: CodegenContext, expr: Expr) -> LLVMValueRef {

}*/