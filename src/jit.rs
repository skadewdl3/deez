use crate::opcode::{Instruction, Opcode, OpcodeType};
use crate::opcode_args::ConversionContext;
use crate::register_module;
use pyo3::prelude::*;
use pyo3::types::{PyCode, PyDict, PyTuple};

#[pyclass]
struct JitDecorator {
    original_func: Py<PyAny>,
}

#[pymethods]
impl JitDecorator {
    #[new]
    fn new(func: Py<PyAny>) -> PyResult<Self> {
        Ok(JitDecorator {
            original_func: func,
        })
    }

    #[pyo3(signature = (*args, **kwargs))]
    fn __call__(
        &self,
        py: Python,
        args: &Bound<'_, PyTuple>,
        kwargs: Option<&Bound<'_, PyDict>>,
    ) -> PyResult<Py<PyAny>> {
        // Bind the Py<PyAny> to get a Bound reference, then call it
        let func = self.original_func.bind(py);
        let result = func.call(args, kwargs)?;
        Ok(result.unbind())
    }
}

fn analyze_bytecode(py: Python, code: &Bound<'_, PyCode>) -> PyResult<()> {
    let dis = py.import("dis")?;

    // Get bytecode instructions as a list
    let names: Vec<String> = code.getattr("co_names")?.extract()?;
    let consts: Vec<Py<PyAny>> = code.getattr("co_consts")?.extract()?;
    let varnames: Vec<String> = code.getattr("co_varnames")?.extract()?;
    let instructions = dis.call_method1("get_instructions", (code,))?;
    let comparisons: Vec<String> = dis.getattr("cmp_op")?.extract()?;

    let instructions: Vec<Instruction<'_>> = instructions
        .try_iter()?
        .map(|instr| {
            let instr = instr?;
            let opcode_val: u32 = instr.getattr("opcode")?.extract()?;
            let arg: Option<u8> = instr.getattr("arg")?.extract()?;
            // let opcode_type = OpcodeType::try_from(opcode_val).map_err(|_| {
            //     PyErr::new::<pyo3::exceptions::PyValueError, _>(format!(
            //         "Invalid opcode: {}",
            //         opcode_val
            //     ))
            // })?;
            let ctx = ConversionContext {
                python: py,
                names: &names,
                consts: &consts,
                varnames: &varnames,
                comparisons: &comparisons,
                arg,
            };
            let opcode_type = OpcodeType::from(opcode_val);
            let opcode = Opcode::parse(opcode_type, ctx);
            println!("{:#?}", opcode);

            let offset: u32 = instr.getattr("offset")?.extract()?;
            Ok(Instruction::new(offset, opcode))
        })
        .map(|s: PyResult<Instruction<'_>>| s.unwrap())
        .collect();

    Ok(())
}

#[pyfunction]
fn jit(py: Python, func: &Bound<'_, PyAny>) -> PyResult<JitDecorator> {
    let code = func.getattr("__code__")?;
    let code: Bound<'_, PyCode> = code.cast_into()?;

    let name: String = code.getattr("co_name")?.extract()?;
    let consts: Vec<Py<PyAny>> = code.getattr("co_consts")?.extract()?;
    let names: Vec<String> = code.getattr("co_names")?.extract()?;
    let varnames: Vec<String> = code.getattr("co_varnames")?.extract()?;
    let freevars: Vec<String> = code.getattr("co_freevars")?.extract()?;
    let cellvars: Vec<String> = code.getattr("co_cellvars")?.extract()?;

    println!("JIT compiling function: {}", name);

    analyze_bytecode(py, &code)?;

    // Create and return the decorator
    JitDecorator::new(func.clone().unbind())
}

register_module!(
    name: deez,
    classes: [JitDecorator],
    functions: [jit]
);
