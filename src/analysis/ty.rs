#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Ty {
    Void,
    Number,
    Text,
    Bool,
    Any,
}