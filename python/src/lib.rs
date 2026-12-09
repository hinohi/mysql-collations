//! Python bindings for the `mysql-collations` crate.

use mysql_collations::{
    Collation as _, Utf8mb4_0900AiCi, Utf8mb4Bin, Utf8mb4GeneralCi, Utf8mb4UnicodeCi,
};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyBytes, PyString, PyType};

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Kind {
    Bin,
    GeneralCi,
    UnicodeCi,
    Ai0900,
}

impl Kind {
    const ALL: [Self; 4] = [Self::Bin, Self::GeneralCi, Self::UnicodeCi, Self::Ai0900];

    fn name(self) -> &'static str {
        match self {
            Self::Bin => Utf8mb4Bin::NAME,
            Self::GeneralCi => Utf8mb4GeneralCi::NAME,
            Self::UnicodeCi => Utf8mb4UnicodeCi::NAME,
            Self::Ai0900 => Utf8mb4_0900AiCi::NAME,
        }
    }
}

macro_rules! dispatch {
    ($kind:expr, $method:ident($($arg:expr),*)) => {
        match $kind {
            Kind::Bin => Utf8mb4Bin::$method($($arg),*),
            Kind::GeneralCi => Utf8mb4GeneralCi::$method($($arg),*),
            Kind::UnicodeCi => Utf8mb4UnicodeCi::$method($($arg),*),
            Kind::Ai0900 => Utf8mb4_0900AiCi::$method($($arg),*),
        }
    };
}

/// The UTF-8 encoding of a Python `str`, held in a temporary `bytes` object.
///
/// Extracting `&str` directly would make CPython keep a UTF-8 copy inside
/// every non-ASCII `str` object for as long as the object lives.
struct Utf8<'py>(Bound<'py, PyBytes>);

impl<'py> Utf8<'py> {
    fn new(s: &Bound<'py, PyString>) -> PyResult<Self> {
        Ok(Self(s.encode_utf8()?))
    }

    fn as_str(&self) -> &str {
        std::str::from_utf8(self.0.as_bytes()).expect("CPython encodes str as valid UTF-8")
    }
}

/// A MySQL 8.4 collation.
///
/// Supported names are utf8mb4_bin, utf8mb4_general_ci, utf8mb4_unicode_ci
/// and utf8mb4_0900_ai_ci.
#[pyclass(module = "mysql_collations", frozen, eq, hash)]
#[derive(PartialEq, Hash)]
struct Collation {
    kind: Kind,
}

#[pymethods]
impl Collation {
    #[new]
    fn new(name: &str) -> PyResult<Self> {
        match Kind::ALL.into_iter().find(|kind| kind.name() == name) {
            Some(kind) => Ok(Self { kind }),
            None => {
                let supported = Kind::ALL.map(Kind::name).join(", ");
                Err(PyValueError::new_err(format!(
                    "unsupported collation: {name} (supported: {supported})"
                )))
            }
        }
    }

    /// The MySQL collation name.
    #[getter]
    fn name(&self) -> &'static str {
        self.kind.name()
    }

    /// Return a key that is equal for two strings exactly when they compare
    /// equal.
    ///
    /// The key does not follow the collation order for PAD SPACE collations;
    /// sort with functools.cmp_to_key(collation.compare) instead.
    #[pyo3(signature = (s, /))]
    fn sort_key<'py>(&self, s: &Bound<'py, PyString>) -> PyResult<Bound<'py, PyBytes>> {
        let text = Utf8::new(s)?;
        let key = dispatch!(self.kind, sort_key(text.as_str()));
        Ok(PyBytes::new(s.py(), &key))
    }

    /// Return the bytes of MySQL WEIGHT_STRING(s).
    #[pyo3(signature = (s, /))]
    fn weight_string<'py>(&self, s: &Bound<'py, PyString>) -> PyResult<Bound<'py, PyBytes>> {
        let text = Utf8::new(s)?;
        let weights = dispatch!(self.kind, weight_string(text.as_str()));
        Ok(PyBytes::new(s.py(), &weights))
    }

    /// Compare two strings, returning -1, 0 or 1 as MySQL orders them.
    #[pyo3(signature = (left, right, /))]
    fn compare(&self, left: &Bound<'_, PyString>, right: &Bound<'_, PyString>) -> PyResult<i8> {
        let (left, right) = (Utf8::new(left)?, Utf8::new(right)?);
        Ok(dispatch!(self.kind, compare(left.as_str(), right.as_str())) as i8)
    }

    /// Return whether two strings are equal under this collation.
    #[pyo3(name = "eq", signature = (left, right, /))]
    fn equals(&self, left: &Bound<'_, PyString>, right: &Bound<'_, PyString>) -> PyResult<bool> {
        let (left, right) = (Utf8::new(left)?, Utf8::new(right)?);
        Ok(dispatch!(self.kind, eq(left.as_str(), right.as_str())))
    }

    fn __repr__(&self) -> String {
        format!("Collation('{}')", self.kind.name())
    }

    fn __reduce__<'py>(slf: &Bound<'py, Self>) -> (Bound<'py, PyType>, (&'static str,)) {
        (slf.get_type(), (slf.get().kind.name(),))
    }
}

/// MySQL 8.4 string collations implemented in Rust.
#[pymodule(name = "mysql_collations")]
fn python_module(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Collation>()
}
