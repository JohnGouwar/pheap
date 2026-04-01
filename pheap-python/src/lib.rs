use pyo3::IntoPyObjectExt;
use pyo3::Python;
use pyo3::exceptions::{PyKeyError, PyRuntimeError, PyValueError};
use pyo3::prelude::*;
use std::default::Default;
use std::fmt::Display;
use std::hash::Hash;

use pheap_core::{HeapError, PairingHeap};

#[derive(Debug)]
struct PyKey(Py<PyAny>);
impl Hash for PyKey {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        Python::attach(|py| {
            if let Ok(h) = self.0.bind(py).hash() {
                state.write_i64(h as i64)
            }
        })
    }
}

impl PartialEq for PyKey {
    fn eq(&self, other: &Self) -> bool {
        Python::attach(|py| self.0.bind(py).eq(other.0.bind(py)).unwrap())
    }
}

impl Eq for PyKey {}

impl Default for PyKey {
    fn default() -> Self {
        Python::attach(|py| PyKey(py.None().into()))
    }
}

impl Clone for PyKey {
    fn clone(&self) -> Self {
        PyKey(Python::attach(|py| self.0.clone_ref(py)))
    }
}

impl Display for PyKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        Python::attach(|py| {
            let s = self
                .0
                .bind(py)
                .str()
                .map(|r| r.to_string())
                .unwrap_or_else(|_| "<str> failed".into());
            write!(f, "{s}")
        })
    }
}

#[pyclass(name = "PairingHeap")]
struct PyPairingHeap {
    inner: PairingHeap<PyKey, Py<PyAny>>,
}

// Implemented as function for orphan rule
fn to_pyerr(err: HeapError<PyKey>) -> PyErr {
    match err {
        HeapError::ExistingKey(_) => PyErr::new::<PyValueError, _>(format!("{}", err)),
        HeapError::MissingKey(_) => PyErr::new::<PyKeyError, _>(format!("{}", err)),
        HeapError::EmptyHeap => PyErr::new::<PyRuntimeError, _>(format!("{}", err)),
    }
}

#[pymethods]
impl PyPairingHeap {
    #[new]
    fn new() -> Self {
        Self {
            inner: PairingHeap::new(),
        }
    }

    fn insert(&mut self, key: Py<PyAny>, obj: Py<PyAny>, prio: isize) -> PyResult<()> {
        self.inner.insert(PyKey(key), obj, prio).map_err(to_pyerr)
    }

    fn delete_min(&mut self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        let (k, v, p) = self.inner.delete_min().map_err(to_pyerr)?;
        (k.0, v, p).into_py_any(py)
    }

    fn decrease_priority(&mut self, key: Py<PyAny>, delta: isize) -> PyResult<()> {
        self.inner
            .decrease_priority(&PyKey(key), delta)
            .map_err(to_pyerr)
    }

    fn delete(&mut self, py: Python<'_>, key: Py<PyAny>) -> PyResult<Py<PyAny>> {
        let (k, v, p) = self.inner.delete(&PyKey(key)).map_err(to_pyerr)?;
        (k.0, v, p).into_py_any(py)
    }

    fn peek_min(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        match self.inner.peek_min() {
            None => Ok(py.None()),
            Some((k, v, p)) => (k.0.clone_ref(py), v.clone_ref(py), p).into_py_any(py),
        }
    }
}

#[pymodule]
mod pheap {
    #[pymodule_export]
    use super::PyPairingHeap;
}
