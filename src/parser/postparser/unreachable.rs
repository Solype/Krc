//! Statements that can never run: the first one after a `반환해요`, `그만해요` or `넘어가요` in a block.

use super::structs::{Program, Statement, StatementKind};
use crate::lexer::span::Span;

/// A statement that can never run, and the verb that ends its block before it
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnreachableStatement {
    pub span: Span,
    /// `반환해요`, `그만해요` or `넘어가요`
    pub after: &'static str,
}

/// The first statement after each block-ending verb, in every function and every nested block
pub fn unreachable_statements(program: &Program) -> Vec<UnreachableStatement> {
    let mut found = Vec::new();
    for function in &program.functions {
        if let Some(body) = &function.body {
            block(body, &mut found);
        }
    }
    found
}

fn block(statements: &[Statement], found: &mut Vec<UnreachableStatement>) {
    let mut ended: Option<&'static str> = None;
    let mut reported = false;
    for statement in statements {
        if let (Some(after), false) = (ended, reported) {
            found.push(UnreachableStatement {
                span: statement.span,
                after,
            });
            reported = true;
        }
        nested(statement, found);
        ended = ended.or_else(|| block_ending(statement));
    }
}

/// The verb that ends the block at `statement`, if it is one
fn block_ending(statement: &Statement) -> Option<&'static str> {
    match statement.kind {
        StatementKind::Return(_) => Some("반환해요"),
        StatementKind::Break => Some("그만해요"),
        StatementKind::Continue => Some("넘어가요"),
        _ => None,
    }
}

/// The blocks inside a statement: the branches of a `만약`, the body of a loop
fn nested(statement: &Statement, found: &mut Vec<UnreachableStatement>) {
    match &statement.kind {
        StatementKind::If(branch) => {
            block(&branch.then, found);
            if let Some(otherwise) = &branch.otherwise {
                block(otherwise, found);
            }
        }
        StatementKind::While(loop_) => block(&loop_.body, found),
        StatementKind::For(loop_) => block(&loop_.body, found),
        _ => {}
    }
}
