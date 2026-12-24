/// Evaluates mathematical expressions completely offline via `meval`.
pub fn eval(expression: &str) -> Result<f64, meval::Error> {
    meval::eval_str(expression)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluates_basic_math() {
        assert_eq!(eval("2 + 2 * 3").unwrap(), 8.0);
    }
}
