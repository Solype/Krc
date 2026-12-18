//! Unit tests of the converter: the exact `ConvertErrorKind` of the samples in `sample/errors/`
//! that the converter refuses, and the typed IR of a few small programs.

use super::convert_error::{ConvertError, ConvertErrorKind};
use super::converter::Converter;
use super::ir::structs::{Instr, Operand, Program};
use crate::lexer;
use crate::parser;
use crate::parser::cfg::parser::Parser;
use crate::parser::cfg::rules::RULES;
use crate::parser::cfg::rulesorganiser::rulesorganiser::RuleOrganiser;
use crate::parser::postparser::postparser::convert_to_ast_tree;
use crate::parser::postparser::structs::BinaryOp;

/// Runs the whole front end on `source`, then the converter on the program it gives.
/// A front-end error is a panic: these tests only use programs the front end accepts.
fn convert(source: &str) -> Result<Program, ConvertError> {
    let tokens = lexer::tokenize(source).expect("the lexer accepts the program");
    let pre_parsed = parser::pre_parse(&tokens).expect("the pre-parser accepts the program");
    let main_parser = Parser::new(RuleOrganiser::new(RULES)).expect("the parser table builds");
    let tree = main_parser
        .run(&pre_parsed.tokens)
        .unwrap_or_else(|_| panic!("the parser accepts the program"));
    let ast = convert_to_ast_tree(&tree).expect("the AST is built");
    Converter::new(&ast, true).convert()
}

/// The error kind of the converter on `source`; the program must be refused
fn refused(source: &str) -> ConvertErrorKind {
    match convert(source) {
        Err(err) => err.kind,
        Ok(_) => panic!("the program converts, it should be refused"),
    }
}

// Each sample is refused by the converter with the error kind its test names.
const SAME_SIGNATURE: &str = include_str!("../../sample/errors/same_signature.kr");
const SAME_SYMBOL: &str = include_str!("../../sample/errors/same_symbol.kr");
const ALREADY_DECLARED: &str = include_str!("../../sample/errors/already_declared.kr");
const DUPLICATE_PARAMETER: &str = include_str!("../../sample/errors/duplicate_parameter.kr");
const SHADOW_IN_BLOCK: &str = include_str!("../../sample/errors/shadow_in_block.kr");
const SHADOW_PARAMETER: &str = include_str!("../../sample/errors/shadow_parameter.kr");
const SHADOW_COUNTER: &str = include_str!("../../sample/errors/shadow_counter.kr");
const OUTSIDE_BLOCK: &str = include_str!("../../sample/errors/outside_block.kr");
const COUNT_UNKNOWN: &str = include_str!("../../sample/errors/count_unknown.kr");
const WRONG_ARGUMENTS: &str = include_str!("../../sample/errors/wrong_arguments.kr");
const EXTERN_WRONG_TYPE: &str = include_str!("../../sample/errors/extern_wrong_type.kr");
const AMBIGUOUS_CALL: &str = include_str!("../../sample/errors/ambiguous_call.kr");
const CONSTANT_MODIFIED: &str = include_str!("../../sample/errors/constant_modified.kr");
const COUNT_CONSTANT: &str = include_str!("../../sample/errors/count_constant.kr");
const RETURN_WITHOUT_TYPE: &str = include_str!("../../sample/errors/return_without_type.kr");
const VALUE_WITHOUT_TYPE: &str = include_str!("../../sample/errors/value_without_type.kr");
const MISSING_RETURN: &str = include_str!("../../sample/errors/missing_return.kr");
const INFINITE_LOOP_BREAK: &str = include_str!("../../sample/errors/infinite_loop_break.kr");
const INFINITE_LOOP_BREAK_IN_IF: &str =
    include_str!("../../sample/errors/infinite_loop_break_in_if.kr");
const INFINITE_LOOP_CONDITION: &str =
    include_str!("../../sample/errors/infinite_loop_condition.kr");
