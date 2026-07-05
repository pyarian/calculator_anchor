use crate::state::CalResult;
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct Sub<'info> {
    #[account(mut)]
    pub calc_acc: Account<'info, CalResult>,
}

pub fn handler(ctx: Context<Sub>, num1: u8, num2: u8) -> Result<()> {
    ctx.accounts.calc_acc.result = num1 - num2;
    msg!("Result of subtraction: {}", ctx.accounts.calc_acc.result);
    Ok(())
}
