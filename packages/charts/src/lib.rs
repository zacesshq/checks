use pyo3::{exceptions::PyValueError, prelude::*};
use zacess_contrast_core::{Deficiency, Rgb, contrast_ratio, simulated_distance};

fn rgb(hex: &str) -> PyResult<Rgb> {
    hex.parse()
        .map_err(|_| PyValueError::new_err("Expected an sRGB hex colour"))
}

#[pyfunction]
fn contrast(a: &str, b: &str) -> PyResult<f64> {
    Ok(contrast_ratio(rgb(a)?, rgb(b)?))
}

#[pyfunction]
fn distances(a: &str, b: &str) -> PyResult<Vec<(&'static str, f64)>> {
    let (first, second) = (rgb(a)?, rgb(b)?);
    Ok(Deficiency::ALL
        .into_iter()
        .map(|d| (d.name(), simulated_distance(first, second, d)))
        .collect())
}

#[pymodule]
fn _contrast(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_function(wrap_pyfunction!(contrast, module)?)?;
    module.add_function(wrap_pyfunction!(distances, module)?)?;
    Ok(())
}
