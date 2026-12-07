use std::sync::atomic::{AtomicUsize, Ordering};

pub mod ty;
pub mod resolution;
pub mod type_check;
pub mod typed_ast;

static ID_COUNTER: AtomicUsize = AtomicUsize::new(0);
pub fn next_binding_id() -> BindingId {
    BindingId(ID_COUNTER.fetch_add(1, Ordering::SeqCst))
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BindingId(usize);
impl Default for BindingId {
    fn default() -> Self {
        Self::new()
    }
}
impl BindingId {
    pub fn new() -> Self {
        next_binding_id()
    }
    pub fn from_id(id: usize) -> Self {
        BindingId(id)
    }
    pub fn get_id(&self) -> usize {
        self.0
    }
    pub fn get_id_cstring(&self) -> String {
        self.0.to_string() + "\0"
    }
}