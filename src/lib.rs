pub mod jit;
pub mod opcode;
pub mod opcode_args;

#[macro_export]
macro_rules! register_module {
    (
        name: $name:ident,
        classes: [$($class:ty),* $(,)?],
        functions: [$($func:ident),* $(,)?]
    ) => {
        #[pymodule]
        fn $name(m: &pyo3::Bound<'_, pyo3::types::PyModule>) -> pyo3::PyResult<()> {
            $(
                m.add_function(pyo3::wrap_pyfunction!($func, m)?)?;
            )*
            $(
                m.add_class::<$class>()?;
            )*
            Ok(())
        }
    };
}