const NO_MAIN: &str = include_str!("../../sample/errors/no_main.kr");
const MAIN_BOOL: &str = include_str!("../../sample/errors/main_bool.kr");
const WRONG_RETURN: &str = include_str!("../../sample/errors/wrong_return.kr");
const WRONG_ASSIGNMENT: &str = include_str!("../../sample/errors/wrong_assignment.kr");
const OR_INTEGER: &str = include_str!("../../sample/errors/or_integer.kr");
const DIFFERENT_OPERANDS: &str = include_str!("../../sample/errors/different_operands.kr");
const NEGATE_BOOL: &str = include_str!("../../sample/errors/negate_bool.kr");
const LITERAL_TOO_BIG: &str = include_str!("../../sample/errors/literal_too_big.kr");
const NEGATIVE_UNSIGNED: &str = include_str!("../../sample/errors/negative_unsigned.kr");
const INVALID_CAST: &str = include_str!("../../sample/errors/invalid_cast.kr");
const CAST_ALONE: &str = include_str!("../../sample/errors/cast_alone.kr");
const INTEGER_CONDITION: &str = include_str!("../../sample/errors/integer_condition.kr");
const COUNT_FLOAT: &str = include_str!("../../sample/errors/count_float.kr");
const DIFFERENT_BOUNDS: &str = include_str!("../../sample/errors/different_bounds.kr");
const BREAK_OUTSIDE_LOOP: &str = include_str!("../../sample/errors/break_outside_loop.kr");
const CONTINUE_OUTSIDE_LOOP: &str = include_str!("../../sample/errors/continue_outside_loop.kr");
const LATIN_FUNCTION_NAME: &str = include_str!("../../sample/errors/latin_function_name.kr");
const EXTERN_KOREAN_NAME: &str = include_str!("../../sample/errors/extern_korean_name.kr");
const RETURN_ARRAY: &str = include_str!("../../sample/errors/return_array.kr");

#[test]
fn same_signature_is_refused() {
    assert_eq!(
        refused(SAME_SIGNATURE),
        ConvertErrorKind::SameSignature("더하다".to_string())
    );
}

#[test]
fn same_symbol_is_refused() {
    assert_eq!(
        refused(SAME_SYMBOL),
        ConvertErrorKind::SameSymbol("printf".to_string())
    );
}

#[test]
fn already_declared_is_refused() {
    assert_eq!(
        refused(ALREADY_DECLARED),
        ConvertErrorKind::AlreadyDeclared("가".to_string())
    );
}

#[test]
fn duplicate_parameter_is_refused() {
    assert_eq!(
        refused(DUPLICATE_PARAMETER),
        ConvertErrorKind::AlreadyDeclared("가".to_string())
    );
}

#[test]
fn shadowing_in_a_block_is_refused() {
    assert_eq!(
        refused(SHADOW_IN_BLOCK),
        ConvertErrorKind::AlreadyDeclared("가".to_string())
    );
}

#[test]
fn shadowing_a_parameter_is_refused() {
    assert_eq!(
        refused(SHADOW_PARAMETER),
        ConvertErrorKind::AlreadyDeclared("가".to_string())
    );
}

#[test]
fn shadowing_a_counter_is_refused() {
    assert_eq!(
        refused(SHADOW_COUNTER),
        ConvertErrorKind::AlreadyDeclared("칸".to_string())
    );
}

#[test]
fn unknown_variable_is_refused() {
    assert_eq!(
        refused(OUTSIDE_BLOCK),
        ConvertErrorKind::UnknownVariable("나".to_string())
    );
}

#[test]
fn unknown_counter_is_refused() {
    assert_eq!(
        refused(COUNT_UNKNOWN),
        ConvertErrorKind::UnknownVariable("수".to_string())
    );
}

#[test]
fn unknown_function_with_these_arguments_is_refused() {
    assert_eq!(
        refused(WRONG_ARGUMENTS),
        ConvertErrorKind::UnknownFunction {
            verb: "더하다".to_string(),
            types: "소수, 정수".to_string(),
        }
    );
}

#[test]
fn extern_called_with_the_wrong_type_is_refused() {
    assert_eq!(
        refused(EXTERN_WRONG_TYPE),
        ConvertErrorKind::UnknownFunction {
            verb: "abs".to_string(),
            types: "소수".to_string(),
        }
    );
}

#[test]
fn ambiguous_call_is_refused() {
    assert_eq!(
        refused(AMBIGUOUS_CALL),
        ConvertErrorKind::AmbiguousCall {
            verb: "늘리다".to_string(),
            types: "정수".to_string(),
        }
    );
}

#[test]
fn constant_assigned_is_refused() {
    assert_eq!(
        refused(CONSTANT_MODIFIED),
        ConvertErrorKind::AssignToConstant("끝".to_string())
    );
}

#[test]
fn constant_counter_is_refused() {
    assert_eq!(
        refused(COUNT_CONSTANT),
        ConvertErrorKind::AssignToConstant("수".to_string())
    );
}

#[test]
fn return_in_a_function_without_type_is_refused() {
    assert_eq!(
        refused(RETURN_WITHOUT_TYPE),
        ConvertErrorKind::ReturnWithoutType("보여주다".to_string())
    );
}

