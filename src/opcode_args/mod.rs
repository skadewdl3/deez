pub mod unimplemented;
pub mod binary_op;
pub mod compare_op;
pub mod store;
pub mod load;
pub mod jump;
pub mod nop;

pub use binary_op::*;
pub use compare_op::*;
pub use load::*;
pub use jump::*;
pub use store::*;
pub use nop::*;
use pyo3::{Py, PyAny, Python};

pub struct ConversionContext<'a> {
    pub python: Python<'a>,
    pub names: &'a Vec<String>,
    pub consts: &'a Vec<Py<PyAny>>,
    pub varnames: &'a Vec<String>,
    pub arg: Option<u8>,
    pub comparisons: &'a Vec<String>,
}
