//! The prologue and the epilogue of a function, side by side: a change to one usually needs the
//! same change to the other

use super::generation::Context;
use super::instructions::{PARAM_FREGS, PARAM_REGS, convert_operand};
use super::utils::var_size;
use crate::converter::ir::structs::{Function, Operand as IrOp};
use crate::elf::instructions::register::{RBP, RSP};
use crate::elf::instructions::{BinOp, CtrlOp, Instruction, Operand as ElfOper, StackOp};
use crate::samples::helpers::{bin, imm, reg, ret, stack};

/// `push rbp ; mov rbp, rsp ; sub rsp, frame`, the frame being the sizes of the variables rounded
/// up to 16; then each parameter goes from its register into its case
pub fn func_prologue(func: &Function, ctx: &Context) -> Vec<Instruction> {
    let sum: i64 = func.vars.iter().map(|ty| ty.size() as i64).sum();
    let frame = (sum + 15) & !15;

    let mut prologue = vec![
        stack(StackOp::Push, reg(RBP), None),
        bin(BinOp::Mov, reg(RBP), reg(RSP), None),
        bin(BinOp::Sub, reg(RSP), imm(frame), None),
    ];
    // each parameter, given in its register, goes into its case
    // shortcut: no 7th integer parameter (it comes on the stack), add it for more than 6
    for (var, param_reg) in func
        .params
        .iter()
        .filter(|p| !p.ty.is_float())
        .zip(PARAM_REGS)
    {
        prologue.push(bin(
            BinOp::Mov,
            convert_operand(&IrOp::Var(var.clone()), ctx),
            reg(param_reg),
            var_size(var),
        ));
    }
    for (var, param_reg) in func
        .params
        .iter()
        .filter(|p| p.ty.is_float())
        .zip(PARAM_FREGS)
    {
        prologue.push(bin(
            BinOp::StoreF,
            convert_operand(&IrOp::Var(var.clone()), ctx),
            reg(param_reg),
            var_size(var),
        ));
    }
    prologue
}

/// `mov rsp, rbp ; pop rbp ; ret`: undoes the prologue and returns
pub fn func_epilogue() -> Vec<Instruction> {
    vec![
        bin(BinOp::Mov, reg(RSP), reg(RBP), None),
        stack(StackOp::Pop, reg(RBP), None),
        ret(),
    ]
}

/// True unless the code already ends with `ret`: a function without 반환하는 falls off its end
pub fn need_epilogue(bin_instr: &[Instruction]) -> bool {
    !bin_instr.last().is_some_and(|last| {
        matches!(
            last,
            Instruction::Ctrl {
                op: CtrlOp::Ret,
                target: ElfOper::NoOperand,
            }
        )
    })
}