#[test]
fn value_of_a_function_without_type_is_refused() {
    assert_eq!(
        refused(VALUE_WITHOUT_TYPE),
        ConvertErrorKind::NoValue("보여주다".to_string())
    );
}

#[test]
fn missing_return_is_refused() {
    assert_eq!(
        refused(MISSING_RETURN),
        ConvertErrorKind::MissingReturn("고르다".to_string())
    );
}

#[test]
fn loops_that_can_end_without_return_are_refused() {
    for source in [
        INFINITE_LOOP_BREAK,
        INFINITE_LOOP_BREAK_IN_IF,
        INFINITE_LOOP_CONDITION,
    ] {
        assert_eq!(
            refused(source),
            ConvertErrorKind::MissingReturn("찾다".to_string())
        );
    }
}

#[test]
fn program_without_main_is_refused() {
    assert_eq!(refused(NO_MAIN), ConvertErrorKind::NoMain);
}

#[test]
fn main_that_is_not_an_integer_is_refused() {
    assert_eq!(refused(MAIN_BOOL), ConvertErrorKind::MainNotInteger);
}

#[test]
fn return_of_the_wrong_type_is_refused() {
    assert_eq!(
        refused(WRONG_RETURN),
        ConvertErrorKind::WrongReturnType {
            expected: "정수".to_string(),
            found: "논리".to_string(),
        }
    );
}

#[test]
fn assignment_of_the_wrong_type_is_refused() {
    assert_eq!(
        refused(WRONG_ASSIGNMENT),
        ConvertErrorKind::WrongAssignType {
            name: "가".to_string(),
            expected: "정수".to_string(),
            found: "논리".to_string(),
        }
    );
}

#[test]
fn operators_on_operands_they_do_not_take_are_refused() {
    assert_eq!(
        refused(OR_INTEGER),
        ConvertErrorKind::WrongOperands {
            op: "또는".to_string(),
            types: "정수, 논리".to_string(),
        }
    );
    assert_eq!(
        refused(DIFFERENT_OPERANDS),
        ConvertErrorKind::WrongOperands {
            op: "+".to_string(),
            types: "정수, 논리".to_string(),
        }
    );
    assert_eq!(
        refused(NEGATE_BOOL),
        ConvertErrorKind::WrongOperands {
            op: "-".to_string(),
            types: "논리".to_string(),
        }
    );
}

#[test]
fn literal_out_of_its_type_range_is_refused() {
    assert_eq!(
        refused(LITERAL_TOO_BIG),
        ConvertErrorKind::LiteralOutOfRange("짧은 정수".to_string())
    );
    assert_eq!(
        refused(NEGATIVE_UNSIGNED),
        ConvertErrorKind::LiteralOutOfRange("부호 없는 정수".to_string())
    );
}

#[test]
fn cast_between_types_it_cannot_convert_is_refused() {
    assert_eq!(
        refused(INVALID_CAST),
        ConvertErrorKind::InvalidCast {
            from: "문자 주소".to_string(),
            to: "소수".to_string(),
        }
    );
}

#[test]
fn address_of_a_value_is_refused() {
    // no sample has it: the smallest program that takes the address of a literal
    let source = "정수를 반환하는 main() {\n    (@5)를 반환해요.\n}\n";
    assert_eq!(refused(source), ConvertErrorKind::AddressOfValue);
}

#[test]
fn condition_that_is_not_a_bool_is_refused() {
    assert_eq!(refused(INTEGER_CONDITION), ConvertErrorKind::NotBool);
}

#[test]
fn counter_bounds_that_are_not_integers_are_refused() {
    assert_eq!(refused(COUNT_FLOAT), ConvertErrorKind::NotInteger);
    assert_eq!(refused(DIFFERENT_BOUNDS), ConvertErrorKind::NotInteger);
}

#[test]
fn break_and_continue_outside_a_loop_are_refused() {
    assert_eq!(
        refused(BREAK_OUTSIDE_LOOP),
        ConvertErrorKind::BreakOutOfLoop
    );
    assert_eq!(
        refused(CONTINUE_OUTSIDE_LOOP),
        ConvertErrorKind::ContinueOutOfLoop
    );
}

#[test]
fn latin_name_of_a_function_with_a_body_is_refused() {
    assert_eq!(
        refused(LATIN_FUNCTION_NAME),
        ConvertErrorKind::LatinCharInNonLibCFunction
    );
}

#[test]
fn korean_name_of_an_extern_is_refused() {
    assert_eq!(
        refused(EXTERN_KOREAN_NAME),
        ConvertErrorKind::ExternNotLatin("더하다".to_string())
    );
}

