//! Python bindings for the `mysql-collations` crate.

use mysql_collations::{
    Collation as _, Utf8mb4_0900AiCi, Utf8mb4Bin, Utf8mb4GeneralCi, Utf8mb4UnicodeCi,
};
use pyo3::prelude::*;
use pyo3::types::{PyBytes, PyString};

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

macro_rules! collation_class {
    ($py_name:literal, $wrapper:ident, $inner:ty) => {
        #[doc = concat!("The MySQL 8.4 collation ", stringify!($py_name), ".")]
        #[pyclass(module = "mysql_collations", name = $py_name, frozen, immutable_type)]
        struct $wrapper;

        #[pymethods]
        impl $wrapper {
            /// The MySQL collation name.
            #[classattr]
            const NAME: &'static str = <$inner>::NAME;

            /// Return a key that is equal for two strings exactly when they
            /// compare equal.
            ///
            /// The key does not follow the collation order for PAD SPACE
            /// collations; sort with functools.cmp_to_key(compare) instead.
            #[staticmethod]
            #[pyo3(signature = (s, /))]
            fn sort_key<'py>(s: &Bound<'py, PyString>) -> PyResult<Bound<'py, PyBytes>> {
                let text = Utf8::new(s)?;
                Ok(PyBytes::new(s.py(), &<$inner>::sort_key(text.as_str())))
            }

            /// Return the bytes of MySQL WEIGHT_STRING(s).
            #[staticmethod]
            #[pyo3(signature = (s, /))]
            fn weight_string<'py>(s: &Bound<'py, PyString>) -> PyResult<Bound<'py, PyBytes>> {
                let text = Utf8::new(s)?;
                Ok(PyBytes::new(
                    s.py(),
                    &<$inner>::weight_string(text.as_str()),
                ))
            }

            /// Compare two strings, returning -1, 0 or 1 as MySQL orders them.
            #[staticmethod]
            #[pyo3(signature = (left, right, /))]
            fn compare(left: &Bound<'_, PyString>, right: &Bound<'_, PyString>) -> PyResult<i8> {
                let (left, right) = (Utf8::new(left)?, Utf8::new(right)?);
                Ok(<$inner>::compare(left.as_str(), right.as_str()) as i8)
            }

            /// Return whether two strings are equal under this collation.
            #[staticmethod]
            #[pyo3(name = "eq", signature = (left, right, /))]
            fn equals(left: &Bound<'_, PyString>, right: &Bound<'_, PyString>) -> PyResult<bool> {
                let (left, right) = (Utf8::new(left)?, Utf8::new(right)?);
                Ok(<$inner>::eq(left.as_str(), right.as_str()))
            }
        }
    };
}

collation_class!("Utf8mb4Bin", PyUtf8mb4Bin, Utf8mb4Bin);
collation_class!("Utf8mb4GeneralCi", PyUtf8mb4GeneralCi, Utf8mb4GeneralCi);
collation_class!("Utf8mb4UnicodeCi", PyUtf8mb4UnicodeCi, Utf8mb4UnicodeCi);
collation_class!("Utf8mb4_0900AiCi", PyUtf8mb4_0900AiCi, Utf8mb4_0900AiCi);

/// MySQL 8.4 string collations implemented in Rust.
#[pymodule(name = "mysql_collations")]
fn python_module(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<PyUtf8mb4Bin>()?;
    m.add_class::<PyUtf8mb4GeneralCi>()?;
    m.add_class::<PyUtf8mb4UnicodeCi>()?;
    m.add_class::<PyUtf8mb4_0900AiCi>()
}
