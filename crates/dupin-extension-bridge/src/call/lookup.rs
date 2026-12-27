use dupin_host_services::effects::{Effect, Handler};
use serde::Deserialize;
use serde_json::{Value, json};

use super::Op;
use crate::services::Failure;

const MAX_WORD_CHARS: usize = 200;
const MAX_EXPRESSION_BYTES: usize = 512;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Word {
    word: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Expression {
    expression: String,
}

pub(super) struct Lookup<'a>(pub(super) &'a str);

impl Effect for Lookup<'_> {
    type Output = Result<Value, Failure>;
}

pub(super) struct Evaluate<'a>(pub(super) &'a str);

impl Effect for Evaluate<'_> {
    type Output = Result<Value, Failure>;
}

pub(super) fn dictionary(host: &impl for<'a> Handler<Lookup<'a>>, op: &Op<'_>) -> Result<Value, Failure> {
    if op.method != "lookup" {
        return Err(op.unknown());
    }
    let Word { word } = op.decode()?;
    let word = word.trim();
    if word.is_empty() || word.chars().count() > MAX_WORD_CHARS || word.chars().any(char::is_control) {
        return Err(Failure::invalid(format!(
            "a word is 1–{MAX_WORD_CHARS} characters without control characters"
        )));
    }
    Ok(json!({ "entries": host.handle(Lookup(word))? }))
}

pub(super) fn calculator(host: &impl for<'a> Handler<Evaluate<'a>>, op: &Op<'_>) -> Result<Value, Failure> {
    if op.method != "evaluate" {
        return Err(op.unknown());
    }
    let Expression { expression } = op.decode()?;
    if expression.trim().is_empty()
        || expression.len() > MAX_EXPRESSION_BYTES
        || expression.chars().any(char::is_control)
    {
        return Err(Failure::invalid(format!(
            "an expression is 1–{MAX_EXPRESSION_BYTES} bytes on one line"
        )));
    }
    host.handle(Evaluate(&expression))
}