#[test]
fn return_of_an_array_is_refused() {
    assert_eq!(
        refused(RETURN_ARRAY),
        ConvertErrorKind::ReturnArray("정수 3개".to_string())
    );
}

#[test]
fn cast_as_a_whole_statement_is_refused() {
    assert_eq!(refused(CAST_ALONE), ConvertErrorKind::CastAlone);
}

#[test]
fn ir_of_a_constant_return_is_one_return() {
    let ir = convert("정수를 반환하는 main() {\n    42를 반환해요.\n}\n").expect("converts");
    let main = ir
        .funcs
        .iter()
        .find(|func| func.symbol == "main")
        .expect("main");
    let body = main.body.as_ref().expect("main has a body");
    // the comments only name the source statements for the display
    let code: Vec<&Instr> = body
        .iter()
        .filter(|instr| !matches!(instr, Instr::Comment(_)))
        .collect();
    assert!(
        matches!(
            code.as_slice(),
            [Instr::Return(Operand::Int(42, false, false))]
        ),
        "unexpected body: {body:?}"
    );
}

/// The instructions of a body, without the comments that only name the source
fn code(body: &[Instr]) -> Vec<&Instr> {
    body.iter()
        .filter(|instr| !matches!(instr, Instr::Comment(_)))
        .collect()
}

#[test]
fn ir_of_an_addition_is_a_binary_add_and_a_mangled_call() {
    let ir = convert(
        "정수를 반환하는 더하다(정수 가, 정수 나) {\n    (가 + 나)를 반환해요.\n}\n\n\
         정수를 반환하는 main() {\n    1과 2를 더해서 반환해요.\n}\n",
    )
    .expect("converts");

    // 더하다 adds its two parameters and returns the sum
    let add = ir
        .funcs
        .iter()
        .find(|func| func.symbol == "더하다$int$int")
        .expect("the mangled symbol of 더하다 on two 정수");
    assert_eq!(add.params.len(), 2);
    let body = add.body.as_ref().expect("더하다 has a body");
    assert!(
        matches!(
            code(body).as_slice(),
            [
                Instr::Binary {
                    dest,
                    op: BinaryOp::Add,
                    left: Operand::Var(left),
                    right: Operand::Var(right),
                },
                Instr::Return(Operand::Var(result)),
            ] if left.id == add.params[0].id
                && right.id == add.params[1].id
                && result.id == dest.id
        ),
        "unexpected body of 더하다: {body:?}"
    );

    // main calls it with the literals, and returns the value the call gives
    let main = ir
        .funcs
        .iter()
        .find(|func| func.symbol == "main")
        .expect("main");
    let body = main.body.as_ref().expect("main has a body");
    assert!(
        matches!(
            code(body).as_slice(),
            [
                Instr::Call {
                    dest: Some(dest),
                    symbol,
                    args,
                },
                Instr::Return(Operand::Var(result)),
            ] if symbol == "더하다$int$int"
                && matches!(
                    args.as_slice(),
                    [Operand::Int(1, false, false), Operand::Int(2, false, false)]
                )
                && result.id == dest.id
        ),
        "unexpected body of main: {body:?}"
    );
}

#[test]
fn ir_of_a_condition_jumps_over_its_block() {
    let ir = convert(
        "정수를 반환하는 고르다(정수 가) {\n    만약 가 > 0이면 {\n        1을 반환해요.\n    }\n    0을 반환해요.\n}\n\n\
         정수를 반환하는 main() {\n    0을 반환해요.\n}\n",
    )
    .expect("converts");
    let choose = ir
        .funcs
        .iter()
        .find(|func| func.symbol == "고르다$int")
        .expect("the mangled symbol of 고르다 on a 정수");
    let body = choose.body.as_ref().expect("고르다 has a body");

    // the test of `가 > 0` jumps to the label after the then-block when it is false,
    // so the `1을 반환해요` is skipped and the `0을 반환해요` after the label runs
    assert!(
        matches!(
            code(body).as_slice(),
            [
                Instr::Binary {
                    dest,
                    op: BinaryOp::Gt,
                    left: Operand::Var(left),
                    right: Operand::Int(0, false, false),
                },
                Instr::JumpIfNot {
                    cond: Operand::Var(cond),
                    target,
                },
                Instr::Return(Operand::Int(1, false, false)),
                Instr::Label(label),
                Instr::Return(Operand::Int(0, false, false)),
            ] if left.id == choose.params[0].id
                && cond.id == dest.id
                && target.0 == label.0
        ),
        "unexpected body of 고르다: {body:?}"
    );
}
