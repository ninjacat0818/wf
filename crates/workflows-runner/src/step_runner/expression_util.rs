use crate::error::RunnerResult;
use crate::rhai_runtime::RHAI_ENGINE;
use regex::{Captures, Regex};
use std::borrow::Cow;
use std::sync::{Arc, LazyLock, Mutex, MutexGuard};

const EXPRESSION_PLACEHOLDER_PATTERN: &str = r"\$\{\{\s*(.*?)\s*\}\}";

static EXPRESSION_PLACEHOLDER_REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(EXPRESSION_PLACEHOLDER_PATTERN).unwrap());

pub fn get_value_replacer(
    scope: &mut rhai::Scope<'static>,
) -> impl FnMut(&mut String) -> Result<(), Box<rhai::EvalAltResult>> {
    move |v: &mut String| {
        *v = extract_expressions(v, scope)?.into_owned();
        Ok(())
    }
}

pub fn extract_expressions<'a>(
    value: &'a str,
    scope: &mut rhai::Scope<'static>,
) -> Result<Cow<'a, str>, Box<rhai::EvalAltResult>> {
    let mut replacement =
        |caps: &Captures| RHAI_ENGINE.eval_expression_with_scope::<String>(scope, &caps[1]);
    replace_all(&EXPRESSION_PLACEHOLDER_REGEX, value, replacement)
}

fn replace_all<'a, E>(
    re: &Regex,
    haystack: &'a str,
    mut replacement: impl FnMut(&Captures) -> Result<String, E>,
) -> Result<Cow<'a, str>, E> {
    let mut new = String::with_capacity(haystack.len());
    let mut last_match = 0;
    let mut i = 0u8;
    for caps in re.captures_iter(haystack) {
        i += 1;
        let m = caps.get(0).unwrap();
        new.push_str(&haystack[last_match..m.start()]);
        new.push_str(&replacement(&caps)?);
        last_match = m.end();
    }
    if i == 0 {
        Ok(Cow::Borrowed(haystack))
    } else {
        new.push_str(&haystack[last_match..]);
        Ok(Cow::Owned(new))
    }
}

pub fn eval_if(
    exp: &str,
    scope: &mut rhai::Scope<'static>,
) -> Result<bool, Box<rhai::EvalAltResult>> {
    tracing::debug!("Evaluating if expression: {}", exp);
    RHAI_ENGINE.eval_expression_with_scope::<bool>(scope, exp)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_regex() {
        let text = r#"This is a test: ${{ inputs.item1 }} and ${{ inputs.item2 == "foo" }}."#;
        let mut capture_matches = EXPRESSION_PLACEHOLDER_REGEX.captures_iter(text);

        let helper = |caps: regex::Captures| caps[1].to_owned();

        assert!(matches!(capture_matches.next().map(helper), Some(s) if s == r#"inputs.item1"#));
        assert!(
            matches!(capture_matches.next().map(helper), Some(s) if s == r#"inputs.item2 == "foo""#)
        );
    }
}
