use pyo3::prelude::*;
use pyo3::types::{PyDict, PyTuple};
use pyo3::wrap_pyfunction;

#[pyclass]
struct RetryWrapper {
    func: PyObject,
    n: usize,
}

#[pymethods]
impl RetryWrapper {
    #[pyo3(signature = (*args, **kwargs))]
    fn __call__(&self, py: Python, args: &Bound<'_, PyTuple>, kwargs: Option<&Bound<'_, PyDict>>) -> PyResult<PyObject> {
        let mut last_err: Option<PyErr> = None;
        
        for attempt in 0..=self.n {
            match self.func.call(py, args, kwargs) {
                Ok(result) => return Ok(result),
                Err(err) => {
                    last_err = Some(err);
                    if attempt < self.n {
                        continue;
                    }
                }
            }
        }
        
        Err(last_err.unwrap())
    }
}

#[pyclass]
struct SkipWrapper {
    func: PyObject,
}

#[pymethods]
impl SkipWrapper {
    #[pyo3(signature = (*args, **kwargs))]
    fn __call__(&self, py: Python, args: &Bound<'_, PyTuple>, kwargs: Option<&Bound<'_, PyDict>>) -> PyResult<PyObject> {
        match self.func.call(py, args, kwargs) {
            Ok(result) => Ok(result),
            Err(_) => Ok(py.None()),
        }
    }
}

#[pyfunction]
fn retry(py: Python, n: usize) -> PyResult<PyObject> {
    let factory = Py::new(py, RetryFactory { n })?;
    Ok(factory.into_py(py))
}

#[pyclass]
struct RetryFactory {
    n: usize,
}

#[pymethods]
impl RetryFactory {
    fn __call__(&self, py: Python, func: PyObject) -> PyResult<PyObject> {
        let wrapper = Py::new(py, RetryWrapper { func, n: self.n })?;
        Ok(wrapper.into_py(py))
    }
}

#[pyfunction]
fn skip(py: Python, func: PyObject) -> PyResult<PyObject> {
    let wrapper = Py::new(py, SkipWrapper { func })?;
    Ok(wrapper.into_py(py))
}

#[pymodule]
fn execute_skip(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(retry, m)?)?;
    m.add_function(wrap_pyfunction!(skip, m)?)?;
    Ok(())
}